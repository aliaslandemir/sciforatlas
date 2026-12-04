//! Opt-in native UI acceptance. Requires the Vite dev server; uses real provider APIs
//! and an isolated temporary SQLite directory. No test hooks enter the production binary.
use sciforatlas_core::{application, citations, credentials, domain, literature};
#[path = "../src/commands/mod.rs"]
mod commands;
#[tauri::command]
fn native_report(message: String, failed: bool, app: tauri::AppHandle) {
    println!(
        "Native citation acceptance: {}",
        message.chars().take(500).collect::<String>()
    );
    if failed {
        app.exit(1);
    }
}
fn main() {
    let directory = tempfile::tempdir().expect("temporary native test directory");
    let state =
        application::AppState::new(&directory.path().join("native.db")).expect("test database");
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(state)
        .manage(literature::commands::State::new(
            directory.path().join("native.db"),
        ))
        .invoke_handler(tauri::generate_handler![
            commands::search_publications,
            commands::cancel_search,
            commands::save_publication,
            commands::list_library,
            commands::remove_publication,
            commands::explore_citations,
            commands::export_file,
            commands::library_timeline,
            commands::credential_status,
            commands::configure_credential,
            literature::commands::literature_folder,
            literature::commands::literature_result,
            literature::commands::literature_progress,
            literature::commands::literature_run,
            literature::commands::literature_cancel,
            native_report
        ])
        .on_page_load(|webview, payload| {
            if matches!(payload.event(), tauri::webview::PageLoadEvent::Finished) {
                webview
                    .eval(include_str!("native_citation_acceptance.js"))
                    .expect("native test script");
            }
        })
        .run(tauri::generate_context!())
        .expect("native test runtime");
}
