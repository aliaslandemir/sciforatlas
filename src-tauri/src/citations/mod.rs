use crate::{
    domain::Publication,
    providers::{
        http::{array, Http},
        openalex,
    },
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet, VecDeque};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Edge {
    pub source: String,
    pub target: String,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Progress {
    pub offset: usize,
    pub done: bool,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Graph {
    pub session_id: String,
    pub seed_id: String,
    pub publications: Vec<Publication>,
    pub edges: Vec<Edge>,
    pub truncated: bool,
    pub progress: BTreeMap<String, Progress>,
    pub warnings: Vec<String>,
    pub requests_used: u32,
    pub cache_hits: u32,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Options {
    pub direction: String,
    pub depth: u32,
    pub max_nodes: usize,
    pub max_edges: usize,
    pub request_budget: u32,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            direction: "references".into(),
            depth: 2,
            max_nodes: 100,
            max_edges: 500,
            request_budget: 8,
        }
    }
}
impl Options {
    pub fn validate(&self) -> Result<(), String> {
        if !["references", "citations", "both"].contains(&self.direction.as_str())
            || !(1..=4).contains(&self.depth)
            || !(2..=500).contains(&self.max_nodes)
            || !(1..=2000).contains(&self.max_edges)
            || !(1..=30).contains(&self.request_budget)
        {
            return Err("Use depth 1–4, 2–500 nodes, 1–2,000 edges and 1–30 API attempts.".into());
        }
        Ok(())
    }
}
pub fn work_id(id: &str) -> Result<String, String> {
    let id = id.strip_prefix("https://openalex.org/").unwrap_or(id);
    if !id.starts_with('W')
        || id.len() < 2
        || id.len() > 30
        || !id[1..].bytes().all(|b| b.is_ascii_digit())
    {
        return Err("Choose an OpenAlex publication or enter its W identifier.".into());
    }
    Ok(format!("https://openalex.org/{id}"))
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Response {
    pub data: Value,
    pub retrieved_at: String,
}
#[async_trait::async_trait]
pub trait Source: Sync {
    async fn get(&self, url: reqwest::Url) -> Result<Response, String>;
}
fn work_url(id: &str) -> reqwest::Url {
    reqwest::Url::parse(&format!(
        "https://api.openalex.org/works/{}",
        id.rsplit('/').next().unwrap()
    ))
    .unwrap()
}
fn add_edge(graph: &mut Graph, source: &str, target: &str, options: &Options) -> bool {
    if source == target {
        return true;
    }
    if graph
        .edges
        .iter()
        .any(|e| e.source == source && e.target == target)
    {
        return true;
    }
    if graph.edges.len() >= options.max_edges {
        return false;
    }
    graph.edges.push(Edge {
        source: source.into(),
        target: target.into(),
    });
    true
}
// Breadth first, one 20-record neighbor page per visited work/direction per operation.
// Persistent offsets let later operations continue instead of replacing the network.
pub async fn traverse(
    source: &dyn Source,
    id: &str,
    options: &Options,
    previous: Option<Graph>,
) -> Result<Graph, String> {
    options.validate()?;
    let id = work_id(id)?;
    let mut graph = previous.unwrap_or_else(|| Graph {
        session_id: uuid::Uuid::new_v4().to_string(),
        seed_id: id.clone(),
        ..Graph::default()
    });
    if graph.publications.len() > options.max_nodes || graph.edges.len() > options.max_edges {
        return Err(
            "Limits are below the current network size. Increase them or start a new network."
                .into(),
        );
    }
    if !graph.publications.is_empty() && !graph.publications.iter().any(|p| p.id == id) {
        return Err("Expansion must start from a paper already in this network.".into());
    }
    let mut publication_bytes = serde_json::to_vec(&graph.publications)
        .map_err(|e| e.to_string())?
        .len();
    graph.warnings.clear();
    graph.truncated = false;
    let mut queue = VecDeque::from([(id, 0)]);
    let mut visited = HashSet::new();
    let directions = if options.direction == "both" {
        vec!["references", "citations"]
    } else {
        vec![options.direction.as_str()]
    };
    while let Some((current, depth)) = queue.pop_front() {
        if !visited.insert(current.clone()) {
            continue;
        }
        if depth >= options.depth {
            graph.truncated = true;
            continue;
        }
        let needs_root = !graph.publications.iter().any(|p| p.id == current)
            || directions.iter().any(|d| {
                *d == "references"
                    && !graph
                        .progress
                        .get(&format!("{current}|{d}"))
                        .is_some_and(|p| p.done)
            });
        let root = if needs_root {
            match source.get(work_url(&current)).await {
                Ok(root) => Some(root),
                Err(e) => {
                    if graph.publications.is_empty() {
                        return Err(e);
                    }
                    graph.warnings.push(e);
                    graph.truncated = true;
                    break;
                }
            }
        } else {
            None
        };
        if let Some(root) = &root {
            if !graph.publications.iter().any(|p| p.id == current) {
                let publication = openalex::normalize(&root.data, &root.retrieved_at)?;
                if publication.id != current {
                    return Err("Provider returned a different root identifier.".into());
                }
                publication_bytes += serde_json::to_vec(&publication)
                    .map_err(|e| e.to_string())?
                    .len();
                if publication_bytes > 8 * 1024 * 1024 {
                    return Err("Root metadata exceeds the 8 MiB graph budget.".into());
                }
                graph.publications.push(publication);
            }
        }
        for direction in &directions {
            let key = format!("{current}|{direction}");
            let progress = graph.progress.get(&key).cloned().unwrap_or_default();
            if progress.done {
                continue;
            }
            let mut url = reqwest::Url::parse("https://api.openalex.org/works").unwrap();
            let mut reference_count = 0;
            if *direction == "references" {
                let refs = array(
                    &root.as_ref().ok_or("Reference metadata unavailable.")?.data
                        ["referenced_works"],
                )
                .iter()
                .filter_map(|v| v.as_str())
                .filter_map(|v| work_id(v).ok())
                .collect::<Vec<_>>();
                reference_count = refs.len();
                let batch = refs
                    .iter()
                    .skip(progress.offset)
                    .take(20)
                    .map(|id| id.rsplit('/').next().unwrap())
                    .collect::<Vec<_>>();
                if batch.is_empty() {
                    graph.progress.insert(
                        key,
                        Progress {
                            offset: progress.offset,
                            done: true,
                        },
                    );
                    continue;
                }
                url.query_pairs_mut()
                    .append_pair("filter", &format!("openalex:{}", batch.join("|")))
                    .append_pair("per_page", "20");
            } else {
                // Node budget limits pagination far below the provider's basic-paging ceiling.
                url.query_pairs_mut()
                    .append_pair(
                        "filter",
                        &format!("cites:{}", current.rsplit('/').next().unwrap()),
                    )
                    .append_pair("per_page", "20")
                    .append_pair("page", &(progress.offset / 20 + 1).to_string())
                    .append_pair("sort", "cited_by_count:desc");
            }
            let response = match source.get(url).await {
                Ok(r) => r,
                Err(e) => {
                    graph.warnings.push(e);
                    graph.truncated = true;
                    break;
                }
            };
            let rows = response.data["results"]
                .as_array()
                .ok_or("OpenAlex response missing results.")?;
            let mut consumed = true;
            for row in rows {
                let p = openalex::normalize(row, &response.retrieved_at)?;
                if p.id == current {
                    continue;
                }
                work_id(&p.id)?;
                let known = graph.publications.iter().any(|old| old.id == p.id);
                let bytes = serde_json::to_vec(&p).map_err(|e| e.to_string())?.len();
                if !known && publication_bytes + bytes > 8 * 1024 * 1024 {
                    consumed = false;
                    break;
                }
                if !known && graph.publications.len() >= options.max_nodes {
                    consumed = false;
                    break;
                }
                let (from, to) = if *direction == "references" {
                    (&current, &p.id)
                } else {
                    (&p.id, &current)
                };
                if !add_edge(&mut graph, from, to, options) {
                    consumed = false;
                    break;
                }
                if !known {
                    publication_bytes += bytes;
                    graph.publications.push(p);
                }
            }
            if consumed {
                let offset = progress.offset + 20;
                let done = if *direction == "references" {
                    offset >= reference_count
                } else {
                    rows.is_empty()
                        || response.data["meta"]["count"]
                            .as_u64()
                            .is_some_and(|n| offset as u64 >= n)
                };
                graph.progress.insert(key, Progress { offset, done });
            } else {
                graph.truncated = true;
                graph.warnings.push(
                    "Node, edge or 8 MiB metadata limit reached; increase node/edge limits or start a smaller network.".into(),
                );
            }
            if !consumed {
                break;
            }
        }
        // Existing edges remain traversable when a user raises depth on a cached network.
        for edge in &graph.edges {
            if directions.contains(&"references") && edge.source == current {
                queue.push_back((edge.target.clone(), depth + 1));
            }
            if directions.contains(&"citations") && edge.target == current {
                queue.push_back((edge.source.clone(), depth + 1));
            }
        }
        if !graph.warnings.is_empty() {
            break;
        }
    }
    graph.truncated |= graph.progress.values().any(|p| !p.done);
    graph.warnings.sort();
    graph.warnings.dedup();
    Ok(graph)
}
struct LiveSource<'a> {
    http: &'a Http,
    remaining: std::sync::atomic::AtomicU32,
}
#[async_trait::async_trait]
impl Source for LiveSource<'_> {
    async fn get(&self, url: reqwest::Url) -> Result<Response, String> {
        Ok(Response {
            data: self.http.get_budgeted(url, &self.remaining).await?,
            retrieved_at: chrono::Utc::now().to_rfc3339(),
        })
    }
}
// Retains the existing example API, now using the bounded traversal engine.
pub async fn explore(http: &Http, id: &str, direction: &str) -> Result<Graph, String> {
    let options = Options {
        direction: direction.into(),
        depth: 1,
        max_nodes: 41,
        request_budget: 2,
        ..Options::default()
    };
    let source = LiveSource {
        http,
        remaining: std::sync::atomic::AtomicU32::new(2),
    };
    traverse(&source, id, &options, None).await
}
#[cfg(test)]
mod tests;
