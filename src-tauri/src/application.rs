use crate::{
    database::Database,
    domain::{Publication, SearchQuery, SearchResult},
    providers::{unified::Unified, PublicationProvider},
};
use std::{
    collections::HashMap,
    path::Path,
    sync::{Arc, Mutex},
};
use tokio_util::sync::CancellationToken;

pub struct AppState {
    db: Arc<Mutex<Database>>,
    pub research_slots: tokio::sync::Semaphore,
    pub research_http: crate::providers::http::Http,
    provider: Arc<dyn PublicationProvider>,
    citation_gate: tokio::sync::Mutex<()>,
    search_gate: tokio::sync::Mutex<()>,
    cancelled: Mutex<HashMap<String, std::time::Instant>>,
    jobs: Mutex<HashMap<String, CancellationToken>>,
}
impl AppState {
    pub fn new(path: &Path) -> Result<Self, String> {
        Ok(Self {
            research_slots: tokio::sync::Semaphore::new(4),
            research_http: crate::providers::http::Http::new()?,
            db: Arc::new(Mutex::new(Database::open(path)?)),
            provider: Arc::new(Unified::new()?),
            citation_gate: tokio::sync::Mutex::new(()),
            search_gate: tokio::sync::Mutex::new(()),
            cancelled: Mutex::new(HashMap::new()),
            jobs: Mutex::new(HashMap::new()),
        })
    }
}
async fn database_task<T: Send + 'static>(
    db: Arc<Mutex<Database>>,
    f: impl FnOnce(&mut Database) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tokio::task::spawn_blocking(move || {
        let mut guard = db
            .lock()
            .map_err(|_| "Library lock is unavailable. Restart the application.")?;
        f(&mut guard)
    })
    .await
    .map_err(|e| e.to_string())?
}
pub async fn search_publications(
    state: &AppState,
    query: SearchQuery,
    request_id: String,
) -> Result<SearchResult, String> {
    query.validate()?;
    if uuid::Uuid::parse_str(&request_id).is_err() {
        return Err("Invalid request identifier.".into());
    }
    let token = {
        let mut jobs = state.jobs.lock().map_err(|_| "Search lock unavailable.")?;
        if jobs.contains_key(&request_id) {
            return Err("Request identifier is already active.".into());
        }
        if jobs.len() >= 8 {
            return Err("Too many active searches. Wait for a search to finish.".into());
        }
        let mut cancelled = state
            .cancelled
            .lock()
            .map_err(|_| "Cancellation lock unavailable.")?;
        cancelled.retain(|_, at| at.elapsed().as_secs() < 60);
        if cancelled.remove(&request_id).is_some() {
            return Err("Search cancelled.".into());
        }
        let token = CancellationToken::new();
        jobs.insert(request_id.clone(), token.clone());
        token
    };
    let result = tokio::select! {
        _=token.cancelled()=>Err("Search cancelled.".into()),
        result=search_snapshot(state, &query)=>result,
    };
    state
        .jobs
        .lock()
        .map_err(|_| "Search lock unavailable.")?
        .remove(&request_id);
    result
}
async fn search_snapshot(state: &AppState, query: &SearchQuery) -> Result<SearchResult, String> {
    let _gate = state.search_gate.lock().await;
    let mut canonical = query.clone();
    canonical.refresh = false;
    canonical.page = 1;
    canonical.per_page = 100;
    canonical.snapshot_id = None;
    canonical.providers.sort();
    let key = format!(
        "search-v2:{}",
        serde_json::to_string(&canonical).map_err(|e| e.to_string())?
    );
    if let Some(id) = &query.snapshot_id {
        let snapshot_key = format!("{key}:{id}");
        let snapshot = database_task(state.db.clone(), move |db| db.cache_get(&snapshot_key))
            .await?
            .ok_or("Search snapshot expired or was evicted. Submit the search again.")?;
        return page_snapshot(snapshot, query);
    }
    if query.page != 1 {
        return Err("Start a new search before paging.".into());
    }
    let cache_key = key.clone();
    if !query.refresh {
        if let Some(cached) =
            database_task(state.db.clone(), move |db| db.cache_get(&cache_key)).await?
        {
            let snapshot_key = format!(
                "{key}:{}",
                cached
                    .snapshot_id
                    .as_deref()
                    .ok_or("Invalid cached snapshot")?
            );
            let pinned =
                database_task(state.db.clone(), move |db| db.cache_get(&snapshot_key)).await?;
            if let Some(snapshot) = pinned {
                return page_snapshot(snapshot, query);
            }
        }
    }
    let mut snapshot = state.provider.search(&canonical).await?;
    snapshot.snapshot_id = Some(uuid::Uuid::new_v4().to_string());
    let snapshot_key = format!("{key}:{}", snapshot.snapshot_id.as_deref().unwrap());
    let cached = snapshot.clone();
    database_task(state.db.clone(), move |db| {
        db.cache_put(&snapshot_key, &cached)?;
        if cached.statuses.iter().all(|s| s.error.is_none()) {
            db.cache_put(&key, &cached)?;
        }
        Ok(())
    })
    .await?;
    page_snapshot(snapshot, query)
}
fn page_snapshot(mut snapshot: SearchResult, query: &SearchQuery) -> Result<SearchResult, String> {
    let start = ((query.page - 1) * query.per_page) as usize;
    if start >= snapshot.publications.len() && query.page > 1 {
        return Err("Page is outside this search snapshot.".into());
    }
    snapshot.publications = snapshot
        .publications
        .into_iter()
        .skip(start)
        .take(query.per_page as usize)
        .collect();
    snapshot.page = query.page;
    snapshot.per_page = query.per_page;
    Ok(snapshot)
}
pub fn cancel_search(state: &AppState, request_id: String) -> Result<(), String> {
    if uuid::Uuid::parse_str(&request_id).is_err() {
        return Err("Invalid request identifier.".into());
    }
    let jobs = state.jobs.lock().map_err(|_| "Search lock unavailable.")?;
    if let Some(token) = jobs.get(&request_id) {
        token.cancel();
    } else {
        let mut cancelled = state
            .cancelled
            .lock()
            .map_err(|_| "Cancellation lock unavailable.")?;
        cancelled.retain(|_, at| at.elapsed().as_secs() < 60);
        if cancelled.len() >= 128 {
            return Err("Too many pending cancellations.".into());
        }
        cancelled.insert(request_id, std::time::Instant::now());
    }
    Ok(())
}
pub async fn save_publication(
    state: &AppState,
    publication: Publication,
) -> Result<String, String> {
    database_task(state.db.clone(), move |db| db.save(publication)).await
}
pub async fn list_library(
    state: &AppState,
    text: String,
    page: u32,
) -> Result<SearchResult, String> {
    database_task(state.db.clone(), move |db| db.list(&text, page)).await
}
pub async fn remove_publication(state: &AppState, id: String) -> Result<(), String> {
    database_task(state.db.clone(), move |db| db.remove(&id)).await
}

