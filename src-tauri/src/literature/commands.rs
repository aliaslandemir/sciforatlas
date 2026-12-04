use super::{
    documents::{self, Progress, SharedProgress},
    Options,
};
use crate::database::Database;
use rusqlite::OptionalExtension;
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};
use tauri_plugin_dialog::DialogExt;
pub struct State {
    pub db: PathBuf,
    folders: Mutex<[Option<PathBuf>; 2]>,
    progress: SharedProgress,
    cancel: Arc<AtomicBool>,
    running: Arc<AtomicBool>,
}
impl State {
    pub fn new(db: PathBuf) -> Self {
        Self {
            db,
            folders: Mutex::new([None, None]),
            progress: Arc::new(Mutex::new(Progress::default())),
            cancel: Arc::new(AtomicBool::new(false)),
            running: Arc::new(AtomicBool::new(false)),
        }
    }
}
#[tauri::command]
pub async fn literature_folder(
    app: tauri::AppHandle,
    state: tauri::State<'_, State>,
    output: bool,
) -> Result<Option<String>, String> {
    let path = tokio::task::spawn_blocking(move || app.dialog().file().blocking_pick_folder())
        .await
        .map_err(|e| e.to_string())?;
    let Some(path) = path else {
        return Ok(None);
    };
    let path = path
        .into_path()
        .map_err(|e| e.to_string())?
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let display = path.to_string_lossy().to_string();
    state.folders.lock().map_err(|e| e.to_string())?[usize::from(output)] = Some(path);
    Ok(Some(display))
}
#[tauri::command]
pub fn literature_progress(state: tauri::State<'_, State>) -> Result<Progress, String> {
    Ok(state.progress.lock().map_err(|e| e.to_string())?.clone())
}
#[tauri::command]
pub fn literature_cancel(state: tauri::State<'_, State>) {
    state.cancel.store(true, Ordering::Relaxed);
}
struct RunningGuard(Arc<AtomicBool>, SharedProgress);
impl Drop for RunningGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
        if let Ok(mut p) = self.1.lock() {
            p.running = false;
        }
    }
}
#[tauri::command]
pub async fn literature_run(
    state: tauri::State<'_, State>,
    options: Options,
) -> Result<super::collection::Collection, String> {
    options.validate()?;
    let folders = state.folders.lock().map_err(|e| e.to_string())?.clone();
    let root = folders[0].clone().ok_or("Select an input folder.")?;
    if options.convert && folders[1].is_none() {
        return Err("Select an output folder.".into());
    }
    if state.running.swap(true, Ordering::SeqCst) {
        return Err("A document operation is already running.".into());
    }
    let guard = RunningGuard(state.running.clone(), state.progress.clone());
    state.cancel.store(false, Ordering::Relaxed);
    *state.progress.lock().map_err(|e| e.to_string())? = Progress {
        running: true,
        ..Default::default()
    };
    let db = state.db.clone();
    let progress = state.progress.clone();
    let cancel = state.cancel.clone();
    tokio::task::spawn_blocking(move || {
        let _guard = guard;
        documents::run(
            &root,
            folders[1].as_deref(),
            &db,
            &options,
            progress,
            cancel,
        )
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
pub async fn literature_result(
    state: tauri::State<'_, State>,
    id: Option<String>,
) -> Result<Option<serde_json::Value>, String> {
    let path = state.db.clone();
    tokio::task::spawn_blocking(move || {
        let db = Database::open(&path)?;
        let payload: Option<String> = if let Some(id) = id {
            db.connection.query_row(
                "SELECT payload FROM literature_last_articles WHERE id=?1",
                [id],
                |r| r.get(0),
            )
        } else {
            db.connection.query_row(
                "SELECT payload FROM literature_report WHERE id=1",
                [],
                |r| r.get(0),
            )
        }
        .optional()
        .map_err(|e| e.to_string())?;
        payload
            .map(|s| serde_json::from_str(&s).map_err(|e| e.to_string()))
            .transpose()
    })
    .await
    .map_err(|e| e.to_string())?
}
