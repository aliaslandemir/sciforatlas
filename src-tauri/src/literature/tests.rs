use super::*;
use std::{
    fs,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};
const TEXT: &str = include_str!("../../tests/fixtures/article.md");
#[test]
fn extracts_only_supported_metadata_with_passages_and_excludes_references() {
    let a = article::analyze("article.md", TEXT, &Options::default());
    assert_eq!(
        a.title.as_deref(),
        Some("Soil carbon and forest ecosystems")
    );
    assert_eq!(a.doi.as_deref(), Some("10.1234/soil-study"));
    assert_eq!(a.year, Some(2023));
    assert_eq!(a.authors.len(), 2);
    assert_eq!(a.cited_dois, vec!["10.9999/cited"]);
    assert!(!a.statistics.terms.contains_key("bibliographyonly"));
    for field in [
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
    ] {
        assert!(!a.fields[field].is_empty(), "{field}");
        for p in &a.fields[field] {
            assert!(p.line > 0);
            assert!(TEXT.contains(&p.text));
        }
    }
    assert!(a.statistics.bigrams.contains_key("soil carbon"));
    let b = article::analyze(
        "broken.md",
        "# Incomplete\nNo identified metadata.\n## References\nDOI: 10.5555/cited",
        &Options::default(),
    );
    assert!(b.doi.is_none());
    assert!(b.year.is_none());
    assert!(b.authors.is_empty());
    assert!(b.fields["findings"].is_empty());
}
#[test]
fn options_and_phrase_boundaries_are_respected() {
    let a = article::analyze(
        "a",
        TEXT,
        &Options {
            include_references: true,
            stopwords: vec!["carbon".into()],
            ..Default::default()
        },
    );
    assert!(a.statistics.terms.contains_key("bibliographyonly"));
    assert!(!a.statistics.terms.contains_key("carbon"));
    assert!(!a.statistics.bigrams.contains_key("soil carbon"));
    let a = article::analyze(
        "a",
        TEXT,
        &Options {
            sections: vec!["Results".into()],
            ..Default::default()
        },
    );
    assert!(!a.statistics.terms.contains_key("spectrometry"));
    let s = statistics::compute(
        &[Passage {
            section: "Body".into(),
            line: 1,
            text: "alpha and beta. gamma delta".into(),
        }],
        &Options::default(),
    );
    assert!(!s.bigrams.contains_key("alpha beta"));
    assert!(!s.bigrams.contains_key("beta gamma"));
}
#[test]
fn collection_deduplicates_and_normalizes_equal_article_weights() {
    let a = article::analyze("a", TEXT, &Options::default());
    let duplicate = a.clone();
    let other = article::analyze(
        "b",
        "# Other\nYear: 2024\nsoil soil carbon",
        &Options::default(),
    );
    let mut docs = vec![a, duplicate, other];
    let c = collection::analyze(&mut docs);
    assert_eq!(c.articles.len(), 2);
    assert_eq!(c.duplicates.len(), 1);
    assert_eq!(c.years.len(), 2);
    assert_eq!(c.word_count_box.len(), 5);
    let soil = c.terms.iter().find(|t| t.term == "soil").unwrap();
    assert_eq!(soil.documents, 2);
    let expected = docs
        .iter()
        .map(|a| a.statistics.terms["soil"] as f64 / a.statistics.words as f64 * 1000.0)
        .sum::<f64>()
        / 2.0;
    assert!((soil.per_1000 - expected).abs() < 1e-8);
    assert!((c.similarity[0][0] - 1.0).abs() < 1e-8);
    assert_eq!(c.overlap[0][1], c.overlap[1][0]);
    assert!(!docs[0].candidate_keywords.is_empty());
}
#[test]
fn pipeline_cache_invalidation_recursion_errors_and_cancellation() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("input");
    fs::create_dir(&input).unwrap();
    fs::create_dir(input.join("nested")).unwrap();
    fs::write(input.join("a.md"), TEXT).unwrap();
    fs::write(input.join("nested/b.md"), "# Second\nDifferent content").unwrap();
    fs::write(input.join("bad.md"), [0xff, 0xfe]).unwrap();
    let db = dir.path().join("db.sqlite");
    crate::database::Database::open(&db).unwrap();
    let progress = Arc::new(Mutex::new(documents::Progress::default()));
    let cancel = Arc::new(AtomicBool::new(false));
    let options = Options {
        recursive: true,
        ..Default::default()
    };
    let first = documents::run(
        &input,
        None,
        &db,
        &options,
        progress.clone(),
        cancel.clone(),
    )
    .unwrap();
    assert_eq!(first.articles.len(), 2);
    assert_eq!(progress.lock().unwrap().errors.len(), 1);
    *progress.lock().unwrap() = Default::default();
    documents::run(
        &input,
        None,
        &db,
        &options,
        progress.clone(),
        cancel.clone(),
    )
    .unwrap();
    assert_eq!(progress.lock().unwrap().cached, 2);
    fs::write(input.join("a.md"), "# Changed\nNew soil study").unwrap();
    *progress.lock().unwrap() = Default::default();
    documents::run(
        &input,
        None,
        &db,
        &options,
        progress.clone(),
        cancel.clone(),
    )
    .unwrap();
    assert_eq!(progress.lock().unwrap().cached, 1);
    assert_eq!(documents::scan(&input, false).unwrap().len(), 2);
    cancel.store(true, Ordering::Relaxed);
    let result = documents::run(&input, None, &db, &options, progress.clone(), cancel).unwrap();
    assert!(result.articles.is_empty());
    assert!(progress.lock().unwrap().cancelled);
}
#[test]
fn migration_archives_saved_data_without_deleting_publications() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("old.db");
    let conn = rusqlite::Connection::open(&path).unwrap();
    for sql in [
        include_str!("../../migrations/001_initial.sql"),
        include_str!("../../migrations/002_monitors.sql"),
        include_str!("../../migrations/003_timeline_index.sql"),
        include_str!("../../migrations/004_citation_cache.sql"),
    ] {
        conn.execute_batch(sql).unwrap();
    }
    conn.execute(
        "INSERT INTO saved_searches(id,payload) VALUES('old','preserved')",
        [],
    )
    .unwrap();
    drop(conn);
    let db = crate::database::Database::open(&path).unwrap();
    let text: String = db
        .connection
        .query_row(
            "SELECT payload FROM archived_saved_searches WHERE id='old'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(text, "preserved");
    assert!(db
        .connection
        .prepare("SELECT * FROM saved_searches")
        .is_err());
}
fn pdf(text: bool) -> Vec<u8> {
    let content = if text {
        "BT /F1 14 Tf 50 750 Td (Scientific article with readable text and soil carbon measurements.) Tj 0 -30 Td (Methods include mass spectrometry for multiple soil samples.) Tj ET"
    } else {
        ""
    };
    pdf_content(content)
}
fn pdf_content(content: &str) -> Vec<u8> {
    let objects=["<< /Type /Catalog /Pages 2 0 R >>".to_string(),"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into(),"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>".into(),"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".into(),format!("<< /Length {} >>\nstream\n{}\nendstream",content.len(),content)];
    let mut out = String::from("%PDF-1.4\n");
    let mut offsets = vec![0];
    for (i, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.push_str(&format!("{} 0 obj\n{}\nendobj\n", i + 1, object));
    }
    let xref = out.len();
    out.push_str("xref\n0 6\n0000000000 65535 f \n");
    for offset in &offsets[1..] {
        out.push_str(&format!("{offset:010} 00000 n \n"));
    }
    out.push_str(&format!(
        "trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n"
    ));
    out.into_bytes()
}
#[test]
fn pdf_conversion_preserves_originals_and_detects_unreadable_documents() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in");
    let output = dir.path().join("out");
    fs::create_dir(&input).unwrap();
    fs::create_dir(&output).unwrap();
    let bytes = pdf(true);
    fs::write(input.join("article.pdf"), &bytes).unwrap();
    fs::write(input.join("scanned.pdf"), pdf(false)).unwrap();
    fs::write(input.join("malformed.pdf"), "broken").unwrap();
    let db = dir.path().join("db");
    crate::database::Database::open(&db).unwrap();
    let p = Arc::new(Mutex::new(documents::Progress::default()));
    let cancel = Arc::new(AtomicBool::new(false));
    let options = Options {
        convert: true,
        ..Default::default()
    };
    let result = documents::run(
        &input,
        Some(&output),
        &db,
        &options,
        p.clone(),
        cancel.clone(),
    )
    .unwrap();
    assert_eq!(result.articles.len(), 1);
    assert_eq!(p.lock().unwrap().converted, 1);
    assert_eq!(p.lock().unwrap().errors.len(), 2);
    assert_eq!(fs::read(input.join("article.pdf")).unwrap(), bytes);
    *p.lock().unwrap() = Default::default();
    documents::run(&input, Some(&output), &db, &options, p.clone(), cancel).unwrap();
    assert_eq!(p.lock().unwrap().converted, 0);
    assert_eq!(p.lock().unwrap().cached, 2);
}

