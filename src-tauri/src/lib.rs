pub mod application;
pub mod citations;
#[cfg(feature = "desktop")]
mod commands;
pub mod credentials;
pub mod database;
pub mod domain;
pub mod literature;
pub mod providers;
#[cfg(feature = "desktop")]
pub fn run() {
    use tauri::Manager;
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let path = app.path().app_data_dir()?;
            std::fs::create_dir_all(&path)?;
            let state = application::AppState::new(&path.join("library.db"))
                .map_err(std::io::Error::other)?;
            app.manage(state);
            app.manage(literature::commands::State::new(path.join("library.db")));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            literature::commands::literature_folder,
            literature::commands::literature_run,
            literature::commands::literature_progress,
            literature::commands::literature_cancel,
            literature::commands::literature_result,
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
        ])
        .run(tauri::generate_context!())
        .expect("sciforatlas could not start; check application-data directory permissions and desktop dependencies");
}
