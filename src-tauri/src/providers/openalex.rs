use super::{http::string, PublicationProvider};
use crate::domain::{normalize_doi, Publication, SearchQuery, SearchResult, Sort};
use serde::Deserialize;
use serde_json::Value;

pub struct OpenAlex {
    http: super::http::Http,
}
impl OpenAlex {
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            http: super::http::Http::new()?,
        })
    }
    pub fn url(query: &SearchQuery) -> Result<reqwest::Url, String> {
        query.validate()?;
        let mut url =
            reqwest::Url::parse("https://api.openalex.org/works").map_err(|e| e.to_string())?;
        let mut filters = Vec::new();
        let doi = normalize_doi(&query.text);
        if let Some(doi) = &doi {
            // Quotes protect provider filter delimiters. Quotes within identifiers are rejected.
            if doi.contains('"') || doi.contains('\\') {
                return Err("Unsupported DOI quoting.".into());
            }
            filters.push(format!("doi:\"https://doi.org/{doi}\""));
        }
        if let Some(y) = query.year_from {
            filters.push(format!("from_publication_date:{y}-01-01"));
        }
        if let Some(y) = query.year_to {
            filters.push(format!("to_publication_date:{y}-12-31"));
        }
        if let Some(n) = query.min_citations {
            filters.push(format!("cited_by_count:>{}", i128::from(n) - 1));
        }
        if let Some(n) = query.max_citations {
            filters.push(format!("cited_by_count:<{}", u128::from(n) + 1));
        }
        if query.open_access {
            filters.push("is_oa:true".into());
        }
        let mut pairs = url.query_pairs_mut();
        pairs
            .append_pair("page", &query.page.to_string())
            .append_pair("per_page", &query.per_page.to_string());
        if doi.is_none() {
            pairs.append_pair(
                "search",
                &crate::domain::query::boolean_query(&query.text)?
                    .unwrap_or_else(|| query.text.trim().to_owned()),
            );
        }
        if !filters.is_empty() {
            pairs.append_pair("filter", &filters.join(","));
        }
        match query.sort {
            Sort::Citations => {
                pairs.append_pair("sort", "cited_by_count:desc");
            }
            Sort::Date => {
                pairs.append_pair("sort", "publication_date:desc");
            }
            Sort::Relevance => {}
        }
        drop(pairs);
        Ok(url)
    }
}
#[derive(Deserialize)]
struct Response {
    meta: Meta,
    results: Vec<Value>,
}
#[derive(Deserialize)]
struct Meta {
    count: u64,
}
fn https(v: &Value) -> Option<String> {
    string(v).filter(|s| reqwest::Url::parse(s).is_ok_and(|u| u.scheme() == "https"))
}
fn research_metrics(v: &Value, retrieved_at: &str) -> Option<crate::domain::ResearchMetrics> {
    let fwci = v["fwci"].as_f64().filter(|v| v.is_finite() && *v >= 0.0);
    let citation_percentile = v["citation_normalized_percentile"]["value"]
        .as_f64()
        .filter(|v| v.is_finite() && (0.0..=1.0).contains(v));
    let topic_name = string(&v["primary_topic"]["display_name"]);
    if fwci.is_none() && citation_percentile.is_none() && topic_name.is_none() {
        return None;
    }
    Some(crate::domain::ResearchMetrics {
        fwci,
        citation_percentile,
        topic_id: string(&v["primary_topic"]["id"]),
        topic_name,
        subfield: string(&v["primary_topic"]["subfield"]["display_name"]),
        source: "OpenAlex".into(),
        retrieved_at: retrieved_at.into(),
    })
}
pub fn normalize(v: &Value, retrieved_at: &str) -> Result<Publication, String> {
    let provider_id = string(&v["id"])
        .filter(|s| s.starts_with("https://openalex.org/W"))
        .ok_or("OpenAlex returned a work without a valid identifier.")?;
    let abstract_text = v["abstract_inverted_index"].as_object().and_then(|index| {
        let mut words = Vec::new();
        for (word, positions) in index {
            if let Some(positions) = positions.as_array() {
                for position in positions {
                    if let Some(p) = position.as_u64().filter(|p| *p < 100_000) {
                        words.push((p, word.as_str()));
                    }
                }
            }
        }
        words.sort_unstable_by_key(|(p, _)| *p);
        if words.is_empty() {
            None
        } else {
            Some(
                words
                    .into_iter()
                    .map(|(_, w)| w)
                    .collect::<Vec<_>>()
                    .join(" "),
            )
        }
    });
    Ok(Publication {
        research_metrics: research_metrics(v, retrieved_at),
        provenance: vec![],
        id: provider_id.clone(),
        provider_id,
        doi: v["doi"].as_str().and_then(normalize_doi),
        title: string(&v["title"]).unwrap_or_else(|| "Untitled publication".into()),
        authors: v["authorships"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .filter_map(|a| string(&a["author"]["display_name"]))
                    .collect()
            })
            .unwrap_or_default(),
        year: v["publication_year"]
            .as_u64()
            .and_then(|n| u16::try_from(n).ok()),
        publication_date: string(&v["publication_date"])
            .filter(|date| chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok()),
        journal: string(&v["primary_location"]["source"]["display_name"]),
        citations: v["cited_by_count"].as_u64(),
        abstract_text,
        is_oa: v["open_access"]["is_oa"].as_bool(),
        landing_url: https(&v["primary_location"]["landing_page_url"]),
        pdf_url: if v["open_access"]["is_oa"] == true {
            https(&v["best_oa_location"]["pdf_url"])
        } else {
            None
        },
        publication_type: string(&v["type"]),
        metric_source: "OpenAlex".into(),
        retrieved_at: retrieved_at.into(),
    })
}
#[async_trait::async_trait]
impl PublicationProvider for OpenAlex {
    async fn search(&self, query: &SearchQuery) -> Result<SearchResult, String> {
        let url = Self::url(query)?;
        let response: Response = serde_json::from_value(self.http.get(url).await?)
            .map_err(|_| "OpenAlex returned an unexpected response format.")?;
        let retrieved = chrono::Utc::now().to_rfc3339();
        let publications = response
            .results
            .iter()
            .map(|v| normalize(v, &retrieved))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(SearchResult {
            next_cursor: None,
            snapshot_id: None,
            count_kind: crate::domain::CountKind::Estimated,
            provider_total: None,
            statuses: vec![],
            publications,
            total: response.meta.count,
            page: query.page,
            per_page: query.per_page,
            cached: false,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixture_missing_is_not_zero() {
        let v: Value =
            serde_json::from_str(include_str!("../../../tests/fixtures/openalex.json")).unwrap();
        let p = normalize(&v, "2026-11-25T00:00:00Z").unwrap();
        assert_eq!(p.citations, None);
        assert_eq!(p.is_oa, Some(false));
        assert_eq!(p.doi, Some("10.1234/test".into()));
        assert_eq!(p.abstract_text, Some("A test abstract".into()));
        assert_eq!(p.pdf_url, None);
    }
    #[test]
    fn publication_dates_preserve_missing_and_valid_values() {
        let mut v: Value =
            serde_json::from_str(include_str!("../../../tests/fixtures/openalex.json")).unwrap();
        v["publication_date"] = serde_json::json!("2020-02-29");
        assert_eq!(
            normalize(&v, "now").unwrap().publication_date.as_deref(),
            Some("2020-02-29")
        );
        v["publication_date"] = serde_json::json!("2020-02-30");
        assert_eq!(normalize(&v, "now").unwrap().publication_date, None);
        v.as_object_mut().unwrap().remove("publication_date");
        assert_eq!(normalize(&v, "now").unwrap().publication_date, None);
    }
    #[test]
    fn filters_are_encoded_and_inclusive() {
        let q:SearchQuery=serde_json::from_str(r#"{"text":"climate & water","page":2,"per_page":25,"year_from":2000,"year_to":2020,"min_citations":0,"max_citations":10,"open_access":true,"sort":"citations"}"#).unwrap();
        let url = OpenAlex::url(&q).unwrap();
        let pairs: std::collections::HashMap<_, _> = url.query_pairs().collect();
        assert_eq!(pairs["search"], "climate & water");
        assert!(pairs["filter"].contains("cited_by_count:>-1"));
        assert!(pairs["filter"].contains("cited_by_count:<11"));
        assert_eq!(pairs["sort"], "cited_by_count:desc");
    }
    #[test]
    fn field_normalized_metrics_preserve_zero_and_reject_invalid_values() {
        let mut v: Value =
            serde_json::from_str(include_str!("../../../tests/fixtures/openalex.json")).unwrap();
        assert!(normalize(&v, "now").unwrap().research_metrics.is_none());
        v["fwci"] = serde_json::json!(0);
        v["citation_normalized_percentile"] = serde_json::json!({"value":0.75});
        v["primary_topic"] = serde_json::json!({"id":"https://openalex.org/T1","display_name":"Fixture ecology","subfield":{"display_name":"Ecology"}});
        let metrics = normalize(&v, "retrieval-time")
            .unwrap()
            .research_metrics
            .unwrap();
        assert_eq!(metrics.fwci, Some(0.0));
        assert_eq!(metrics.citation_percentile, Some(0.75));
        assert_eq!(metrics.retrieved_at, "retrieval-time");
        v["fwci"] = serde_json::json!(-1);
        v["citation_normalized_percentile"]["value"] = serde_json::json!(2);
        let metrics = normalize(&v, "now").unwrap().research_metrics.unwrap();
        assert_eq!(metrics.fwci, None);
        assert_eq!(metrics.citation_percentile, None);
    }
}