pub async fn list_monitors(state: &AppState) -> Result<Vec<crate::domain::Monitor>, String> {
    database_task(state.db.clone(), |db| db.list_monitors()).await
}
pub async fn save_monitor(state: &AppState, monitor: crate::domain::Monitor) -> Result<(), String> {
    database_task(state.db.clone(), move |db| db.save_monitor(&monitor)).await
}
pub async fn remove_monitor(state: &AppState, id: String) -> Result<(), String> {
    database_task(state.db.clone(), move |db| db.remove_monitor(&id)).await
}

pub async fn library_timeline(
    state: &AppState,
    year: Option<u16>,
    page: u32,
) -> Result<crate::domain::TimelineResult, String> {
    database_task(state.db.clone(), move |db| db.timeline(year, page)).await
}

struct CitationSource<'a> {
    state: &'a AppState,
    remaining: std::sync::atomic::AtomicU32,
    hits: std::sync::atomic::AtomicU32,
}
#[async_trait::async_trait]
impl crate::citations::Source for CitationSource<'_> {
    async fn get(&self, url: reqwest::Url) -> Result<crate::citations::Response, String> {
        use std::sync::atomic::Ordering;
        let key = format!("response-v1:{url}");
        let lookup = key.clone();
        if let Some(payload) =
            database_task(self.state.db.clone(), move |db| db.citation_get(&lookup)).await?
        {
            self.hits.fetch_add(1, Ordering::SeqCst);
            return serde_json::from_str(&payload)
                .map_err(|_| "Cached citation response is damaged.".into());
        }
        let data = self
            .state
            .research_http
            .get_budgeted(url, &self.remaining)
            .await?;
        let response = crate::citations::Response {
            data,
            retrieved_at: chrono::Utc::now().to_rfc3339(),
        };
        let cached = response.clone();
        database_task(self.state.db.clone(), move |db| {
            db.citation_put(
                &key,
                &serde_json::to_string(&cached).map_err(|e| e.to_string())?,
                86400,
            )?;
            // Neighbor records include metadata/references; reuse them as individual works.
            if let Some(rows) = cached.data["results"].as_array() {
                for row in rows {
                    if let Some(id) = row["id"]
                        .as_str()
                        .and_then(|s| crate::citations::work_id(s).ok())
                    {
                        let record = crate::citations::Response {
                            data: row.clone(),
                            retrieved_at: cached.retrieved_at.clone(),
                        };
                        let work_key = format!(
                            "response-v1:https://api.openalex.org/works/{}",
                            id.rsplit('/').next().unwrap()
                        );
                        // Do not replace an unexpired observation with a different list response.
                        db.citation_seed(
                            &work_key,
                            &serde_json::to_string(&record).map_err(|e| e.to_string())?,
                            86400,
                        )?;
                    }
                }
            }
            Ok(())
        })
        .await?;
        Ok(response)
    }
}
pub async fn explore_network(
    state: &AppState,
    id: String,
    options: crate::citations::Options,
    session_id: Option<String>,
    request_id: String,
) -> Result<crate::citations::Graph, String> {
    options.validate()?;
    crate::citations::work_id(&id)?;
    if uuid::Uuid::parse_str(&request_id).is_err()
        || session_id
            .as_ref()
            .is_some_and(|s| uuid::Uuid::parse_str(s).is_err())
    {
        return Err("Invalid citation session/request identifier.".into());
    }
    let token = {
        let mut jobs = state.jobs.lock().map_err(|_| "Search lock unavailable.")?;
        if jobs.len() >= 8 || jobs.contains_key(&request_id) {
            return Err("Too many active requests or repeated request ID.".into());
        }
        let mut cancelled = state
            .cancelled
            .lock()
            .map_err(|_| "Cancellation lock unavailable.")?;
        cancelled.retain(|_, at| at.elapsed().as_secs() < 60);
        if cancelled.remove(&request_id).is_some() {
            return Err("Citation exploration cancelled.".into());
        }
        let token = CancellationToken::new();
        jobs.insert(request_id.clone(), token.clone());
        token
    };
    let result = tokio::select! {
        _=token.cancelled()=>Err("Citation exploration cancelled.".into()),
        result=expand_network(state, &id, &options, session_id)=>result,
    };
    state
        .jobs
        .lock()
        .map_err(|_| "Search lock unavailable.")?
        .remove(&request_id);
    result
}

