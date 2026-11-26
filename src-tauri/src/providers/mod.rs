pub mod openalex;
use crate::domain::{SearchQuery, SearchResult};
#[async_trait::async_trait]
pub trait PublicationProvider: Send + Sync {
    async fn search(&self, query: &SearchQuery) -> Result<SearchResult, String>;
}

pub mod additional;
pub mod http;
pub mod unified;
