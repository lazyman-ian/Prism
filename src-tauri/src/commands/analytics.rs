use tauri::State;

use crate::indexer::Indexer;
use crate::models::*;

#[tauri::command]
pub fn get_analytics(
    date_range: Option<(i64, i64)>,
    indexer: State<'_, std::sync::Mutex<Indexer>>,
) -> Result<Analytics, String> {
    let idx = indexer.lock().map_err(|e| e.to_string())?;
    let result = idx
        .store
        .get_analytics(date_range)
        .map_err(|e| e.to_string())?;

    Ok(result)
}
