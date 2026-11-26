use crate::{
    application::{self, AppState},
    domain::{Publication, SearchQuery, SearchResult},
};
#[tauri::command]
pub async fn search_publications(
    state: tauri::State<'_, AppState>,
    query: SearchQuery,
    request_id: String,
) -> Result<SearchResult, String> {
    application::search_publications(&state, query, request_id).await
}
#[tauri::command]
pub fn cancel_search(state: tauri::State<'_, AppState>, request_id: String) -> Result<(), String> {
    application::cancel_search(&state, request_id)
}
#[tauri::command]
pub async fn save_publication(
    state: tauri::State<'_, AppState>,
    publication: Publication,
) -> Result<String, String> {
    application::save_publication(&state, publication).await
}
#[tauri::command]
pub async fn list_library(
    state: tauri::State<'_, AppState>,
    text: String,
    page: u32,
) -> Result<SearchResult, String> {
    application::list_library(&state, text, page).await
}
#[tauri::command]
pub async fn remove_publication(
    state: tauri::State<'_, AppState>,
    id: String,
) -> Result<(), String> {
    application::remove_publication(&state, id).await
}

#[tauri::command]
pub async fn explore_citations(
    state: tauri::State<'_, AppState>,
    id: String,
    options: crate::citations::Options,
    session_id: Option<String>,
    request_id: String,
) -> Result<crate::citations::Graph, String> {
    application::explore_network(&state, id, options, session_id, request_id).await
}

#[tauri::command]
pub async fn search_datasets(
    state: tauri::State<'_, AppState>,
    text: String,
    provider: String,
    page: u32,
) -> Result<crate::datasets::DatasetResult, String> {
    let _permit = state
        .research_slots
        .try_acquire()
        .map_err(|_| "Too many active research requests. Wait before retrying.")?;
    crate::datasets::search(&state.research_http, &text, &provider, page).await
}
#[tauri::command]
pub async fn list_monitors(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<crate::domain::Monitor>, String> {
    application::list_monitors(&state).await
}
#[tauri::command]
pub async fn save_monitor(
    state: tauri::State<'_, AppState>,
    monitor: crate::domain::Monitor,
) -> Result<(), String> {
    application::save_monitor(&state, monitor).await
}
#[tauri::command]
pub async fn remove_monitor(state: tauri::State<'_, AppState>, id: String) -> Result<(), String> {
    application::remove_monitor(&state, id).await
}

#[tauri::command]
pub async fn export_file(
    app: tauri::AppHandle,
    name: String,
    content: String,
) -> Result<bool, String> {
    use tauri_plugin_dialog::DialogExt;
    let extension = name.rsplit('.').next().unwrap_or("").to_owned();
    if !["bib", "ris", "csv", "json", "graphml"].contains(&extension.as_str())
        || !name.starts_with("sciforatlas-")
        || name.len() > 100
        || name
            .chars()
            .any(|c| !c.is_ascii_alphanumeric() && !['-', '.'].contains(&c))
        || content.len() > 20 * 1024 * 1024
    {
        return Err("Invalid export name, format, or size (maximum 20 MiB).".into());
    }
    tokio::task::spawn_blocking(move || {
        let Some(file) = app
            .dialog()
            .file()
            .set_file_name(&name)
            .add_filter("Research export", &[extension.as_str()])
            .blocking_save_file()
        else {
            return Ok(false);
        };
        let path = file.into_path().map_err(|e| e.to_string())?;
        std::fs::write(path, content).map_err(|e| format!("Could not save export: {e}"))?;
        Ok(true)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn library_timeline(
    state: tauri::State<'_, AppState>,
    year: Option<u16>,
    page: u32,
) -> Result<crate::domain::TimelineResult, String> {
    application::library_timeline(&state, year, page).await
}

#[tauri::command]
pub fn credential_status() -> Result<Vec<crate::credentials::CredentialStatus>, String> {
    crate::credentials::statuses()
}
#[tauri::command]
pub async fn configure_credential(
    provider: String,
    action: String,
    secret: Option<String>,
) -> Result<(), String> {
    tokio::task::spawn_blocking(move || crate::credentials::configure(provider, action, secret))
        .await
        .map_err(|_| "Credential operation failed.".to_string())?
}
