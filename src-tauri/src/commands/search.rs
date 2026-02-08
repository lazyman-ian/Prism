use tauri::State;

use crate::indexer::Indexer;
use crate::models::*;

#[tauri::command]
pub fn search_sessions(
    query: SearchQuery,
    indexer: State<'_, std::sync::Mutex<Indexer>>,
) -> Result<SearchResults, String> {
    let idx = indexer.lock().map_err(|e| e.to_string())?;
    idx.search.search(&query).map_err(|e| e.to_string())
}