#[test]
fn double_column_pdf_and_multiline_equations_keep_source_text() {
    let bytes = pdf_content("BT /F1 12 Tf 40 750 Td (Left column scientific methods and measurements in soil research.) Tj 300 0 Td (Right column scientific results and observed carbon measurements.) Tj ET");
    let result = pdf_inspector::process_pdf_mem(&bytes).unwrap();
    let text = result.markdown.unwrap();
    assert!(text.contains("Left column"));
    assert!(text.contains("Right column"));
    let markdown = "# Title\n\n## Methods\n\nSpecific procedure.\n\n## Equations\n$$\nx = y + z\n$$\n## Keywords\nsoil; carbon\n## References\nCitation only.";
    let a = article::analyze("math.md", markdown, &Options::default());
    assert_eq!(a.fields["equations"][0].text, "$$\nx = y + z\n$$");
    assert_eq!(a.author_keywords, vec!["soil", "carbon"]);
    for p in &a.sections {
        assert_eq!(
            markdown.lines().nth(p.line - 1).unwrap(),
            p.text.lines().next().unwrap_or("")
        );
    }
    let b = article::analyze(
        "untitled.md",
        "## Methods\nMethod without a title",
        &Options::default(),
    );
    assert!(b.title.is_none());
}

#[test]
fn publisher_layout_recovers_split_title_authors_inline_doi_and_issue_year() {
    let text="Journal of Materials (2005) 26:1097\n\n# Journal of Materials\n\n## A rigorous study of mineral formation in\n\nconfined spaces\n\nAda M. Example<sup>1,2</sup>, Benoît Researcher¹ & C. Scientist² 1 Trauma Department, Example University\n\nReceived 2003; Accepted 2004\n\nCitation: Example (2005). doi:10.1234/journal. study.0001\n\nAbstract\n\nA short abstract.\n\nMaterials and Methods\n\nWe measured mineral formation.\n\n### Cell culture\n\nCells were cultured.\n\nResults Measured formation increased.\n\nReferences\n\n1. Someone. bibliographyonly doi:10.9999/cited\n\n### More references\n\nreferenceonlyword\n";
    let a = article::analyze("synthetic.md", text, &Options::default());
    assert_eq!(
        a.title.as_deref(),
        Some("A rigorous study of mineral formation in confined spaces")
    );
    assert_eq!(
        a.authors,
        vec!["Ada M. Example", "Benoît Researcher", "C. Scientist"]
    );
    assert_eq!(a.doi.as_deref(), Some("10.1234/journal.study.0001"));
    assert_eq!(a.year, Some(2005));
    assert_eq!(a.fields["methods"].len(), 2);
    assert!(!a.fields["findings"].is_empty());
    assert_eq!(a.fields["references"].len(), 2);
    assert!(!a.statistics.terms.contains_key("bibliographyonly"));
    assert!(!a.statistics.terms.contains_key("referenceonlyword"));
    assert_eq!(a.cited_dois, vec!["10.9999/cited"]);
}
#[test]
fn metadata_header_uses_pdf_title_but_not_creation_year_or_truncated_author_list() {
    let text="<!-- sciforatlas-pdf-v2 {\"title\":\"A complete title about mineral formation\",\"author\":\"Ada Example\",\"subject\":\"Journal (2018) 9:12 DOI:10.1234/article\",\"keywords\":null,\"warnings\":[\"Check page 2\"]} -->\n\n# A complete title about\n\n# mineral formation\n\nAda Example¹ & Bo Scientist²\n\nAbstract\nBody text.\n";
    let a = article::analyze("pdf", text, &Options::default());
    assert_eq!(
        a.title.as_deref(),
        Some("A complete title about mineral formation")
    );
    assert_eq!(a.authors.len(), 2);
    assert_eq!(a.doi.as_deref(), Some("10.1234/article"));
    assert_eq!(a.year, Some(2018));
    assert_eq!(a.warnings, vec!["Check page 2"]);
}
#[test]
fn inline_markup_and_line_wraps_do_not_fragment_scientific_terms() {
    let stats = statistics::compute(
        &[Passage {
            section: "Methods / Culture".into(),
            line: 1,
            text: "min**eral** mineral\nformation Ca<sub>2</sub>".into(),
        }],
        &Options {
            sections: vec!["Methods".into()],
            ..Default::default()
        },
    );
    assert_eq!(stats.terms["mineral"], 2);
    assert_eq!(stats.bigrams["mineral formation"], 1);
    assert_eq!(stats.terms["ca2"], 1);
}

