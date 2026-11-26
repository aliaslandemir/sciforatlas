use super::*;
use std::sync::Mutex;
struct Fixture {
    calls: Mutex<Vec<String>>,
}
fn work(n: u32) -> Value {
    serde_json::json!({"id":format!("https://openalex.org/W{n}"),"title":format!("Fixture {n}"),"publication_year":2000+n,"referenced_works":if n<4 {vec![format!("https://openalex.org/W{}",n+1)]}else{vec![]}})
}
#[async_trait::async_trait]
impl Source for Fixture {
    async fn get(&self, url: reqwest::Url) -> Result<Response, String> {
        self.calls.lock().unwrap().push(url.to_string());
        let data = if let Some(n) = url.path().strip_prefix("/works/W") {
            work(n.parse().unwrap())
        } else {
            let filter = url
                .query_pairs()
                .find(|(k, _)| k == "filter")
                .unwrap()
                .1
                .into_owned();
            let n: u32 = filter.rsplit('W').next().unwrap().parse().unwrap();
            serde_json::json!({"results":[work(if filter.starts_with("cites:"){n.saturating_sub(1).max(1)}else{n})],"meta":{"count":1}})
        };
        Ok(Response {
            data,
            retrieved_at: "fixture-time".into(),
        })
    }
}
#[tokio::test]
async fn multi_hop_cycles_and_incremental_expansion_preserve_seed() {
    let source = Fixture {
        calls: Mutex::new(vec![]),
    };
    let options = Options {
        depth: 2,
        ..Options::default()
    };
    let graph = traverse(&source, "W1", &options, None).await.unwrap();
    assert_eq!(graph.publications.len(), 3);
    assert_eq!(graph.edges.len(), 2);
    let next = traverse(&source, "W3", &options, Some(graph))
        .await
        .unwrap();
    assert_eq!(next.publications.len(), 4);
    assert_eq!(next.seed_id, "https://openalex.org/W1");
    let reverse = Options {
        direction: "both".into(),
        depth: 4,
        ..options
    };
    let graph = traverse(&source, "W2", &reverse, Some(next)).await.unwrap();
    let edges = graph
        .edges
        .iter()
        .map(|e| (&e.source, &e.target))
        .collect::<HashSet<_>>();
    assert_eq!(edges.len(), graph.edges.len());
    assert!(graph.publications.len() <= 4);
}
#[tokio::test]
async fn limits_and_invalid_input_are_enforced() {
    let source = Fixture {
        calls: Mutex::new(vec![]),
    };
    let options = Options {
        depth: 4,
        max_nodes: 2,
        max_edges: 1,
        ..Options::default()
    };
    let graph = traverse(&source, "W1", &options, None).await.unwrap();
    assert_eq!(graph.publications.len(), 2);
    assert_eq!(graph.edges.len(), 1);
    assert!(graph.truncated);
    assert!(traverse(&source, "https://evil.test/W1", &options, None)
        .await
        .is_err());
    assert!(traverse(
        &source,
        "W1",
        &Options {
            depth: 5,
            ..options
        },
        None
    )
    .await
    .is_err());
}
