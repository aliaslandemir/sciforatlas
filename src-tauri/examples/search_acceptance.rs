//! Opt-in, read-only live provider check. Stores only a temporary snapshot cache.
use sciforatlas_core::{
    application::{search_publications, AppState},
    domain::SearchQuery,
};
#[tokio::main]
async fn main() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    let state = AppState::new(&dir.path().join("acceptance.db"))?;
    let mut query: SearchQuery=serde_json::from_str(r#"{"providers":["OpenAlex","Crossref","Europe PMC"],"text":"biodiversity","page":1,"per_page":25,"year_from":null,"year_to":null,"min_citations":null,"max_citations":null,"open_access":false,"sort":"relevance"}"#).unwrap();
    let first =
        search_publications(&state, query.clone(), uuid::Uuid::new_v4().to_string()).await?;
    println!(
        "Live snapshot: {} unique retrieved, count={:?}; statuses={:?}",
        first.total, first.count_kind, first.statuses
    );
    if first.total <= 25 {
        return Err("Not enough live results to verify pagination.".into());
    }
    query.snapshot_id = first.snapshot_id.clone();
    query.page = 2;
    let second =
        search_publications(&state, query.clone(), uuid::Uuid::new_v4().to_string()).await?;
    assert!(second.cached);
    assert!(first.publications.iter().all(|a| second
        .publications
        .iter()
        .all(|b| a.id != b.id && (a.doi.is_none() || a.doi != b.doi))));
    query.page = 1;
    let again =
        search_publications(&state, query.clone(), uuid::Uuid::new_v4().to_string()).await?;
    assert_eq!(again.publications, first.publications);
    assert_eq!(again.snapshot_id, first.snapshot_id);
    println!("PASS: disjoint 25-row pages, cached continuation and stable back navigation.");
    query.snapshot_id = None;
    query.text = "\"biodiversity\" AND (\"forest\" OR \"soil\") NOT \"marine\"".into();
    query.year_from = Some(2018);
    query.year_to = Some(2024);
    query.open_access = true;
    query.min_citations = Some(0);
    let filtered = search_publications(&state, query, uuid::Uuid::new_v4().to_string()).await?;
    println!(
        "Boolean/filter snapshot: {} unique; statuses={:?}",
        filtered.total, filtered.statuses
    );
    assert!(filtered
        .statuses
        .iter()
        .any(|s| s.provider == "Crossref" && s.error.is_some()));
    assert!(filtered
        .statuses
        .iter()
        .filter(|s| s.provider != "Crossref")
        .all(|s| s.error.is_none()));
    assert!(!filtered.publications.is_empty());
    assert!(filtered.publications.iter().all(|p| p
        .year
        .is_some_and(|y| (2018..=2024).contains(&y))
        && p.is_oa == Some(true)
        && p.citations.is_some()));
    println!("PASS: live Boolean requests and reconciled date/OA/citation filters; unsupported Crossref query is explicitly reported.");
    Ok(())
}