async fn expand_network(
    state: &AppState,
    id: &str,
    options: &crate::citations::Options,
    session_id: Option<String>,
) -> Result<crate::citations::Graph, String> {
    use std::sync::atomic::{AtomicU32, Ordering};
    let _guard = state.citation_gate.lock().await;
    let previous = if let Some(session) = session_id {
        let payload = database_task(state.db.clone(), move |db| {
            db.citation_get(&format!("graph-v1:{session}"))
        })
        .await?
        .ok_or("Citation network expired or was evicted. Start a new network.")?;
        Some(serde_json::from_str(&payload).map_err(|_| "Stored citation network is damaged.")?)
    } else {
        None
    };
    let source = CitationSource {
        state,
        remaining: AtomicU32::new(options.request_budget),
        hits: AtomicU32::new(0),
    };
    let mut graph = crate::citations::traverse(&source, id, options, previous).await?;
    graph.requests_used = options.request_budget - source.remaining.load(Ordering::SeqCst);
    graph.cache_hits = source.hits.load(Ordering::SeqCst);
    let key = format!("graph-v1:{}", graph.session_id);
    let payload = serde_json::to_string(&graph).map_err(|e| e.to_string())?;
    database_task(state.db.clone(), move |db| {
        db.citation_put(&key, &payload, 3600)
    })
    .await?;
    Ok(graph)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    struct FixtureProvider {
        calls: AtomicUsize,
        delay: bool,
    }
    #[async_trait::async_trait]
    impl PublicationProvider for FixtureProvider {
        async fn search(&self, query: &SearchQuery) -> Result<SearchResult, String> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            if self.delay {
                tokio::time::sleep(std::time::Duration::from_secs(60)).await;
            }
            Ok(SearchResult {
                next_cursor: None,
                snapshot_id: None,
                count_kind: crate::domain::CountKind::Estimated,
                provider_total: None,
                statuses: vec![],
                publications: vec![],
                total: 0,
                page: query.page,
                per_page: query.per_page,
                cached: false,
            })
        }
    }
    fn query() -> SearchQuery {
        SearchQuery {
            refresh: false,
            provider_cursor: None,
            snapshot_id: None,
            providers: crate::domain::default_providers(),
            text: "fixture".into(),
            page: 1,
            per_page: 25,
            year_from: None,
            year_to: None,
            min_citations: None,
            max_citations: None,
            open_access: false,
            sort: crate::domain::Sort::Relevance,
        }
    }
    #[tokio::test]
    async fn cache_avoids_duplicate_provider_requests() {
        let dir = tempfile::tempdir().unwrap();
        let mut state = AppState::new(&dir.path().join("test.db")).unwrap();
        let provider = Arc::new(FixtureProvider {
            calls: AtomicUsize::new(0),
            delay: false,
        });
        state.provider = provider.clone();
        let first = search_publications(&state, query(), uuid::Uuid::new_v4().to_string())
            .await
            .unwrap();
        let second = search_publications(&state, query(), uuid::Uuid::new_v4().to_string())
            .await
            .unwrap();
        assert!(!first.cached);
        assert!(second.cached);
        assert_eq!(provider.calls.load(Ordering::SeqCst), 1);
        assert!(state.jobs.lock().unwrap().is_empty());
    }
    #[tokio::test]
    async fn cancellation_cleans_up_job() {
        let dir = tempfile::tempdir().unwrap();
        let mut state = AppState::new(&dir.path().join("test.db")).unwrap();
        state.provider = Arc::new(FixtureProvider {
            calls: AtomicUsize::new(0),
            delay: true,
        });
        let state = Arc::new(state);
        let id = uuid::Uuid::new_v4().to_string();
        let task_state = state.clone();
        let task_id = id.clone();
        let task =
            tokio::spawn(async move { search_publications(&task_state, query(), task_id).await });
        tokio::time::timeout(std::time::Duration::from_secs(2), async {
            loop {
                if state.jobs.lock().unwrap().contains_key(&id) {
                    break;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        cancel_search(&state, id).unwrap();
        assert_eq!(
            tokio::time::timeout(std::time::Duration::from_secs(2), task)
                .await
                .unwrap()
                .unwrap()
                .unwrap_err(),
            "Search cancelled."
        );
        assert!(state.jobs.lock().unwrap().is_empty());
    }
    #[tokio::test]
    async fn cancellation_before_registration_stops_network() {
        let dir = tempfile::tempdir().unwrap();
        let state = AppState::new(&dir.path().join("test.db")).unwrap();
        let id = uuid::Uuid::new_v4().to_string();
        cancel_search(&state, id.clone()).unwrap();
        assert_eq!(
            search_publications(&state, query(), id).await.unwrap_err(),
            "Search cancelled."
        );
    }
    struct SnapshotFixture {
        calls: AtomicUsize,
    }
    #[async_trait::async_trait]
    impl PublicationProvider for SnapshotFixture {
        async fn search(&self, _: &SearchQuery) -> Result<SearchResult, String> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            let p = crate::providers::openalex::normalize(
                &serde_json::from_str(include_str!("../../tests/fixtures/openalex.json")).unwrap(),
                "now",
            )
            .unwrap();
            Ok(SearchResult {
                next_cursor: None,
                snapshot_id: None,
                count_kind: crate::domain::CountKind::Exact,
                provider_total: Some(3),
                statuses: vec![],
                total: 3,
                page: 1,
                per_page: 100,
                cached: false,
                publications: (0..3)
                    .map(|i| {
                        let mut p = p.clone();
                        p.id = i.to_string();
                        p
                    })
                    .collect(),
            })
        }
    }
    #[tokio::test]
    async fn snapshot_pages_are_stable_query_bound_and_reused_without_network() {
        let dir = tempfile::tempdir().unwrap();
        let mut state = AppState::new(&dir.path().join("test.db")).unwrap();
        let provider = Arc::new(SnapshotFixture {
            calls: AtomicUsize::new(0),
        });
        state.provider = provider.clone();
        let mut q = query();
        q.per_page = 2;
        let first = search_publications(&state, q.clone(), uuid::Uuid::new_v4().to_string())
            .await
            .unwrap();
        assert_eq!(first.publications.len(), 2);
        q.snapshot_id = first.snapshot_id.clone();
        q.page = 2;
        let second = search_publications(&state, q.clone(), uuid::Uuid::new_v4().to_string())
            .await
            .unwrap();
        assert_eq!(second.publications[0].id, "2");
        assert_eq!(second.total, 3);
        assert!(second.cached);
        q.page = 1;
        let back = search_publications(&state, q.clone(), uuid::Uuid::new_v4().to_string())
            .await
            .unwrap();
        assert_eq!(first.publications, back.publications);
        assert_eq!(provider.calls.load(Ordering::SeqCst), 1);
        let mut fresh = q.clone();
        fresh.snapshot_id = None;
        fresh.refresh = true;
        let refreshed = search_publications(&state, fresh, uuid::Uuid::new_v4().to_string())
            .await
            .unwrap();
        assert_ne!(refreshed.snapshot_id, first.snapshot_id);
        assert_eq!(provider.calls.load(Ordering::SeqCst), 2);
        q.text = "different".into();
        assert!(
            search_publications(&state, q.clone(), uuid::Uuid::new_v4().to_string())
                .await
                .unwrap_err()
                .contains("expired")
        );
        q.text = "fixture".into();
        q.snapshot_id = Some(uuid::Uuid::new_v4().to_string());
        assert!(
            search_publications(&state, q, uuid::Uuid::new_v4().to_string())
                .await
                .unwrap_err()
                .contains("expired")
        );
    }
    #[tokio::test]
    async fn citation_cache_survives_restart_and_preserves_provenance() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("citations.db");
        let state = AppState::new(&path).unwrap();
        let root = crate::citations::Response {
            data: serde_json::json!({"id":"https://openalex.org/W1","title":"Cached fixture","referenced_works":[]}),
            retrieved_at: "original-time".into(),
        };
        let payload = serde_json::to_string(&root).unwrap();
        database_task(state.db.clone(), move |db| {
            db.citation_put(
                "response-v1:https://api.openalex.org/works/W1",
                &payload,
                86400,
            )
        })
        .await
        .unwrap();
        drop(state);
        let state = AppState::new(&path).unwrap();
        let graph = explore_network(
            &state,
            "W1".into(),
            crate::citations::Options::default(),
            None,
            uuid::Uuid::new_v4().to_string(),
        )
        .await
        .unwrap();
        assert_eq!(graph.requests_used, 0);
        assert_eq!(graph.cache_hits, 1);
        assert_eq!(graph.publications[0].retrieved_at, "original-time");
        let id = graph.session_id.clone();
        drop(state);
        let state = AppState::new(&path).unwrap();
        let resumed = explore_network(
            &state,
            "W1".into(),
            crate::citations::Options::default(),
            Some(id),
            uuid::Uuid::new_v4().to_string(),
        )
        .await
        .unwrap();
        assert_eq!(graph.publications, resumed.publications);
        assert_eq!(resumed.requests_used, 0);
        let cancelled = uuid::Uuid::new_v4().to_string();
        cancel_search(&state, cancelled.clone()).unwrap();
        assert!(explore_network(
            &state,
            "W1".into(),
            crate::citations::Options::default(),
            None,
            cancelled
        )
        .await
        .unwrap_err()
        .contains("cancelled"));
    }
}
