//! Offline native acceptance using a temporary scientific Markdown fixture and database.
use sciforatlas_core::{
    database::Database,
    literature::{commands, documents, Options},
};
use std::sync::{atomic::AtomicBool, Arc, Mutex};
#[tauri::command]
fn native_report(message: String, failed: bool, app: tauri::AppHandle) {
    println!("Native literature acceptance: {message}");
    app.exit(i32::from(failed));
}
fn main() {
    let directory = tempfile::tempdir().unwrap();
    let db = directory.path().join("native.db");
    Database::open(&db).unwrap();
    let input = directory.path().join("input");
    std::fs::create_dir(&input).unwrap();
    std::fs::write(
        input.join("article.md"),
        include_str!("../tests/fixtures/article.md"),
    )
    .unwrap();
    documents::run(
        &input,
        None,
        &db,
        &Options::default(),
        Arc::new(Mutex::new(documents::Progress::default())),
        Arc::new(AtomicBool::new(false)),
    )
    .unwrap();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(commands::State::new(db))
        .invoke_handler(tauri::generate_handler![
            commands::literature_result,
            commands::literature_progress,
            native_report
        ])
        .on_page_load(|view, payload| {
            if matches!(payload.event(), tauri::webview::PageLoadEvent::Finished) {
                view.eval(include_str!("native_literature_acceptance.js"))
                    .unwrap();
            }
        })
        .run(tauri::generate_context!())
        .expect("native runtime");
}
