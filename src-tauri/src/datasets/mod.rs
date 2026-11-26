use crate::providers::http::{array, string, Http};
use serde::{Deserialize, Serialize};
use serde_json::Value;
#[derive(Debug, Serialize, Deserialize)]
pub struct Dataset {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub authors: Vec<String>,
    pub year: Option<u16>,
    pub repository: Option<String>,
    pub doi: Option<String>,
    pub url: Option<String>,
    pub license: Option<String>,
    pub formats: Vec<String>,
    pub sizes: Vec<String>,
    pub related_identifiers: Vec<String>,
    pub source: String,
    pub retrieved_at: String,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct DatasetResult {
    pub datasets: Vec<Dataset>,
    pub total: u64,
    pub page: u32,
}
pub fn normalize(v: &Value, zenodo: bool, at: &str) -> Result<Dataset, String> {
    let a = if zenodo {
        &v["metadata"]
    } else {
        &v["attributes"]
    };
    let id = if zenodo {
        v["id"].as_u64().map(|n| n.to_string())
    } else {
        string(&v["id"])
    }
    .ok_or("Dataset missing ID")?;
    let authors = array(&a["creators"])
        .iter()
        .filter_map(|c| string(&c["name"]))
        .collect();
    Ok(Dataset {
        id,
        title: string(if zenodo {
            &a["title"]
        } else {
            &a["titles"][0]["title"]
        })
        .unwrap_or_else(|| "Untitled dataset".into()),
        description: string(if zenodo {
            &a["description"]
        } else {
            &a["descriptions"][0]["description"]
        }),
        authors,
        year: if zenodo {
            a["publication_date"]
                .as_str()
                .and_then(|s| s.get(..4))
                .and_then(|s| s.parse().ok())
        } else {
            a["publicationYear"]
                .as_u64()
                .and_then(|n| u16::try_from(n).ok())
        },
        repository: if zenodo {
            Some("Zenodo".into())
        } else {
            string(&a["publisher"]).or_else(|| string(&a["publisher"]["name"]))
        },
        doi: string(&a["doi"]),
        url: string(if zenodo {
            &v["links"]["html"]
        } else {
            &a["url"]
        }),
        license: string(if zenodo {
            &a["license"]["id"]
        } else {
            &a["rightsList"][0]["rights"]
        })
        .or_else(|| string(&a["rightsList"][0]["rightsUri"])),
        formats: if zenodo {
            array(&v["files"])
                .iter()
                .filter_map(|f| string(&f["type"]))
                .collect()
        } else {
            array(&a["formats"]).iter().filter_map(string).collect()
        },
        sizes: if zenodo {
            array(&v["files"])
                .iter()
                .filter_map(|f| f["size"].as_u64().map(|n| format!("{n} bytes")))
                .collect()
        } else {
            array(&a["sizes"]).iter().filter_map(string).collect()
        },
        related_identifiers: array(if zenodo {
            &a["related_identifiers"]
        } else {
            &a["relatedIdentifiers"]
        })
        .iter()
        .filter_map(|r| {
            let id = string(if zenodo {
                &r["identifier"]
            } else {
                &r["relatedIdentifier"]
            })?;
            let relation = string(if zenodo {
                &r["relation"]
            } else {
                &r["relationType"]
            })
            .unwrap_or_else(|| "Related".into());
            Some(format!("{relation}: {id}"))
        })
        .collect(),
        source: if zenodo { "Zenodo" } else { "DataCite" }.into(),
        retrieved_at: at.into(),
    })
}
pub async fn search(
    http: &Http,
    text: &str,
    provider: &str,
    page: u32,
) -> Result<DatasetResult, String> {
    if text.trim().is_empty() || text.len() > 1000 || !(1..=100).contains(&page) {
        return Err("Enter 1–1,000 bytes and a page between 1 and 100.".into());
    }
    if !["DataCite", "Zenodo"].contains(&provider) {
        return Err("Unsupported dataset provider".into());
    }
    let zenodo = provider == "Zenodo";
    let mut url = reqwest::Url::parse(if zenodo {
        "https://zenodo.org/api/records"
    } else {
        "https://api.datacite.org/dois"
    })
    .map_err(|e| e.to_string())?;
    if zenodo {
        url.query_pairs_mut()
            .append_pair("q", &format!("({text}) AND resource_type.type:dataset"))
            .append_pair("size", "25")
            .append_pair("page", &page.to_string());
    } else {
        url.query_pairs_mut()
            .append_pair("query", text)
            .append_pair("resource-type-id", "dataset")
            .append_pair("page[size]", "25")
            .append_pair("page[number]", &page.to_string());
    }
    let data = http.get(url).await?;
    let rows = (if zenodo {
        &data["hits"]["hits"]
    } else {
        &data["data"]
    })
    .as_array()
    .ok_or("Provider response missing datasets")?;
    let total = (if zenodo {
        data["hits"]["total"]
            .as_u64()
            .or_else(|| data["hits"]["total"]["value"].as_u64())
    } else {
        data["meta"]["total"].as_u64()
    })
    .ok_or("Provider response missing dataset count")?;
    let at = chrono::Utc::now().to_rfc3339();
    Ok(DatasetResult {
        datasets: rows
            .iter()
            .map(|v| normalize(v, zenodo, &at))
            .collect::<Result<_, _>>()?,
        total,
        page,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dataset_contracts_keep_license_unknown_and_relations_explicit() {
        let data = serde_json::json!({"id":"10.1234/test","attributes":{"titles":[{"title":"Dataset"}],"publicationYear":2020,"relatedIdentifiers":[{"relatedIdentifier":"10.1234/paper","relationType":"IsSupplementTo"}]}});
        let d = normalize(&data, false, "now").unwrap();
        assert_eq!(d.title, "Dataset");
        assert_eq!(d.license, None);
        assert!(d.sizes.is_empty());
        assert_eq!(d.related_identifiers, vec!["IsSupplementTo: 10.1234/paper"]);
        let zenodo = serde_json::json!({"id":12,"metadata":{"title":"Test","publication_date":"2022-01-01","license":{"id":"cc-by-4.0"}},"files":[{"size":100,"type":"csv"}]});
        let d = normalize(&zenodo, true, "now").unwrap();
        assert_eq!(d.year, Some(2022));
        assert_eq!(d.license.as_deref(), Some("cc-by-4.0"));
        assert_eq!(d.sizes, vec!["100 bytes"]);
    }
}
