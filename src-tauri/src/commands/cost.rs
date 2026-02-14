use std::sync::Mutex;

use tauri::State;

use crate::indexer::Indexer;
use crate::models::{CostAnalytics, TokenUsage};

#[tauri::command]
pub fn get_cost_analytics(
    indexer: State<'_, Mutex<Indexer>>,
    date_range: Option<(i64, i64)>,
    project: Option<String>,
) -> Result<CostAnalytics, String> {
    let indexer = indexer.lock().map_err(|e| e.to_string())?;
    indexer
        .store
        .get_cost_analytics(date_range, project.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_session_cost(
    indexer: State<'_, Mutex<Indexer>>,
    session_id: String,
) -> Result<Vec<TokenUsage>, String> {
    let indexer = indexer.lock().map_err(|e| e.to_string())?;
    indexer
        .store
        .get_session_token_usages(&session_id)
        .map_err(|e| e.to_string())
}
