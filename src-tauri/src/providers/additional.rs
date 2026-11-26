use super::{
    http::{array, string, Http},
    PublicationProvider,
};
use crate::domain::{normalize_doi, Publication, SearchQuery, SearchResult, Sort};
use serde_json::Value;

pub struct Additional {
    pub name: &'static str,
    http: Http,
}
impl Additional {
    pub fn new(name: &'static str) -> Result<Self, String> {
        Ok(Self {
            name,
            http: Http::new()?,
        })
    }
}
pub fn normalize(v: &Value, crossref: bool, retrieved_at: &str) -> Result<Publication, String> {
    let doi = string(if crossref { &v["DOI"] } else { &v["doi"] })
        .as_deref()
        .and_then(normalize_doi);
    let provider_id = if crossref {
        format!(
            "https://doi.org/{}",
            doi.as_deref().ok_or("Crossref record missing DOI")?
        )
    } else {
        let source = string(&v["source"]).ok_or("Europe PMC record missing source")?;
        let id = string(&v["id"]).ok_or("Europe PMC record missing ID")?;
        format!("https://europepmc.org/article/{source}/{id}")
    };
    let year = if crossref {
        v["published"]["date-parts"][0][0]
            .as_u64()
            .and_then(|n| u16::try_from(n).ok())
    } else {
        v["pubYear"].as_str().and_then(|s| s.parse().ok())
    };
    Ok(Publication {
        research_metrics: None,
        provenance: vec![],
        id: provider_id.clone(),
        provider_id: provider_id.clone(),
        doi,
        title: string(if crossref {
            &v["title"][0]
        } else {
            &v["title"]
        })
        .unwrap_or_else(|| "Untitled publication".into()),
        authors: if crossref {
            array(&v["author"])
                .iter()
                .map(|a| {
                    format!(
                        "{} {}",
                        a["given"].as_str().unwrap_or(""),
                        a["family"].as_str().unwrap_or("")
                    )
                    .trim()
                    .to_owned()
                })
                .filter(|s| !s.is_empty())
                .collect()
        } else {
            array(&v["authorList"]["author"])
                .iter()
                .filter_map(|a| string(&a["fullName"]))
                .collect()
        },
        year,
        publication_date: None,
        journal: string(if crossref {
            &v["container-title"][0]
        } else {
            &v["journalInfo"]["journal"]["title"]
        }),
        citations: if crossref {
            v["is-referenced-by-count"].as_u64()
        } else {
            v["citedByCount"].as_u64()
        },
        abstract_text: string(if crossref {
            &v["abstract"]
        } else {
            &v["abstractText"]
        }),
        is_oa: if crossref {
            None
        } else {
            v["isOpenAccess"].as_str().map(|s| s == "Y")
        },
        landing_url: Some(provider_id),
        pdf_url: None,
        publication_type: string(if crossref {
            &v["type"]
        } else {
            &v["pubTypeList"]["pubType"][0]
        }),
        metric_source: if crossref { "Crossref" } else { "Europe PMC" }.into(),
        retrieved_at: retrieved_at.into(),
    })
}
#[async_trait::async_trait]
impl PublicationProvider for Additional {
    async fn search(&self, q: &SearchQuery) -> Result<SearchResult, String> {
        q.validate()?;
        let crossref = self.name == "Crossref";
        let boolean = crate::domain::query::boolean_query(&q.text)?;
        if crossref && boolean.is_some() {
            return Err("Crossref cannot enforce Boolean or exact-phrase queries. Use OpenAlex/Europe PMC or plain bibliographic keywords.".into());
        }
        if crossref && (q.open_access || q.min_citations.is_some() || q.max_citations.is_some()) {
            return Err(
                "Crossref does not support these OA/citation filters; use OpenAlex or Europe PMC."
                    .into(),
            );
        }
        if !crossref && q.page > 1 && q.provider_cursor.is_none() {
            return Err("Europe PMC requires the previous page cursor.".into());
        }
        let mut url = reqwest::Url::parse(if crossref {
            "https://api.crossref.org/works"
        } else {
            "https://www.ebi.ac.uk/europepmc/webservices/rest/search"
        })
        .map_err(|e| e.to_string())?;
        if crossref {
            let mut filters = vec![];
            if let Some(doi) = normalize_doi(&q.text) {
                filters.push(format!("doi:{doi}"));
            }
            if let Some(y) = q.year_from {
                filters.push(format!("from-pub-date:{y}-01-01"));
            }
            if let Some(y) = q.year_to {
                filters.push(format!("until-pub-date:{y}-12-31"));
            }
            let mut pairs = url.query_pairs_mut();
            if normalize_doi(&q.text).is_none() {
                pairs.append_pair("query.bibliographic", &q.text);
            }
            pairs
                .append_pair("rows", &q.per_page.to_string())
                .append_pair("offset", &((q.page - 1) * q.per_page).to_string());
            if !filters.is_empty() {
                pairs.append_pair("filter", &filters.join(","));
            }
            match q.sort {
                Sort::Date => {
                    pairs
                        .append_pair("sort", "published")
                        .append_pair("order", "desc");
                }
                Sort::Citations => {
                    pairs
                        .append_pair("sort", "is-referenced-by-count")
                        .append_pair("order", "desc");
                }
                _ => {}
            }
        } else {
            let mut text = if let Some(doi) = normalize_doi(&q.text) {
                format!("DOI:\"{doi}\"")
            } else {
                format!("({})", boolean.as_deref().unwrap_or(&q.text))
            };
            if q.year_from.is_some() || q.year_to.is_some() {
                text += &format!(
                    " AND FIRST_PDATE:[{}-01-01 TO {}-12-31]",
                    q.year_from.unwrap_or(1000),
                    q.year_to.unwrap_or(3000)
                );
            }
            if q.min_citations.is_some() || q.max_citations.is_some() {
                text += &format!(
                    " AND CITED:[{} TO {}]",
                    q.min_citations.unwrap_or(0),
                    q.max_citations.unwrap_or(999999999)
                );
            }
            if q.open_access {
                text += " AND OPEN_ACCESS:Y";
            }
            match q.sort {
                Sort::Date => text += " sort_date:y",
                Sort::Citations => text += " sort_cited:y",
                _ => {}
            }
            url.query_pairs_mut()
                .append_pair("query", &text)
                .append_pair("format", "json")
                .append_pair("resultType", "core")
                .append_pair("pageSize", &q.per_page.to_string())
                .append_pair("cursorMark", q.provider_cursor.as_deref().unwrap_or("*"));
        }
        let data = self.http.get(url).await?;
        let items = if crossref {
            &data["message"]["items"]
        } else {
            &data["resultList"]["result"]
        };
        if !items.is_array() {
            return Err(format!(
                "{} returned an unexpected result format.",
                self.name
            ));
        }
        let retrieved = chrono::Utc::now().to_rfc3339();
        Ok(SearchResult {
            next_cursor: data["nextCursorMark"].as_str().map(str::to_owned),
            snapshot_id: None,
            count_kind: crate::domain::CountKind::Estimated,
            provider_total: None,
            publications: array(items)
                .iter()
                .map(|v| normalize(v, crossref, &retrieved))
                .collect::<Result<_, _>>()?,
            total: (if crossref {
                &data["message"]["total-results"]
            } else {
                &data["hitCount"]
            })
            .as_u64()
            .ok_or("Provider response missing total")?,
            page: q.page,
            per_page: q.per_page,
            cached: false,
            statuses: vec![],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn provider_contracts_preserve_missing_metrics() {
        let crossref = serde_json::json!({"DOI":"10.1234/ABC","title":["A title"],"author":[{"given":"Ada","family":"Lovelace"}],"published":{"date-parts":[[2020]]}});
        let p = normalize(&crossref, true, "now").unwrap();
        assert_eq!(p.doi.as_deref(), Some("10.1234/abc"));
        assert_eq!(p.authors, vec!["Ada Lovelace"]);
        assert_eq!(p.citations, None);
        assert_eq!(p.is_oa, None);
        assert_eq!(p.year, Some(2020));
        let europe = serde_json::json!({"id":"123","source":"MED","title":"Test","pubYear":"2021","isOpenAccess":"Y","citedByCount":0,"authorList":{"author":[{"fullName":"Test Author"}]}});
        let p = normalize(&europe, false, "now").unwrap();
        assert_eq!(p.citations, Some(0));
        assert_eq!(p.is_oa, Some(true));
        assert_eq!(p.year, Some(2021));
        assert_eq!(p.authors, vec!["Test Author"]);
        assert!(normalize(&serde_json::json!({}), false, "now").is_err());
    }
    #[tokio::test]
    async fn unsupported_crossref_queries_fail_before_network() {
        let provider = Additional::new("Crossref").unwrap();
        let q:SearchQuery=serde_json::from_str(r#"{"text":"forest AND water","page":1,"per_page":25,"year_from":null,"year_to":null,"min_citations":null,"max_citations":null,"open_access":false,"sort":"relevance"}"#).unwrap();
        assert!(provider
            .search(&q)
            .await
            .unwrap_err()
            .contains("cannot enforce Boolean"));
        let mut q = q;
        q.text = "forest".into();
        q.open_access = true;
        assert!(provider
            .search(&q)
            .await
            .unwrap_err()
            .contains("does not support"));
    }
}
