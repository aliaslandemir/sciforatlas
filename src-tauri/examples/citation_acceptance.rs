//! Opt-in live OpenAlex validation with a temporary persistent citation cache.
use sciforatlas_core::{
    application::{explore_network, AppState},
    citations::Options,
};
#[tokio::main]
async fn main() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    let path = dir.path().join("citations.db");
    let state = AppState::new(&path)?;
    let options = Options {
        direction: "both".into(),
        depth: 2,
        max_nodes: 80,
        max_edges: 200,
        request_budget: 6,
    };
    let first = explore_network(
        &state,
        "W2741809807".into(),
        options.clone(),
        None,
        uuid::Uuid::new_v4().to_string(),
    )
    .await?;
    assert!(first.publications.len() > 1);
    assert!(first.requests_used <= 6);
    assert!(first.publications.len() <= 80);
    assert!(first.edges.len() <= 200);
    assert!(
        first
            .edges
            .iter()
            .any(|e| e.source != first.seed_id && e.target != first.seed_id),
        "Expected a verified second-hop edge"
    );
    let metrics = first
        .publications
        .iter()
        .filter(|p| {
            p.research_metrics
                .as_ref()
                .is_some_and(|m| m.fwci.is_some() || m.citation_percentile.is_some())
        })
        .count();
    println!("Live both-directions depth 2: {} nodes, {} edges, {} attempts, {} cache hits, {} normalized metrics; warnings={:?}",first.publications.len(),first.edges.len(),first.requests_used,first.cache_hits,metrics,first.warnings);
    let second = explore_network(
        &state,
        "W2741809807".into(),
        Options {
            max_nodes: 120,
            ..options.clone()
        },
        Some(first.session_id.clone()),
        uuid::Uuid::new_v4().to_string(),
    )
    .await?;
    assert!(first
        .publications
        .iter()
        .all(|p| second.publications.iter().any(|q| q.id == p.id)));
    assert_eq!(second.seed_id, first.seed_id);
    assert!(second.requests_used <= 6);
    println!(
        "Incremental: {} nodes, {} edges, {} attempts, {} cache hits",
        second.publications.len(),
        second.edges.len(),
        second.requests_used,
        second.cache_hits
    );
    drop(state);
    let state = AppState::new(&path)?;
    let cached = explore_network(
        &state,
        "W2741809807".into(),
        Options {
            depth: 1,
            request_budget: 1,
            ..options
        },
        None,
        uuid::Uuid::new_v4().to_string(),
    )
    .await?;
    assert_eq!(cached.requests_used, 0);
    assert!(cached
        .publications
        .iter()
        .all(|p| first.publications.iter().any(|q| p == q)));
    assert!(cached.edges.iter().all(|e| first.edges.contains(e)));
    println!("PASS: repeated graph after restart used {} cache hits and no network; original timestamps preserved.",cached.cache_hits);
    // Optional output is a real-provider artifact for offline UI inspection, never a fallback.
    if let Some(path) = std::env::args().nth(1) {
        std::fs::write(path, serde_json::to_vec_pretty(&second).unwrap())
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
