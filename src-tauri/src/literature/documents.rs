use super::{
    article,
    collection::{self, Collection},
    Article, Options,
};
use crate::database::Database;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc, Mutex,
    },
    time::Instant,
};
const MAX_FILE: u64 = 32 * 1024 * 1024;
const MAX_TOTAL: u64 = 256 * 1024 * 1024;
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Progress {
    pub running: bool,
    pub total: usize,
    pub completed: usize,
    pub converted: usize,
    pub cached: usize,
    pub errors: Vec<String>,
    pub cancelled: bool,
    pub elapsed_ms: u128,
    pub conversion_ms: u128,
    pub article_ms: u128,
    pub collection_ms: u128,
}
pub type SharedProgress = Arc<Mutex<Progress>>;
pub fn read_bounded(path: &Path) -> Result<Vec<u8>, String> {
    if fs::symlink_metadata(path)
        .map_err(|e| e.to_string())?
        .file_type()
        .is_symlink()
    {
        return Err("Symbolic links are not imported.".into());
    }
    let file = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    file.take(MAX_FILE + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_FILE {
        return Err("Document exceeds 32 MiB.".into());
    }
    Ok(bytes)
}
pub fn scan(root: &Path, recursive: bool) -> Result<Vec<PathBuf>, String> {
    let mut pending = vec![root.to_path_buf()];
    let mut files = Vec::new();
    let mut total = 0;
    let mut entries = 0;
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
            let entry = entry.map_err(|e| e.to_string())?;
            entries += 1;
            if entries > 100_000 {
                return Err(
                    "Folder exceeds 100,000 directory entries; select a smaller folder.".into(),
                );
            }
            let kind = entry.file_type().map_err(|e| e.to_string())?;
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() && recursive {
                pending.push(entry.path());
            }
            if kind.is_file()
                && entry
                    .path()
                    .extension()
                    .and_then(|s| s.to_str())
                    .is_some_and(|s| ["pdf", "md", "markdown"].contains(&s.to_lowercase().as_str()))
            {
                total += entry.metadata().map_err(|e| e.to_string())?.len();
                files.push(entry.path());
                if files.len() > 1000 || total > MAX_TOTAL {
                    return Err(
                        "Import limit: 1,000 documents / 256 MiB. Select a smaller folder.".into(),
                    );
                }
            }
        }
    }
    files.sort();
    Ok(files)
}
fn hash(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}
fn process(
    path: &Path,
    output: Option<&Path>,
    options: &Options,
    db: &Database,
    progress: &SharedProgress,
    cancel: &AtomicBool,
) -> Result<Option<Article>, String> {
    if cancel.load(Ordering::Relaxed) {
        return Ok(None);
    }
    let bytes = read_bounded(path)?;
    let source = path.to_string_lossy().to_string();
    let pdf = path
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("pdf"));
    let markdown = if pdf {
        if !options.convert {
            return Ok(None);
        }
        let output = output.ok_or("Select an output folder before converting PDFs.")?;
        let digest = format!("pdf-v2:{}", hash(&bytes));
        let old:Option<(String,String,String)>=db.connection.query_row("SELECT content_hash,output,output_hash FROM literature_conversions WHERE source=?1",[&source],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).optional().map_err(|e|e.to_string())?;
        let cached = old
            .filter(|(h, p, _)| h == &digest && Path::new(p).parent() == Some(output))
            .and_then(|(_, p, h)| read_bounded(Path::new(&p)).ok().filter(|b| hash(b) == h))
            .and_then(|b| String::from_utf8(b).ok());
        if let Some(text) = cached {
            progress.lock().unwrap().cached += 1;
            text
        } else {
            let start = Instant::now();
            let text = super::pdf::convert(&bytes)?;
            progress.lock().unwrap().conversion_ms += start.elapsed().as_millis();
            if text.len() as u64 > MAX_FILE {
                return Err("Converted Markdown exceeds 32 MiB.".into());
            }
            if cancel.load(Ordering::Relaxed) {
                return Ok(None);
            }
            // Content-addressed output never overwrites an original or user-edited file.
            let name = format!(
                "sciforatlas-{}-{}.md",
                &hash(source.as_bytes())[..16],
                &hash(&bytes)[..16]
            );
            let mut destination = output.join(name);
            if destination.exists() {
                destination = output.join(format!("sciforatlas-{}.md", uuid::Uuid::new_v4()));
            }
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&destination)
                .map_err(|e| {
                    format!(
                        "Cannot create {} (existing files are preserved): {e}",
                        destination.display()
                    )
                })?;
            if let Err(e) = file
                .write_all(text.as_bytes())
                .and_then(|_| file.sync_all())
            {
                let _ = fs::remove_file(&destination);
                return Err(e.to_string());
            }
            db.connection.execute("INSERT INTO literature_conversions(source,content_hash,output,output_hash) VALUES(?1,?2,?3,?4) ON CONFLICT(source) DO UPDATE SET content_hash=excluded.content_hash,output=excluded.output,output_hash=excluded.output_hash",params![source,digest,destination.to_string_lossy(),hash(text.as_bytes())]).map_err(|e|e.to_string())?;
            progress.lock().unwrap().converted += 1;
            text
        }
    } else {
        String::from_utf8(bytes).map_err(|_| "Markdown must be UTF-8.".to_string())?
    };
    if markdown.trim().is_empty() {
        return Err("Empty document.".into());
    }
    let key = hash(
        format!(
            "analysis-v6:{}:{}:{}",
            source,
            hash(markdown.as_bytes()),
            serde_json::to_string(&(
                options.include_references,
                &options.stopwords,
                &options.sections
            ))
            .map_err(|e| e.to_string())?
        )
        .as_bytes(),
    );
    let cached: Option<String> = db
        .connection
        .query_row(
            "SELECT payload FROM literature_articles WHERE cache_key=?1",
            [&key],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    if let Some(payload) = cached {
        progress.lock().unwrap().cached += 1;
        return serde_json::from_str(&payload)
            .map(Some)
            .map_err(|e| e.to_string());
    }
    let start = Instant::now();
    let article = article::analyze(&source, &markdown, options);
    progress.lock().unwrap().article_ms += start.elapsed().as_millis();
    db.connection.execute("INSERT INTO literature_articles(cache_key,content_hash,source,payload,analyzed_at) VALUES(?1,?2,?3,?4,?5)",params![key,article.id,source,serde_json::to_string(&article).map_err(|e|e.to_string())?,article.analyzed_at]).map_err(|e|e.to_string())?;
    Ok(Some(article))
}
pub fn run(
    root: &Path,
    output: Option<&Path>,
    db_path: &Path,
    options: &Options,
    progress: SharedProgress,
    cancel: Arc<AtomicBool>,
) -> Result<Collection, String> {
    options.validate()?;
    let start = Instant::now();
    let files = scan(root, options.recursive)?;
    progress.lock().unwrap().total = files.len();
    // Two workers bound PDF parsing, filesystem work and SQLite connections.
    let next = AtomicUsize::new(0);
    let articles = std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for _ in 0..2 {
            handles.push(scope.spawn(|| -> Result<Vec<Article>, String> {
                let db = Database::open(db_path)?;
                let mut articles = Vec::new();
                loop {
                    if cancel.load(Ordering::Relaxed) {
                        break;
                    }
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(path) = files.get(index) else {
                        break;
                    };
                    match process(path, output, options, &db, &progress, &cancel) {
                        Ok(Some(a)) => articles.push(a),
                        Ok(None) => {}
                        Err(e) => progress
                            .lock()
                            .unwrap()
                            .errors
                            .push(format!("{}: {e}", path.display())),
                    }
                    progress.lock().unwrap().completed += 1;
                }
                Ok(articles)
            }));
        }
        let mut all = Vec::new();
        for handle in handles {
            all.extend(handle.join().map_err(|_| "Document worker failed.")??);
        }
        Ok::<_, String>(all)
    })?;
    let mut articles = articles;
    articles.sort_by(|a, b| a.source.cmp(&b.source));
    let collection_start = Instant::now();
    let mut collection = collection::analyze(&mut articles);
    collection.errors = progress.lock().unwrap().errors.clone();
    collection.incomplete = cancel.load(Ordering::Relaxed)
        || !collection.errors.is_empty()
        || collection
            .warnings
            .iter()
            .any(|w| w.contains("Partial PDF extraction"));
    collection.options = options.clone();
    let db = Database::open(db_path)?;
    let tx = db
        .connection
        .unchecked_transaction()
        .map_err(|e| e.to_string())?;
    // Keep the last run's detail independent of older option-specific cache entries.
    tx.execute_batch("DELETE FROM literature_last_articles;")
        .map_err(|e| e.to_string())?;
    for a in articles {
        tx.execute(
            "INSERT INTO literature_last_articles(id,payload) VALUES(?1,?2)",
            params![a.id, serde_json::to_string(&a).map_err(|e| e.to_string())?],
        )
        .map_err(|e| e.to_string())?;
    }
    tx.execute("INSERT INTO literature_report(id,payload) VALUES(1,?1) ON CONFLICT(id) DO UPDATE SET payload=excluded.payload",[serde_json::to_string(&collection).map_err(|e|e.to_string())?]).map_err(|e|e.to_string())?;
    tx.execute_batch("DELETE FROM literature_articles WHERE cache_key IN (SELECT cache_key FROM (SELECT cache_key, ROW_NUMBER() OVER (ORDER BY analyzed_at DESC,cache_key) AS n, SUM(length(payload)) OVER (ORDER BY analyzed_at DESC,cache_key) AS bytes FROM literature_articles) WHERE n>2000 OR bytes>134217728);").map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;
    let mut p = progress.lock().unwrap();
    p.collection_ms = collection_start.elapsed().as_millis();
    p.elapsed_ms = start.elapsed().as_millis();
    p.cancelled = cancel.load(Ordering::Relaxed);
    Ok(collection)
}
