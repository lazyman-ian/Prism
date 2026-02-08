use tauri::State;

use crate::indexer::Indexer;
use crate::models::*;

#[tauri::command]
pub fn get_history(
    limit: Option<i64>,
    indexer: State<'_, std::sync::Mutex<Indexer>>,
) -> Result<Vec<HistoryEntry>, String> {
    let idx = indexer.lock().map_err(|e| e.to_string())?;
    let limit = limit.unwrap_or(100);
    idx.store.get_history(limit).map_err(|e| e.to_string())
}
