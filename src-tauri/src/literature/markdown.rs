use super::{metadata, Passage};
use pulldown_cmark::{Event, Parser, Tag, TagEnd};
/// Recognize semantic sections even when PDF conversion loses heading markup.
/// Subheadings inherit their scientific section so methods and references remain grouped.
pub fn sections(markdown: &str) -> Vec<Passage> {
    let mut boundaries = Vec::new();
    let mut heading = None;
    for (event, range) in Parser::new(markdown).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading { .. }) => {
                heading = Some((range.start, range.end, String::new()))
            }
            Event::Text(t) | Event::Code(t) => {
                if let Some((_, _, s)) = &mut heading {
                    s.push_str(&t);
                }
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some((start, end, s)) = heading.take() {
                    boundaries.push((start, end, metadata::clean(&s)));
                }
            }
            _ => {}
        }
    }
    let mut offset = 0;
    for line in markdown.split_inclusive('\n') {
        if !line.trim_start().starts_with('#') {
            let text = line.trim();
            let clean = metadata::clean(text);
            let bare =
                clean.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ' ');
            if let Some(name) = metadata::section(bare) {
                boundaries.push((offset, offset + line.len(), name.into()));
            } else {
                for name in [
                    "Materials and Methods",
                    "Results and discussion",
                    "Concluding remarks",
                    "Introduction",
                    "Methods",
                    "Results",
                    "Discussion",
                    "Conclusions",
                    "Abstract",
                ] {
                    if bare.starts_with(&format!("{name} "))
                        || bare.starts_with(&format!("{name}. "))
                    {
                        let next = bare[name.len()..]
                            .trim_start_matches([' ', '.'])
                            .chars()
                            .next();
                        if next.is_some_and(char::is_uppercase) {
                            boundaries.push((
                                offset,
                                offset,
                                metadata::section(name).unwrap_or(name).into(),
                            ));
                        }
                        break;
                    }
                }
            }
        }
        offset += line.len();
    }
    boundaries.sort_by_key(|b| b.0);
    boundaries.dedup_by_key(|b| b.0);
    let mut result = Vec::new();
    let mut start = 0;
    let mut root = String::new();
    let mut name = "Preamble".to_string();
    for (begin, end, text) in boundaries {
        if begin > start {
            push(&mut result, markdown, start, begin, &name);
        }
        if let Some(canonical) = metadata::section(&text) {
            root = canonical.into();
            name = root.clone();
        } else if root.is_empty() {
            name = text.clone();
        } else {
            name = format!("{root} / {text}");
        }
        let preserve = text.contains(['=', '¼'])
            || text.to_lowercase().starts_with("fig")
            || text.to_lowercase().starts_with("table ");
        start = if preserve { begin } else { end };
    }
    if start < markdown.len() {
        push(&mut result, markdown, start, markdown.len(), &name);
    }
    result
}
fn push(result: &mut Vec<Passage>, markdown: &str, start: usize, end: usize, name: &str) {
    let original = &markdown[start..end];
    let text = original.trim();
    if text.is_empty() {
        return;
    }
    let offset = start + original.len() - original.trim_start().len();
    result.push(Passage {
        section: name.into(),
        line: markdown[..offset].bytes().filter(|b| *b == b'\n').count() + 1,
        text: text.into(),
    });
}
