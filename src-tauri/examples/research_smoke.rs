use sciforatlas_core::{
    citations, datasets,
    domain::{SearchQuery, Sort},
    providers::{http::Http, unified::Unified, PublicationProvider},
};
#[tokio::main]
async fn main() {
    let provider = Unified::new().unwrap();
    let query = SearchQuery {
        refresh: false,
        provider_cursor: None,
        snapshot_id: None,
        providers: vec!["OpenAlex".into(), "Crossref".into(), "Europe PMC".into()],
        text: "biodiversity".into(),
        page: 1,
        per_page: 3,
        year_from: None,
        year_to: None,
        min_citations: None,
        max_citations: None,
        open_access: false,
        sort: Sort::Relevance,
    };
    match provider.search(&query).await {
        Ok(r) => {
            println!(
                "Literature: {} normalized records; {:?}",
                r.publications.len(),
                r.statuses
            );
        }
        Err(e) => println!("Literature ERROR: {e}"),
    }
    let http = Http::new().unwrap();
    for direction in ["references", "citations"] {
        match citations::explore(&http, "W2741809807", direction).await {
            Ok(g) => println!(
                "Graph {direction}: {} nodes, {} edges, truncated={}",
                g.publications.len(),
                g.edges.len(),
                g.truncated
            ),
            Err(e) => println!("Graph {direction} ERROR: {e}"),
        }
    }
    for provider in ["DataCite", "Zenodo"] {
        match datasets::search(&http, "biodiversity", provider, 1).await {
            Ok(r) => println!(
                "{provider}: {} records / {} total",
                r.datasets.len(),
                r.total
            ),
            Err(e) => println!("{provider} ERROR: {e}"),
        }
    }
}
