//! Conservative front-matter extraction; dates of receipt and PDF creation are not publication years.
use super::Passage;
use regex::Regex;
use std::{collections::BTreeSet, sync::LazyLock};
static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>").unwrap());
static SUP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<sup>.*?</sup>|[⁰¹²³⁴⁵⁶⁷⁸⁹*†‡]").unwrap());
static DOI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b10\.\d{4,9}/[a-z0-9][a-z0-9._;()/:\-]*(?:[ \t]+[a-z0-9]+\.[a-z0-9._;()/:\-]+)?",
    )
    .unwrap()
});
static YEAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(?:18|19|20)\d{2}\b").unwrap());
static YEAR_LABEL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:publication year\s*:|year\s*:|published\s*:?|online publication\s*:)([^\n;]{0,55})").unwrap()
});
static JOURNAL_YEAR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\((18\d{2}|19\d{2}|20\d{2})\)\s*\d+\s*[:(–-]").unwrap());
static AFFILIATION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:department|institute|university|school|faculty|correspondence|received|abstract|copyright|laboratory|division)\b").unwrap()
});
static AFFILIATION_NUMBER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s\d+\s+[A-Z]").unwrap());
static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d+").unwrap());
static CAMEL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([a-z])([A-Z])").unwrap());
pub fn clean(s: &str) -> String {
    TAG.replace_all(s, "")
        .replace(['#', '*'], "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
pub fn dois(text: &str) -> BTreeSet<String> {
    DOI.find_iter(text)
        .map(|m| {
            let mut s = m
                .as_str()
                .split_whitespace()
                .collect::<String>()
                .trim_end_matches(['.', ',', ';', ':'])
                .to_lowercase();
            while s.ends_with(')') && s.matches(')').count() > s.matches('(').count() {
                s.pop();
            }
            s
        })
        .collect()
}
pub fn section(s: &str) -> Option<&'static str> {
    let text = clean(s);
    let lower = text
        .trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ' ')
        .to_lowercase();
    for (label, canonical) in [
        ("materials and methods", "Materials and Methods"),
        ("materials & methods", "Materials and Methods"),
        ("methodology", "Methods"),
        ("experimental methods", "Methods"),
        ("key findings", "Findings"),
        ("findings", "Findings"),
        (
            "experimental procedures and results",
            "Experimental Procedures and Results",
        ),
        ("experimental procedures", "Methods"),
        ("model development", "Methods"),
        ("analytical model", "Methods"),
        ("model simulation and analysis", "Methods"),
        ("results and discussion", "Results and Discussion"),
        ("concluding remarks", "Conclusions"),
        ("supporting information", "Supporting Information"),
        ("supplementary information", "Supporting Information"),
        ("data availability", "Data availability"),
        ("author contributions", "Author contributions"),
        ("competing interests", "Competing interests"),
        ("additional information", "Additional information"),
        ("acknowledgments", "Acknowledgments"),
        ("acknowledgements", "Acknowledgments"),
        ("references and notes", "References"),
        ("literature cited", "References"),
        ("works cited", "References"),
        ("bibliography", "References"),
        ("references", "References"),
        ("introduction", "Introduction"),
        ("abstract", "Abstract"),
        ("materials", "Materials"),
        ("methods", "Methods"),
        ("results", "Results"),
        ("discussion", "Discussion"),
        ("conclusions", "Conclusions"),
        ("conclusion", "Conclusions"),
        ("keywords", "Keywords"),
        ("key words", "Keywords"),
    ] {
        if lower == label {
            return Some(canonical);
        }
    }
    None
}
#[derive(Default)]
pub struct Metadata {
    pub title: Option<String>,
    pub authors: Vec<String>,
    pub doi: Option<String>,
    pub year: Option<u16>,
    pub keywords: Vec<String>,
    pub evidence: Vec<Passage>,
}
fn author_names(s: &str) -> Vec<String> {
    let s = SUP.replace_all(s, "");
    let s = clean(&s);
    let end = AFFILIATION
        .find(&s)
        .map_or(s.len(), |m| m.start())
        .min(AFFILIATION_NUMBER.find(&s).map_or(s.len(), |m| m.start()));
    let s = &s[..end];
    let s = NUMBER.replace_all(s, "");
    let s = s.replace(" & ", ",").replace(" and ", ",");
    let names: Vec<_> = s
        .split([',', ';'])
        .map(|s| s.trim_matches([' ', '.']))
        .filter(|s| !s.is_empty())
        .collect();
    if names.is_empty() || names.len() > 100 {
        return vec![];
    }
    if names.iter().any(|name| {
        let words: Vec<_> = name.split_whitespace().collect();
        !(2..=7).contains(&words.len())
            || words.iter().any(|w| {
                !w.chars().next().is_some_and(|c| c.is_uppercase())
                    && !["de", "van", "von", "der", "da"].contains(w)
            })
    }) {
        return vec![];
    }
    names.into_iter().map(str::to_owned).collect()
}
impl Metadata {
    pub fn extract(markdown: &str) -> Self {
        let mut result = Self::default();
        let lines: Vec<_> = markdown.lines().take(100).collect();
        let evidence = |i: usize| Passage {
            section: "Front matter".into(),
            line: i + 1,
            text: lines[i].into(),
        };
        let mut title_end = 0;
        let candidates: Vec<_> = lines
            .iter()
            .enumerate()
            .take(26)
            .take_while(|(_, line)| {
                !matches!(
                    section(line),
                    Some("Abstract" | "Introduction" | "Materials and Methods" | "Methods")
                )
            })
            .filter_map(|(i, line)| {
                let depth = line.chars().take_while(|c| *c == '#').count();
                let value = clean(line);
                (depth > 0
                    && depth <= 2
                    && section(&value).is_none()
                    && !matches!(
                        value.to_lowercase().as_str(),
                        "open" | "article" | "article in press" | "research article"
                    )
                    && !value.contains("doi:"))
                .then_some((i, value))
            })
            .collect();
        if let Some((i, value)) = candidates
            .iter()
            .find(|(_, s)| s.split_whitespace().count() >= 5)
            .or_else(|| candidates.first())
        {
            let mut title = value.clone();
            title_end = *i;
            result.evidence.push(evidence(*i));
            for (j, line) in lines.iter().enumerate().skip(i + 1).take(5) {
                if line.trim().is_empty() {
                    continue;
                }
                let text = clean(line);
                let continuation = (line.starts_with("# ") || line.starts_with("## "))
                    && section(&text).is_none()
                    || (!line.starts_with('#')
                        && text.chars().next().is_some_and(char::is_lowercase)
                        && text.split_whitespace().count() <= 8
                        && !text.contains(['.', ':', ',']));
                if continuation {
                    title.push(' ');
                    title.push_str(&text);
                    title_end = j;
                    result.evidence.push(evidence(j));
                } else {
                    break;
                }
            }
            result.title = Some(CAMEL.replace_all(&title, "$1 $2").into_owned());
        }
        // Author blocks sit between the title and the abstract/affiliations; combine wrapped blocks.
        if result.title.is_some() {
            let mut block = String::new();
            let mut indices = Vec::new();
            for (i, line) in lines.iter().enumerate().skip(title_end + 1).take(24) {
                let text = clean(line);
                if text.is_empty() {
                    continue;
                }
                if section(&text).is_some()
                    || text.starts_with("Authors:")
                    || text.starts_with("Year:")
                    || text.starts_with("DOI:")
                {
                    break;
                }
                block.push(' ');
                block.push_str(line);
                indices.push(i);
                let names = author_names(&block);
                if !names.is_empty() {
                    result.authors = names;
                }
                if AFFILIATION.is_match(&text) || block.len() > 2000 {
                    break;
                }
                if !line.starts_with('#')
                    && !text.ends_with(',')
                    && !lines.get(i + 2).is_some_and(|s| {
                        clean(s).starts_with('&')
                            || s.trim_start()
                                .starts_with(|c: char| c.is_ascii_digit() || c == ',' || c == '&')
                    })
                {
                    break;
                }
            }
            if !result.authors.is_empty() {
                result.evidence.extend(indices.into_iter().map(evidence));
            }
        }
        let mut own = BTreeSet::new();
        for (i, line) in lines.iter().enumerate() {
            let text = clean(line);
            let lower = text.to_lowercase();
            if section(&text) == Some("References") {
                break;
            }
            // Front-page DOI labels and citation/footer records may follow an abstract.
            if i < 65 && (lower.contains("doi:") || lower.contains("doi.org/")) {
                let found = dois(line);
                if !found.is_empty() {
                    own.extend(found);
                    result.evidence.push(evidence(i));
                }
            }
            let publication_label = lower.starts_with("year:")
                || lower.starts_with("publication year:")
                || lower.starts_with("published")
                || lower.starts_with("online publication")
                || lower.starts_with("citation:")
                || lower.starts_with("open access citation:")
                || (lower.contains("received") && lower.contains("accepted"));
            if let Some(c) = publication_label
                .then(|| YEAR_LABEL.captures(&text))
                .flatten()
            {
                if let Some(year) = YEAR.find(&c[1]) {
                    result.year = year.as_str().parse().ok();
                    result.evidence.push(evidence(i));
                }
            }
            if result.year.is_none() {
                if let Some(c) = JOURNAL_YEAR.captures(&text) {
                    result.year = c[1].parse().ok();
                    result.evidence.push(evidence(i));
                } else if lower.starts_with("citation:")
                    || lower.starts_with("open access citation:")
                {
                    if let Some(year) = YEAR.find(&text) {
                        result.year = year.as_str().parse().ok();
                        result.evidence.push(evidence(i));
                    }
                }
            }
            if lower.starts_with("keywords") || lower.starts_with("key words") {
                let prefix = if lower.starts_with("keywords") { 8 } else { 9 };
                result.keywords.extend(
                    text[prefix..]
                        .trim_start_matches([' ', ':'])
                        .split([';', ',', '—'])
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned),
                );
                result.evidence.push(evidence(i));
                if text.ends_with(',') {
                    if let Some((j, next)) = lines
                        .iter()
                        .enumerate()
                        .skip(i + 1)
                        .find(|(_, s)| !s.trim().is_empty())
                    {
                        let next = clean(next);
                        if next.split_whitespace().count() < 15 {
                            result.keywords.extend(
                                next.split([',', ';'])
                                    .map(str::trim)
                                    .filter(|s| !s.is_empty())
                                    .map(str::to_owned),
                            );
                            result.evidence.push(evidence(j));
                        }
                    }
                }
            }
        }
        if own.len() == 1 {
            result.doi = own.into_iter().next();
        }
        if let Some(pdf) = super::pdf::embedded(markdown) {
            if let Some(title) = pdf.title.filter(|s| {
                s.split_whitespace().count() >= 5 && !s.to_lowercase().starts_with("doi:")
            }) {
                result.title = Some(title);
            }
            if result.authors.is_empty() {
                if let Some(author) = pdf.author {
                    result.authors = author_names(&author);
                }
            }
            if result.doi.is_none() {
                let source = pdf.subject.as_deref().unwrap_or("");
                let candidates = dois(source);
                if candidates.len() == 1 {
                    result.doi = candidates.into_iter().next();
                }
            }
            if result.year.is_none() {
                if let Some(c) = pdf
                    .subject
                    .as_deref()
                    .and_then(|s| JOURNAL_YEAR.captures(s))
                {
                    result.year = c[1].parse().ok();
                }
            }
            result.evidence.push(evidence(0));
        }
        result
    }
}
