use std::sync::Mutex;

use tauri::State;

use crate::indexer::efficiency::{calculate_efficiency, EfficiencyScore};
use crate::indexer::Indexer;

#[tauri::command]
pub fn get_session_efficiency(
    indexer: State<'_, Mutex<Indexer>>,
    session_id: String,
) -> Result<EfficiencyScore, String> {
    let indexer = indexer.lock().map_err(|e| e.to_string())?;

    let session = indexer
        .store
        .get_session(&session_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("Session not found: {}", session_id))?;

    let token_usages = indexer
        .store
        .get_session_token_usages(&session_id)
        .map_err(|e| e.to_string())?;

    let tool_uses = indexer
        .store
        .get_session_tool_uses(&session_id)
        .map_err(|e| e.to_string())?;

    Ok(calculate_efficiency(
        &session_id,
        session.message_count,
        session.user_message_count,
        session.duration_ms,
        &token_usages,
        &tool_uses,
    ))
}

#[tauri::command]
pub fn get_hourly_efficiency(
    indexer: State<'_, Mutex<Indexer>>,
) -> Result<Vec<(i32, f64, i64)>, String> {
    let indexer = indexer.lock().map_err(|e| e.to_string())?;
    indexer
        .store
        .get_hourly_efficiency()
        .map_err(|e| e.to_string())
}
