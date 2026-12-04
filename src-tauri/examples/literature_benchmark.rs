use sciforatlas_core::{
    database::Database,
    literature::{documents, Options},
};
use std::{
    fs,
    sync::{atomic::AtomicBool, Arc, Mutex},
};
fn main() {
    let root = tempfile::tempdir().unwrap();
    if let Some(folder) = std::env::args().nth(1) {
        let db = root.path().join("pdf.db");
        Database::open(&db).unwrap();
        for mode in ["cold", "warm"] {
            let p = Arc::new(Mutex::new(documents::Progress::default()));
            let result = documents::run(
                std::path::Path::new(&folder),
                Some(root.path()),
                &db,
                &Options {
                    convert: true,
                    ..Default::default()
                },
                p.clone(),
                Arc::new(AtomicBool::new(false)),
            )
            .unwrap();
            println!(
                "PDF {mode}: {} articles, {}",
                result.articles.len(),
                serde_json::to_string(&*p.lock().unwrap()).unwrap()
            );
        }
        return;
    }
    for count in [10, 100, 1000] {
        let input = root.path().join(format!("input-{count}"));
        fs::create_dir(&input).unwrap();
        for i in 0..count {
            let text=format!("# Article {i}\nDOI: 10.1234/bench{i}\nAuthors: Benchmark Author\nYear: 2024\n## Methods\n{}\n## Results\nSoil carbon increased.\n## References\nExcluded reference bibliography.","Soil carbon measured with mass spectrometry across forest ecosystems. ".repeat(100));
            fs::write(input.join(format!("{i:04}.md")), text).unwrap();
        }
        let db = root.path().join(format!("{count}.db"));
        Database::open(&db).unwrap();
        for mode in ["cold", "warm"] {
            let p = Arc::new(Mutex::new(documents::Progress::default()));
            let result = documents::run(
                &input,
                None,
                &db,
                &Options::default(),
                p.clone(),
                Arc::new(AtomicBool::new(false)),
            )
            .unwrap();
            println!(
                "{count},{mode},{},{}",
                result.articles.len(),
                serde_json::to_string(&*p.lock().unwrap()).unwrap()
            );
        }
    }
}
