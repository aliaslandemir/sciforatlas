use super::{additional::Additional, openalex::OpenAlex, PublicationProvider};
use crate::domain::{
    CountKind, ProviderStatus, Publication, PublicationSource, SearchQuery, SearchResult, Sort,
};
use std::collections::{BTreeMap, HashSet};

pub const PROVIDER_LIMIT: u32 = 300;
pub struct Unified {
    openalex: OpenAlex,
    crossref: Additional,
    europe: Additional,
}
impl Unified {
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            openalex: OpenAlex::new()?,
            crossref: Additional::new("Crossref")?,
            europe: Additional::new("Europe PMC")?,
        })
    }
}
// Build one bounded snapshot before ranking or pagination. Never append pages to a ranked snapshot.
async fn collect(
    provider: &dyn PublicationProvider,
    q: &SearchQuery,
) -> Result<SearchResult, String> {
    let mut request = q.clone();
    request.snapshot_id = None;
    request.provider_cursor = None;
    request.per_page = 100;
    request.page = 1;
    let mut result = provider.search(&request).await?;
    while result.publications.len() < result.total as usize && request.page < PROVIDER_LIMIT / 100 {
        request.page += 1;
        request.provider_cursor = result.next_cursor.clone();
        match provider.search(&request).await {
            Ok(next) => {
                if next.publications.is_empty() {
                    break;
                }
                result.next_cursor = next.next_cursor;
                result.publications.extend(next.publications);
            }
            Err(error) => {
                result.statuses.push(ProviderStatus {
                    provider: String::new(),
                    total: Some(result.total),
                    error: Some(error),
                });
                break;
            }
        }
    }
    Ok(result)
}
#[async_trait::async_trait]
impl PublicationProvider for Unified {
    async fn search(&self, q: &SearchQuery) -> Result<SearchResult, String> {
        q.validate()?;
        let mut jobs = vec![];
        // Fixed precedence makes metadata and ties independent of checkbox order.
        for name in ["OpenAlex", "Crossref", "Europe PMC"] {
            if !q.providers.iter().any(|p| p == name) {
                continue;
            }
            let provider: &dyn PublicationProvider = match name {
                "OpenAlex" => &self.openalex,
                "Crossref" => &self.crossref,
                _ => &self.europe,
            };
            jobs.push(async move { (name.to_owned(), collect(provider, q).await) });
        }
        combine(q, futures_util::future::join_all(jobs).await)
    }
}
fn source(p: &Publication) -> PublicationSource {
    let mut fields = serde_json::to_value(p).expect("Publication is JSON serializable");
    fields.as_object_mut().unwrap().remove("provenance");
    PublicationSource {
        provider: p.metric_source.clone(),
        provider_id: p.provider_id.clone(),
        retrieved_at: p.retrieved_at.clone(),
        fields,
    }
}
fn reconcile(a: &mut Publication, b: &Publication) {
    // Retain first known values under fixed provider precedence; retain all conflicts in provenance.
    if a.title.trim().is_empty() || a.title == "Untitled publication" {
        a.title = b.title.clone();
    }
    if a.authors.is_empty() {
        a.authors = b.authors.clone();
    }
    macro_rules! fill { ($($field:ident),*) => { $(if a.$field.is_none() { a.$field = b.$field.clone(); })* }; }
    fill!(
        research_metrics,
        journal,
        abstract_text,
        is_oa,
        landing_url,
        pdf_url,
        publication_type
    );
    if a.year.is_none() {
        a.year = b.year;
        a.publication_date = b.publication_date.clone();
    }
    if a.publication_date.is_none() && a.year == b.year {
        a.publication_date = b.publication_date.clone();
    }
    // Citation count/source/retrieval are one unit, never sum or take the largest count.
    if a.citations.is_none() && b.citations.is_some() {
        a.citations = b.citations;
        a.metric_source = b.metric_source.clone();
        a.retrieved_at = b.retrieved_at.clone();
    }
    a.provenance
        .push(b.provenance.first().cloned().unwrap_or_else(|| source(b)));
}
fn identity(p: &Publication) -> String {
    p.doi
        .as_deref()
        .and_then(crate::domain::normalize_doi)
        .map(|d| format!("doi:{d}"))
        .unwrap_or_else(|| p.provider_id.clone())
}
fn combine(
    q: &SearchQuery,
    responses: Vec<(String, Result<SearchResult, String>)>,
) -> Result<SearchResult, String> {
    let mut result = SearchResult {
        next_cursor: None,
        publications: vec![],
        total: 0,
        page: 1,
        per_page: q.per_page,
        cached: false,
        statuses: vec![],
        snapshot_id: None,
        count_kind: CountKind::Exact,
        provider_total: Some(0),
    };
    let mut records: BTreeMap<String, Publication> = BTreeMap::new();
    let mut ranks: BTreeMap<String, f64> = BTreeMap::new();
    let mut aliases: BTreeMap<String, HashSet<String>> = BTreeMap::new();
    for (_, response) in &responses {
        if let Ok(r) = response {
            for p in &r.publications {
                if let Some(doi) = p.doi.as_deref().and_then(crate::domain::normalize_doi) {
                    aliases
                        .entry(p.provider_id.clone())
                        .or_default()
                        .insert(doi);
                }
            }
        }
    }
    let mut success = false;
    for (provider, response) in responses {
        match response {
            Ok(r) => {
                success = true;
                *result.provider_total.as_mut().unwrap() =
                    result.provider_total.unwrap().saturating_add(r.total);
                let error = r.statuses.iter().find_map(|s| s.error.clone());
                if error.is_some() || (r.publications.len() as u64) < r.total {
                    result.count_kind = CountKind::Incomplete;
                }
                result.statuses.push(ProviderStatus {
                    provider,
                    error,
                    total: Some(r.total),
                });
                let mut seen = HashSet::new();
                for (index, mut p) in r.publications.into_iter().enumerate() {
                    p.provenance = vec![source(&p)];
                    if p.doi.is_none() {
                        if let Some(ids) = aliases.get(&p.provider_id).filter(|ids| ids.len() == 1)
                        {
                            p.doi = ids.iter().next().cloned();
                        }
                    }
                    let key = identity(&p);
                    if !seen.insert(key.clone()) {
                        continue;
                    }
                    *ranks.entry(key.clone()).or_default() += 1.0 / (60.0 + index as f64 + 1.0);
                    if let Some(existing) = records.get_mut(&key) {
                        reconcile(existing, &p);
                    } else {
                        records.insert(key, p);
                    }
                }
            }
            Err(e) => {
                result.count_kind = CountKind::Incomplete;
                result.statuses.push(ProviderStatus {
                    provider,
                    error: Some(e),
                    total: None,
                });
            }
        }
    }
    if !success {
        return Err(result
            .statuses
            .iter()
            .filter_map(|s| s.error.clone())
            .collect::<Vec<_>>()
            .join("; "));
    }
    result.publications = records.into_values().collect();
    result.publications.sort_by(|a, b| {
        let order = match q.sort {
            Sort::Date => b
                .year
                .cmp(&a.year)
                .then_with(|| b.publication_date.cmp(&a.publication_date)),
            Sort::Citations => b.citations.cmp(&a.citations),
            Sort::Relevance => ranks[&identity(b)].total_cmp(&ranks[&identity(a)]),
        };
        order.then_with(|| identity(a).cmp(&identity(b)))
    });
    // Enforce numeric/OA constraints on the reconciled displayed values too.
    let before = result.publications.len();
    result.publications.retain(|p| {
        q.year_from.is_none_or(|v| p.year.is_some_and(|n| n >= v))
            && q.year_to.is_none_or(|v| p.year.is_some_and(|n| n <= v))
            && q.min_citations
                .is_none_or(|v| p.citations.is_some_and(|n| n >= v))
            && q.max_citations
                .is_none_or(|v| p.citations.is_some_and(|n| n <= v))
            && (!q.open_access || p.is_oa == Some(true))
    });
    if before != result.publications.len() {
        result.count_kind = CountKind::Incomplete;
    }
    let mut bytes = 0;
    let before = result.publications.len();
    result.publications.retain(|p| {
        bytes += serde_json::to_vec(p).map_or(usize::MAX / 1000, |v| v.len());
        bytes <= 8 * 1024 * 1024
    });
    if before != result.publications.len() {
        result.count_kind = CountKind::Incomplete;
    }
    result.total = result.publications.len() as u64;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn query() -> SearchQuery {
        serde_json::from_str(r#"{"text":"test","page":1,"per_page":1,"year_from":null,"year_to":null,"min_citations":null,"max_citations":null,"open_access":false,"sort":"relevance"}"#).unwrap()
    }
    fn paper(doi: &str) -> Publication {
        let mut p = super::super::openalex::normalize(
            &serde_json::from_str(include_str!("../../../tests/fixtures/openalex.json")).unwrap(),
            "now",
        )
        .unwrap();
        p.doi = Some(doi.into());
        p
    }
    fn response(publications: Vec<Publication>, total: u64) -> SearchResult {
        SearchResult {
            next_cursor: None,
            publications,
            total,
            page: 1,
            per_page: 100,
            cached: false,
            statuses: vec![],
            snapshot_id: None,
            provider_total: None,
            count_kind: CountKind::Estimated,
        }
    }
    #[test]
    fn deduplicates_entire_snapshot_ranks_agreement_and_preserves_conflicts() {
        let a = paper("10.1234/a");
        let b = paper("10.1234/b");
        let mut other = b.clone();
        other.metric_source = "Crossref".into();
        other.journal = Some("Missing journal supplied".into());
        other.citations = Some(12);
        let r = combine(
            &query(),
            vec![
                ("OpenAlex".into(), Ok(response(vec![a.clone(), a, b], 3))),
                ("Crossref".into(), Ok(response(vec![other], 1))),
            ],
        )
        .unwrap();
        assert_eq!(r.total, 2);
        assert_eq!(r.provider_total, Some(4));
        assert_eq!(r.publications[0].doi.as_deref(), Some("10.1234/b"));
        assert_eq!(r.publications[0].provenance.len(), 2);
        assert_eq!(r.publications[0].citations, Some(12));
        assert_eq!(r.publications[0].metric_source, "Crossref");
        assert_eq!(
            r.publications[0].provenance[0].fields["citations"],
            serde_json::Value::Null
        );
    }
    #[test]
    fn bounded_or_failed_providers_never_claim_exact_total() {
        let r = combine(
            &query(),
            vec![
                ("A".into(), Ok(response(vec![paper("10.1234/a")], 500))),
                ("B".into(), Err("offline".into())),
            ],
        )
        .unwrap();
        assert_eq!(r.count_kind, CountKind::Incomplete);
        assert_eq!(r.total, 1);
        assert!(combine(&query(), vec![("A".into(), Err("offline".into()))]).is_err());
    }
    struct PagedFixture {
        calls: std::sync::atomic::AtomicUsize,
        fail_second: bool,
    }
    #[async_trait::async_trait]
    impl PublicationProvider for PagedFixture {
        async fn search(&self, q: &SearchQuery) -> Result<SearchResult, String> {
            self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if q.page == 2 && self.fail_second {
                return Err("fixture offline".into());
            }
            if q.page > 1 {
                assert_eq!(q.provider_cursor, Some(format!("cursor{}", q.page - 1)));
            }
            let mut r = response(
                (0..100)
                    .map(|i| paper(&format!("10.1234/{}-{i}", q.page)))
                    .collect(),
                1000,
            );
            r.next_cursor = Some(format!("cursor{}", q.page));
            Ok(r)
        }
    }
    #[tokio::test]
    async fn collection_is_bounded_and_carries_provider_cursors() {
        let p = PagedFixture {
            calls: std::sync::atomic::AtomicUsize::new(0),
            fail_second: false,
        };
        let r = collect(&p, &query()).await.unwrap();
        assert_eq!(r.publications.len(), 300);
        assert_eq!(p.calls.load(std::sync::atomic::Ordering::SeqCst), 3);
        let p = PagedFixture {
            calls: std::sync::atomic::AtomicUsize::new(0),
            fail_second: true,
        };
        let r = collect(&p, &query()).await.unwrap();
        assert_eq!(r.publications.len(), 100);
        assert_eq!(r.statuses[0].error.as_deref(), Some("fixture offline"));
    }
    #[test]
    fn provider_id_bridges_missing_doi_without_title_matching() {
        let a = paper("10.1234/a");
        let mut b = a.clone();
        b.doi = None;
        let mut c = b.clone();
        c.id = "distinct".into();
        c.provider_id = "https://openalex.org/W999".into();
        let r = combine(
            &query(),
            vec![
                ("A".into(), Ok(response(vec![b, c], 2))),
                ("B".into(), Ok(response(vec![a], 1))),
            ],
        )
        .unwrap();
        assert_eq!(r.total, 2);
        assert_eq!(
            r.publications[0].provenance[0].fields["doi"],
            serde_json::Value::Null
        );
        assert_eq!(r.publications[0].doi.as_deref(), Some("10.1234/a"));
    }
    #[test]
    fn reconciled_filters_keep_unknown_distinct_from_zero() {
        let mut q = query();
        q.min_citations = Some(0);
        let mut known = paper("10.1234/known");
        known.citations = Some(0);
        let r = combine(
            &q,
            vec![(
                "A".into(),
                Ok(response(vec![paper("10.1234/unknown"), known], 2)),
            )],
        )
        .unwrap();
        assert_eq!(r.total, 1);
        assert_eq!(r.publications[0].citations, Some(0));
        assert_eq!(r.count_kind, CountKind::Incomplete);
    }
}
