use super::{statistics, Article, Options, Passage};
use regex::Regex;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::LazyLock,
};
static URL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"https?://[^\s<>\"\[\]]+"#).unwrap());
static EQUATION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)\$\$.*?\$\$|\\\[.*?\\\]|\\\(.*?\\\)|\$[^$\n]+\$").unwrap());
static YEAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(18|19|20)\d{2}\b").unwrap());
pub fn analyze(source: &str, markdown: &str, options: &Options) -> Article {
    let sections = super::markdown::sections(markdown);
    let metadata = super::metadata::Metadata::extract(markdown);
    let mut title = metadata.title;
    let mut fields: BTreeMap<String, Vec<Passage>> = [
        "methods",
        "materials",
        "findings",
        "figures",
        "tables",
        "equations",
        "datasets",
        "code",
        "supplements",
        "references",
        "metadata",
    ]
    .into_iter()
    .map(|s| (s.into(), vec![]))
    .collect();
    fields
        .get_mut("metadata")
        .unwrap()
        .extend(metadata.evidence);
    let mut authors = metadata.authors;
    let mut year = metadata.year;
    let mut author_keywords = metadata.keywords;
    let mut own_dois = metadata.doi.into_iter().collect::<BTreeSet<_>>();
    let mut cited = BTreeSet::new();
    for p in &sections {
        let lower = p.section.to_lowercase();
        let references = statistics::reference_section(&p.section);
        if references {
            fields.get_mut("references").unwrap().push(p.clone());
            cited.extend(super::metadata::dois(&p.text));
            continue;
        }
        if matches!(lower.as_str(), "keywords" | "key words") {
            author_keywords.extend(
                p.text
                    .split([';', ',', '\n'])
                    .map(|s| s.trim().to_owned())
                    .filter(|s| !s.is_empty()),
            );
            fields.get_mut("metadata").unwrap().push(p.clone());
        }
        if lower.contains("supplement") || lower.contains("supporting information") {
            fields.get_mut("supplements").unwrap().push(p.clone());
        }
        for (field, matches) in [
            (
                "methods",
                lower.contains("method") || lower.contains("experimental"),
            ),
            ("materials", lower.contains("material")),
            (
                "findings",
                lower.contains("result")
                    || lower.contains("conclusion")
                    || lower.contains("finding"),
            ),
        ] {
            if matches {
                fields.get_mut(field).unwrap().push(p.clone());
            }
        }
        for found in EQUATION.find_iter(&p.text) {
            fields.get_mut("equations").unwrap().push(Passage {
                section: p.section.clone(),
                line: p.line
                    + p.text[..found.start()]
                        .bytes()
                        .filter(|b| *b == b'\n')
                        .count(),
                text: found.as_str().to_owned(),
            });
        }
        for (offset, line) in p.text.lines().enumerate() {
            let trimmed = line.trim().trim_matches('*');
            let low = super::metadata::clean(trimmed).to_lowercase();
            if trimmed.starts_with('#') && trimmed.contains(['=', '¼']) && !trimmed.contains('$') {
                fields.get_mut("equations").unwrap().push(Passage {
                    section: p.section.clone(),
                    line: p.line + offset,
                    text: line.into(),
                });
            }
            let passage = Passage {
                section: p.section.clone(),
                line: p.line + offset,
                text: line.into(),
            };
            let front = p.line + offset <= 40
                && (p.section == "Preamble" || title.as_ref() == Some(&p.section));
            if front && low.starts_with("title:") && title.is_none() {
                title = Some(trimmed.split_once(':').unwrap().1.trim().to_string());
            }
            if front && (low.starts_with("doi:") || low.starts_with("https://doi.org/")) {
                own_dois.extend(super::metadata::dois(trimmed));
                fields.get_mut("metadata").unwrap().push(passage.clone());
            }
            if front && (low.starts_with("authors:") || low.starts_with("author:")) {
                authors = trimmed
                    .split_once(':')
                    .unwrap()
                    .1
                    .split(';')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                fields.get_mut("metadata").unwrap().push(passage.clone());
            }
            if front
                && (low.starts_with("year:")
                    || low.starts_with("published:")
                    || low.starts_with("publication year:"))
            {
                year = YEAR.find(trimmed).and_then(|m| m.as_str().parse().ok());
                fields.get_mut("metadata").unwrap().push(passage.clone());
            }
            if low.starts_with("keywords:") || low.starts_with("key words:") {
                author_keywords.extend(
                    trimmed
                        .split_once(':')
                        .unwrap()
                        .1
                        .split([';', ',', '—'])
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty()),
                );
                fields.get_mut("metadata").unwrap().push(passage.clone());
            }
            for (field, matches) in [
                (
                    "figures",
                    low.starts_with("figure ")
                        || low.starts_with("fig. ")
                        || low.starts_with("fig "),
                ),
                (
                    "tables",
                    low.trim_start_matches(['|', ' ']).starts_with("table "),
                ),
            ] {
                if matches {
                    fields.get_mut(field).unwrap().push(passage.clone());
                }
            }
            for url in URL.find_iter(line) {
                let link = url.as_str().trim_end_matches([')', '.', ',', ';']);
                let lower_url = link.to_lowercase();
                let field = if [
                    "zenodo.org/",
                    "figshare.com/",
                    "datadryad.org/",
                    "dataverse.",
                    "ncbi.nlm.nih.gov/geo",
                    "osf.io/",
                ]
                .iter()
                .any(|s| lower_url.contains(s))
                    || low.contains("dataset")
                    || low.contains("data availability")
                {
                    Some("datasets")
                } else if ["github.com/", "gitlab.com/", "bitbucket.org/"]
                    .iter()
                    .any(|s| lower_url.contains(s))
                {
                    Some("code")
                } else if low.contains("supplement") {
                    Some("supplements")
                } else {
                    None
                };
                if let Some(field) = field {
                    fields.get_mut(field).unwrap().push(passage.clone());
                }
            }
        }
    }
    let doi = if own_dois.len() == 1 {
        own_dois.into_iter().next()
    } else {
        None
    };
    if let Some(doi) = &doi {
        cited.remove(doi);
    }
    let mut seen_keywords = std::collections::HashSet::new();
    author_keywords.retain(|s| seen_keywords.insert(s.to_lowercase()));
    let statistics = statistics::compute(&sections, options);
    let mut grouped: BTreeMap<String, Vec<&Passage>> = BTreeMap::new();
    for p in &sections {
        grouped.entry(p.section.clone()).or_default().push(p);
    }
    let section_statistics = grouped
        .into_iter()
        .map(|(k, v)| (k, statistics::compute(v, options)))
        .collect();
    Article {
        warnings: super::pdf::embedded(markdown)
            .map(|p| p.warnings)
            .unwrap_or_default(),
        id: blake3::hash(markdown.as_bytes()).to_hex().to_string(),
        source: source.into(),
        analyzed_at: chrono::Utc::now().to_rfc3339(),
        title,
        doi,
        authors,
        year,
        author_keywords,
        candidate_keywords: vec![],
        fields,
        cited_dois: cited.into_iter().collect(),
        sections,
        statistics,
        section_statistics,
    }
}
