pub mod query;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Publication {
    #[serde(default)]
    pub research_metrics: Option<ResearchMetrics>,
    #[serde(default)]
    pub provenance: Vec<PublicationSource>,
    pub id: String,
    pub provider_id: String,
    pub doi: Option<String>,
    pub title: String,
    pub authors: Vec<String>,
    pub year: Option<u16>,
    #[serde(default)]
    pub publication_date: Option<String>,
    pub journal: Option<String>,
    pub citations: Option<u64>,
    pub abstract_text: Option<String>,
    pub is_oa: Option<bool>,
    pub landing_url: Option<String>,
    pub pdf_url: Option<String>,
    pub publication_type: Option<String>,
    pub metric_source: String,
    pub retrieved_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResearchMetrics {
    pub fwci: Option<f64>,
    pub citation_percentile: Option<f64>,
    pub topic_id: Option<String>,
    pub topic_name: Option<String>,
    pub subfield: Option<String>,
    pub source: String,
    pub retrieved_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PublicationSource {
    pub provider: String,
    pub provider_id: String,
    pub retrieved_at: String,
    pub fields: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sort {
    Relevance,
    Citations,
    Date,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchQuery {
    #[serde(default)]
    pub refresh: bool,
    #[serde(skip)]
    pub provider_cursor: Option<String>,
    #[serde(default)]
    pub snapshot_id: Option<String>,
    #[serde(default = "default_providers")]
    pub providers: Vec<String>,
    pub text: String,
    pub page: u32,
    pub per_page: u32,
    pub year_from: Option<u16>,
    pub year_to: Option<u16>,
    pub min_citations: Option<u64>,
    pub max_citations: Option<u64>,
    pub open_access: bool,
    pub sort: Sort,
}
pub fn default_providers() -> Vec<String> {
    vec!["OpenAlex".into()]
}
impl SearchQuery {
    pub fn validate(&self) -> Result<(), String> {
        if self
            .snapshot_id
            .as_ref()
            .is_some_and(|id| uuid::Uuid::parse_str(id).is_err())
        {
            return Err("Invalid search snapshot. Start a new search.".into());
        }
        if self
            .providers
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len()
            != self.providers.len()
        {
            return Err("Select each provider only once.".into());
        }
        if self.providers.is_empty()
            || self.providers.len() > 3
            || self
                .providers
                .iter()
                .any(|p| !["OpenAlex", "Crossref", "Europe PMC"].contains(&p.as_str()))
        {
            return Err("Select one to three supported providers.".into());
        }
        if self.text.trim().is_empty() || self.text.len() > 1000 {
            return Err("Enter a search between 1 and 1,000 bytes.".into());
        }
        if !(1..=100).contains(&self.per_page)
            || self.page == 0
            || u64::from(self.page) * u64::from(self.per_page) > 10000
        {
            return Err(
                "OpenAlex pagination is limited to the first 10,000 results. Refine your search."
                    .into(),
            );
        }
        if normalize_doi(&self.text).is_some_and(|doi| doi.contains([',', '|', '"', '\\'])) {
            return Err("This DOI contains unsupported provider-filter delimiters.".into());
        }
        crate::domain::query::boolean_query(&self.text)?;
        for y in [self.year_from, self.year_to].into_iter().flatten() {
            if !(1000..=3000).contains(&y) {
                return Err("Years must be between 1000 and 3000.".into());
            }
        }
        if self.year_from.zip(self.year_to).is_some_and(|(a, b)| a > b)
            || self
                .min_citations
                .zip(self.max_citations)
                .is_some_and(|(a, b)| a > b)
        {
            return Err("The minimum cannot exceed the maximum.".into());
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    #[serde(skip)]
    pub next_cursor: Option<String>,
    #[serde(default)]
    pub snapshot_id: Option<String>,
    #[serde(default)]
    pub count_kind: CountKind,
    #[serde(default)]
    pub provider_total: Option<u64>,
    #[serde(default)]
    pub statuses: Vec<ProviderStatus>,
    pub publications: Vec<Publication>,
    pub total: u64,
    pub page: u32,
    pub per_page: u32,
    pub cached: bool,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum CountKind {
    Exact,
    #[default]
    Estimated,
    Incomplete,
}

pub fn normalize_doi(input: &str) -> Option<String> {
    let lower = input.trim().to_lowercase();
    let value = lower
        .strip_prefix("https://doi.org/")
        .or_else(|| lower.strip_prefix("http://doi.org/"))
        .or_else(|| lower.strip_prefix("https://dx.doi.org/"))
        .or_else(|| lower.strip_prefix("doi:"))
        .unwrap_or(&lower)
        .trim();
    let (prefix, suffix) = value.split_once('/')?;
    if !prefix.starts_with("10.")
        || prefix.len() < 7
        || !prefix[3..].chars().all(|c| c.is_ascii_digit())
        || suffix.is_empty()
        || value.chars().any(char::is_whitespace)
    {
        return None;
    }
    Some(value.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn doi_normalization() {
        assert_eq!(
            normalize_doi(" HTTPS://DOI.ORG/10.1234/ABC "),
            Some("10.1234/abc".into())
        );
        assert_eq!(normalize_doi("not a DOI"), None);
        assert_eq!(normalize_doi("10.1234/"), None);
    }
    #[test]
    fn doi_filter_delimiters_cannot_override_search_constraints() {
        let mut q: SearchQuery = serde_json::from_str(r#"{"text":"10.1234/test,from-pub-date:2000","page":1,"per_page":25,"year_from":null,"year_to":null,"min_citations":null,"max_citations":null,"open_access":false,"sort":"relevance"}"#).unwrap();
        assert!(q.validate().unwrap_err().contains("delimiters"));
        q.text = "https://doi.org/10.1234/valid(1)".into();
        assert!(q.validate().is_ok());
    }
    #[test]
    fn invalid_ranges_and_pagination() {
        let mut q: SearchQuery = serde_json::from_str(r#"{"text":"climate","page":1,"per_page":25,"year_from":2025,"year_to":2020,"min_citations":null,"max_citations":null,"open_access":false,"sort":"relevance"}"#).unwrap();
        assert!(q.validate().is_err());
        q.year_to = Some(2026);
        assert!(q.validate().is_ok());
        q.page = u32::MAX;
        assert!(q.validate().is_err());
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderStatus {
    #[serde(default)]
    pub total: Option<u64>,
    pub provider: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Monitor {
    pub id: String,
    pub query: SearchQuery,
    pub seen: Vec<String>,
    pub checked_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct YearCount {
    pub year: Option<u16>,
    pub count: u64,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct TimelineResult {
    pub years: Vec<YearCount>,
    pub publications: Vec<Publication>,
    pub total: u64,
    pub page: u32,
}
