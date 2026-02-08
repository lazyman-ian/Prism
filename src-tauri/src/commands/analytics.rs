use tauri::State;

use crate::indexer::Indexer;
use crate::models::*;

#[tauri::command]
pub fn get_analytics(
    date_range: Option<(i64, i64)>,
    indexer: State<'_, std::sync::Mutex<Indexer>>,
) -> Result<Analytics, String> {
    eprintln!("🔍 get_analytics called with date_range: {:?}", date_range);

    let idx = indexer.lock().map_err(|e| e.to_string())?;
    let result = idx
        .store
        .get_analytics(date_range)
        .map_err(|e| e.to_string())?;

    eprintln!(
        "📊 Analytics result: total_sessions={}, by_project={}, by_tool={}, by_date={}",
        result.total_sessions,
        result.by_project.len(),
        result.by_tool.len(),
        result.by_date.len()
    );

    Ok(result)
}
