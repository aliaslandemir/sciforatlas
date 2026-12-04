//! Local diagnostic utility. Optional output folder receives new review copies; originals are read-only.
use sciforatlas_core::literature::{article, documents, pdf, Options};
fn main() {
    let mut args = std::env::args().skip(1);
    let folder = args.next().expect("input folder");
    let output = args.next().map(std::path::PathBuf::from);
    if let Some(out) = &output {
        std::fs::create_dir_all(out).unwrap();
    }
    for path in documents::scan(std::path::Path::new(&folder), false).unwrap() {
        let start = std::time::Instant::now();
        let bytes = documents::read_bounded(&path).unwrap();
        let is_pdf = path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("pdf"));
        let text = if is_pdf {
            pdf::convert(&bytes)
        } else {
            String::from_utf8(bytes).map_err(|e| e.to_string())
        };
        let text = match text {
            Ok(text) => text,
            Err(error) => {
                println!(
                    "{}",
                    serde_json::json!({"file":path.display().to_string(),"error":error})
                );
                continue;
            }
        };
        let a = article::analyze(&path.to_string_lossy(), &text, &Options::default());
        println!(
            "{}",
            serde_json::json!({"file":path.file_name().unwrap().to_string_lossy(),"title":a.title,"doi":a.doi,"authors":a.authors,"year":a.year,"keywords":a.author_keywords,"warnings":a.warnings,"words":a.statistics.words,"elapsed_ms":start.elapsed().as_millis(),"sections":a.sections.iter().map(|p|&p.section).collect::<Vec<_>>(),"fields":a.fields.iter().map(|(k,v)|(k,v.len())).collect::<std::collections::BTreeMap<_,_>>() })
        );
        if let Some(out) = &output {
            let stem = path.file_name().unwrap().to_string_lossy();
            for (ext, data) in [
                ("json", serde_json::to_string_pretty(&a).unwrap()),
                ("md", text),
            ] {
                use std::io::Write;
                let mut file = std::fs::OpenOptions::new()
                    .create_new(true)
                    .write(true)
                    .open(out.join(format!("{stem}.{ext}")))
                    .expect("use a fresh output directory; existing files are preserved");
                file.write_all(data.as_bytes()).unwrap();
            }
        }
    }
}
