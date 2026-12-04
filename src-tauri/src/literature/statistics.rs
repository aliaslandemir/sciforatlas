use super::{Options, Passage, Statistics};
use pulldown_cmark::{Event, Parser, TagEnd};
use std::collections::{BTreeMap, HashSet};
use unicode_segmentation::UnicodeSegmentation;

pub fn plain(markdown: &str) -> String {
    let mut text = String::new();
    for event in Parser::new(markdown) {
        match event {
            Event::Text(s) | Event::Code(s) => {
                text.push_str(&s);
            }
            Event::SoftBreak => text.push(' '),
            Event::HardBreak
            | Event::End(
                TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::Item | TagEnd::CodeBlock,
            ) => text.push('\n'),
            _ => {}
        }
    }
    text
}
pub fn reference_section(name: &str) -> bool {
    matches!(
        name.split(" / ")
            .next()
            .unwrap_or(name)
            .trim()
            .to_lowercase()
            .as_str(),
        "references" | "bibliography" | "literature cited" | "works cited" | "references and notes"
    )
}
pub fn compute<'a>(
    passages: impl IntoIterator<Item = &'a Passage>,
    options: &Options,
) -> Statistics {
    let mut stops: HashSet<String> = "a an the and or but of to in on at by for from with as is are was were be been being this that these those it its we our they their not no can could may might will would should has have had do does did than then also such into between through using used use study results et al figure table https doi org www com"
        .split_whitespace().map(str::to_owned).collect();
    stops.extend(options.stopwords.iter().map(|s| s.to_lowercase()));
    let mut result = Statistics::default();
    let mut unique = HashSet::new();
    for p in passages {
        if (!options.include_references && reference_section(&p.section))
            || (!options.sections.is_empty()
                && !options.sections.iter().any(|s| {
                    s.eq_ignore_ascii_case(&p.section)
                        || s.eq_ignore_ascii_case(
                            p.section.split(" / ").next().unwrap_or(&p.section),
                        )
                }))
        {
            continue;
        }
        let text = plain(&p.text).to_lowercase();
        for sentence in text.split(['.', '!', '?', '\n', ';']) {
            let words: Vec<_> = sentence
                .unicode_words()
                .filter(|w| w.chars().any(char::is_alphabetic))
                .collect();
            result.words += words.len();
            unique.extend(words.iter().map(|s| (*s).to_owned()));
            for word in &words {
                if word.chars().count() > 1 && !stops.contains(*word) {
                    *result.terms.entry((*word).into()).or_default() += 1;
                }
            }
            for n in [2, 3] {
                for phrase in words.windows(n) {
                    if phrase.iter().all(|w| w.len() > 1 && !stops.contains(*w)) {
                        let target = if n == 2 {
                            &mut result.bigrams
                        } else {
                            &mut result.trigrams
                        };
                        *target.entry(phrase.join(" ")).or_default() += 1;
                    }
                }
            }
        }
    }
    result.unique_words = unique.len();
    result
}
pub fn ranked(map: &BTreeMap<String, usize>, limit: usize) -> Vec<(String, usize)> {
    let mut rows: Vec<_> = map.iter().map(|(k, v)| (k.clone(), *v)).collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    rows.truncate(limit);
    rows
}