#[test]
fn author_list_continues_across_heading_fragments_and_final_ampersand() {
    let text="# A sufficiently descriptive scientific article title\n\n#### Ada Example\n\n1, Bo Scientist 2,\n\n#### Cy Researcher\n\n3, Di Investigator 4\n\n#### & Eve Scholar\n\nAbstract\nA paragraph.\n";
    let a = article::analyze("wrapped.md", text, &Options::default());
    assert_eq!(
        a.authors,
        vec![
            "Ada Example",
            "Bo Scientist",
            "Cy Researcher",
            "Di Investigator",
            "Eve Scholar"
        ]
    );
}

#[test]
fn narrative_publication_mentions_do_not_override_issue_year() {
    let a=article::analyze("dates.md","Journal (2024) 12:3\n# An article with a descriptive title\n## Abstract\nA method previously published in 1998 was used.\n## Methods\nBody",&Options::default());
    assert_eq!(a.year, Some(2024));
}

#[test]
fn literal_doi_underscores_and_table_embedded_captions_are_preserved() {
    let a=article::analyze("details.md","# A descriptive title for testing metadata\nDOI: <https://doi.org/10.1234/test_record>\n## Results\n|Table 1. Mineral quantities.|||\n|---|---|---|\n|a|b|c|",&Options::default());
    assert_eq!(a.doi.as_deref(), Some("10.1234/test_record"));
    assert_eq!(a.fields["tables"].len(), 1);
}
