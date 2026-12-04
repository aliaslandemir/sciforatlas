use super::{statistics::ranked, Article};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Term {
    pub term: String,
    pub frequency: usize,
    pub documents: usize,
    pub per_1000: f64,
    pub tf_idf: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Summary {
    pub id: String,
    pub source: String,
    pub title: Option<String>,
    pub doi: Option<String>,
    pub year: Option<u16>,
    pub words: usize,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Collection {
    #[serde(default)]
    pub warnings: Vec<String>,
    pub incomplete: bool,
    pub errors: Vec<String>,
    pub options: super::Options,
    pub articles: Vec<Summary>,
    pub word_count_box: Vec<f64>,
    pub duplicates: Vec<String>,
    pub years: BTreeMap<u16, usize>,
    pub terms: Vec<Term>,
    pub phrases: Vec<Term>,
    pub keywords: Vec<(String, usize)>,
    pub authors: Vec<(String, usize)>,
    pub cited_dois: Vec<(String, usize)>,
    pub methods: Vec<(String, usize)>,
    pub materials: Vec<(String, usize)>,
    pub cooccurrence_labels: Vec<String>,
    pub cooccurrence: Vec<Vec<usize>>,
    pub similarity_labels: Vec<String>,
    pub similarity: Vec<Vec<f64>>,
    pub overlap: Vec<Vec<f64>>,
}
fn terms(articles: &[Article], phrases: bool) -> Vec<Term> {
    let mut map: BTreeMap<String, (usize, usize, f64)> = BTreeMap::new();
    for a in articles {
        let maps = if phrases {
            vec![&a.statistics.bigrams, &a.statistics.trigrams]
        } else {
            vec![&a.statistics.terms]
        };
        for counts in maps {
            for (term, n) in counts {
                let entry = map.entry(term.clone()).or_default();
                entry.0 += n;
                entry.1 += 1;
                entry.2 += *n as f64 * 1000.0 / a.statistics.words.max(1) as f64;
            }
        }
    }
    let n = articles.len().max(1) as f64;
    let mut result: Vec<_> = map
        .into_iter()
        .map(|(term, (frequency, documents, normalized))| Term {
            term,
            frequency,
            documents,
            per_1000: normalized / n,
            tf_idf: normalized / n / 1000.0
                * ((1.0 + n) / (1.0 + documents as f64))
                    .ln()
                    .mul_add(1.0, 1.0),
        })
        .collect();
    result.sort_by(|a, b| b.per_1000.total_cmp(&a.per_1000).then(a.term.cmp(&b.term)));
    result
}
pub fn analyze(articles: &mut Vec<Article>) -> Collection {
    let mut result = Collection::default();
    let mut hashes = HashSet::new();
    let mut dois = HashSet::new();
    articles.retain(|a| {
        let duplicate =
            hashes.contains(&a.id) || a.doi.as_ref().is_some_and(|doi| dois.contains(doi));
        hashes.insert(a.id.clone());
        if let Some(doi) = &a.doi {
            dois.insert(doi.clone());
        }
        if duplicate {
            result.duplicates.push(a.source.clone());
        }
        !duplicate
    });
    let mut counts: Vec<usize> = articles.iter().map(|a| a.statistics.words).collect();
    counts.sort_unstable();
    if !counts.is_empty() {
        result.word_count_box = [0.0, 0.25, 0.5, 0.75, 1.0]
            .iter()
            .map(|q| {
                let index = q * (counts.len() - 1) as f64;
                let lo = index.floor() as usize;
                let hi = index.ceil() as usize;
                counts[lo] as f64 + (counts[hi] - counts[lo]) as f64 * (index - lo as f64)
            })
            .collect();
    }
    result.warnings = articles
        .iter()
        .flat_map(|a| a.warnings.iter().map(move |w| format!("{}: {w}", a.source)))
        .collect();
    let all_terms = terms(articles, false);
    let idf: BTreeMap<_, _> = all_terms
        .iter()
        .map(|t| {
            (
                t.term.as_str(),
                ((1.0 + articles.len() as f64) / (1.0 + t.documents as f64)).ln() + 1.0,
            )
        })
        .collect();
    let mut keyword_df = BTreeMap::new();
    let mut authors = BTreeMap::new();
    let mut cited = BTreeMap::new();
    let mut methods = BTreeMap::new();
    let mut materials = BTreeMap::new();
    for a in articles.iter_mut() {
        a.candidate_keywords = a
            .statistics
            .terms
            .iter()
            .map(|(t, n)| {
                (
                    t.clone(),
                    *n as f64 / a.statistics.words.max(1) as f64 * idf[t.as_str()],
                )
            })
            .collect();
        a.candidate_keywords
            .sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        a.candidate_keywords.truncate(30);
        for term in a
            .author_keywords
            .iter()
            .map(|s| s.to_lowercase())
            .chain(a.candidate_keywords.iter().map(|(s, _)| s.clone()))
            .collect::<HashSet<_>>()
        {
            *keyword_df.entry(term).or_default() += 1;
        }
        for author in a.authors.iter().collect::<HashSet<_>>() {
            *authors.entry(author.clone()).or_default() += 1;
        }
        for doi in &a.cited_dois {
            *cited.entry(doi.clone()).or_default() += 1;
        }
        for (field, map) in [("methods", &mut methods), ("materials", &mut materials)] {
            // Report literal phrases from identifiable sections, not inferred technique labels.
            let mut phrases = BTreeMap::new();
            let names: HashSet<_> = a.fields[field].iter().map(|p| &p.section).collect();
            for name in names {
                if let Some(stats) = a.section_statistics.get(name) {
                    for (term, count) in &stats.bigrams {
                        *phrases.entry(term.clone()).or_default() += count;
                    }
                }
            }
            for (phrase, _) in ranked(&phrases, 20) {
                *map.entry(phrase).or_default() += 1;
            }
        }
        if let Some(year) = a.year {
            *result.years.entry(year).or_default() += 1;
        }
        result.articles.push(Summary {
            id: a.id.clone(),
            source: a.source.clone(),
            title: a.title.clone(),
            doi: a.doi.clone(),
            year: a.year,
            words: a.statistics.words,
        });
    }
    result.keywords = ranked(&keyword_df, 1000);
    result.authors = ranked(&authors, 1000);
    result.cited_dois = ranked(&cited, 1000);
    result.methods = ranked(&methods, 100);
    result.materials = ranked(&materials, 100);
    result.cooccurrence_labels = result
        .keywords
        .iter()
        .take(30)
        .map(|(s, _)| s.clone())
        .collect();
    let sets: Vec<HashSet<String>> = articles
        .iter()
        .map(|a| {
            a.author_keywords
                .iter()
                .map(|s| s.to_lowercase())
                .chain(a.candidate_keywords.iter().map(|(s, _)| s.clone()))
                .collect()
        })
        .collect();
    result.cooccurrence = result
        .cooccurrence_labels
        .iter()
        .map(|a| {
            result
                .cooccurrence_labels
                .iter()
                .map(|b| {
                    sets.iter()
                        .filter(|set| set.contains(a) && set.contains(b))
                        .count()
                })
                .collect()
        })
        .collect();
    // Matrices are explicitly limited to the first 100 unique articles to bound quadratic work/IPC.
    let vectors: Vec<BTreeMap<&str, f64>> = articles
        .iter()
        .take(100)
        .map(|a| {
            a.statistics
                .terms
                .iter()
                .map(|(t, n)| (t.as_str(), *n as f64 * idf[t.as_str()]))
                .collect()
        })
        .collect();
    let norms: Vec<f64> = vectors
        .iter()
        .map(|v| v.values().map(|x| x * x).sum::<f64>().sqrt())
        .collect();
    result.similarity_labels = articles
        .iter()
        .take(100)
        .map(|a| a.title.clone().unwrap_or_else(|| a.source.clone()))
        .collect();
    for (i, a) in vectors.iter().enumerate() {
        let mut cosine = Vec::new();
        let mut overlap = Vec::new();
        for (j, b) in vectors.iter().enumerate() {
            let dot: f64 = a.iter().map(|(k, v)| v * b.get(k).unwrap_or(&0.0)).sum();
            cosine.push(if norms[i] * norms[j] > 0.0 {
                (dot / (norms[i] * norms[j])).clamp(0.0, 1.0)
            } else {
                0.0
            });
            let intersection = a.keys().filter(|k| b.contains_key(*k)).count();
            let union = a.len() + b.len() - intersection;
            overlap.push(if union > 0 {
                intersection as f64 / union as f64
            } else {
                0.0
            });
        }
        result.similarity.push(cosine);
        result.overlap.push(overlap);
    }
    result.terms = all_terms.into_iter().take(1000).collect();
    result.phrases = terms(articles, true).into_iter().take(1000).collect();
    result
}
