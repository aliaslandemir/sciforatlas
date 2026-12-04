pub mod article;
pub mod collection;
#[cfg(feature = "desktop")]
pub mod commands;
pub mod documents;
mod markdown;
mod metadata;
pub mod pdf;
pub mod statistics;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub recursive: bool,
    pub convert: bool,
    pub include_references: bool,
    pub stopwords: Vec<String>,
    pub sections: Vec<String>,
}
impl Options {
    pub fn validate(&self) -> Result<(), String> {
        if self.stopwords.len() > 1000
            || self.sections.len() > 100
            || self
                .stopwords
                .iter()
                .chain(&self.sections)
                .any(|s| s.len() > 100)
        {
            return Err("Too many or oversized stopwords/sections.".into());
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Passage {
    pub section: String,
    pub line: usize,
    pub text: String,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Statistics {
    pub words: usize,
    pub unique_words: usize,
    pub terms: BTreeMap<String, usize>,
    pub bigrams: BTreeMap<String, usize>,
    pub trigrams: BTreeMap<String, usize>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Article {
    #[serde(default)]
    pub warnings: Vec<String>,
    pub id: String,
    pub source: String,
    pub analyzed_at: String,
    pub title: Option<String>,
    pub doi: Option<String>,
    pub authors: Vec<String>,
    pub year: Option<u16>,
    pub author_keywords: Vec<String>,
    pub candidate_keywords: Vec<(String, f64)>,
    pub fields: BTreeMap<String, Vec<Passage>>,
    pub cited_dois: Vec<String>,
    pub sections: Vec<Passage>,
    pub statistics: Statistics,
    pub section_statistics: BTreeMap<String, Statistics>,
}

#[cfg(test)]
mod tests;
