//! Live smoke check, never used by unit tests: cargo run --example search -- 'climate change'
use sciforatlas_core::{
    database::Database,
    domain::{SearchQuery, Sort},
    providers::{openalex::OpenAlex, PublicationProvider},
};
#[tokio::main]
async fn main() -> Result<(), String> {
    let text = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "climate change".into());
    let query = SearchQuery {
        refresh: false,
        provider_cursor: None,
        snapshot_id: None,
        providers: vec!["OpenAlex".into()],
        text,
        page: 1,
        per_page: 5,
        year_from: Some(2020),
        year_to: None,
        min_citations: None,
        max_citations: None,
        open_access: false,
        sort: Sort::Relevance,
    };
    let result = OpenAlex::new()?.search(&query).await?;
    println!(
        "{} matches; {} returned",
        result.total,
        result.publications.len()
    );
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    let mut db = Database::open(&dir.path().join("smoke.db"))?;
    for p in result.publications {
        println!("{} | {:?}", p.title, p.year);
        db.save(p)?;
    }
    println!("{} publications persisted", db.list("", 1)?.total);
    Ok(())
}
