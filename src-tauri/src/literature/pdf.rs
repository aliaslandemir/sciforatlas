//! Keep PDF information-dictionary metadata with the converted text, without inventing dates.
use serde::{Deserialize, Serialize};
#[derive(Default, Serialize, Deserialize)]
pub struct Metadata {
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub keywords: Option<String>,
    pub warnings: Vec<String>,
}
const PREFIX: &str = "<!-- sciforatlas-pdf-v2 ";
pub fn embedded(text: &str) -> Option<Metadata> {
    serde_json::from_str(
        text.lines()
            .next()?
            .strip_prefix(PREFIX)?
            .strip_suffix(" -->")?,
    )
    .ok()
}
pub fn convert(bytes: &[u8]) -> Result<String, String> {
    let options = pdf_inspector::PdfOptions::new().markdown(pdf_inspector::MarkdownOptions {
        include_page_numbers: true,
        ..Default::default()
    });
    let result = pdf_inspector::process_pdf_mem_with_options(bytes, options)
        .map_err(|e| format!("Unreadable PDF: {e}"))?;
    let text = result
        .markdown
        .filter(|s| s.chars().filter(|c| c.is_alphabetic()).count() > 30)
        .ok_or("Scanned, image-only or unreadable PDF: no usable text; OCR is not enabled.")?;
    let mut warnings = Vec::new();
    if !result.pages_needing_ocr.is_empty() {
        warnings.push(format!("Partial PDF extraction: pages {:?} require OCR. Their text may be missing or incomplete; OCR is not enabled.",result.pages_needing_ocr));
    }
    if result.has_encoding_issues {
        warnings.push("PDF font encoding problems detected. Verify symbols and equations against the original PDF.".into());
    }
    if !result.layout.pages_with_columns.is_empty() {
        warnings.push("Multi-column PDF layout detected. Verify reading order, tables and captions against the original PDF.".into());
    }
    let metadata = Metadata {
        title: result.title,
        author: result.author,
        subject: result.subject,
        keywords: result.keywords,
        warnings,
    };
    let json = serde_json::to_string(&metadata)
        .map_err(|e| e.to_string())?
        .replace('<', "\\u003c");
    Ok(format!("{PREFIX}{json} -->\n\n{text}"))
}
