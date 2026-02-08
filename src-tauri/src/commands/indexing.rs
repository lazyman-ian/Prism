use std::sync::Mutex;

use tauri::{Emitter, State};

use crate::indexer::Indexer;
use crate::models::*;

#[tauri::command]
pub fn index_all_sessions(
    app: tauri::AppHandle,
    indexer: State<'_, Mutex<Indexer>>,
    index_state: State<'_, Mutex<IndexState>>,
) -> Result<IndexStats, String> {
    // Acquire indexer lock first, before setting is_indexing flag
    let idx = indexer.lock().map_err(|e| e.to_string())?;

    // Mark indexing started (only after lock acquired)
    {
        let mut state = index_state.lock().map_err(|e| e.to_string())?;
        state.is_indexing = true;
    }

    let callback = |progress: IndexProgress| {
        let _ = app.emit("indexing-progress", &progress);
    };
    let result = idx.index_all_sessions(Some(&callback));

    // Always mark indexing finished, regardless of success/failure
    if let Ok(mut state) = index_state.lock() {
        state.is_indexing = false;
        if result.is_ok() {
            state.last_indexed_at = Some(chrono::Utc::now().timestamp_millis());
        }
    }

    result.map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_index_status(
    indexer: State<'_, Mutex<Indexer>>,
    index_state: State<'_, Mutex<IndexState>>,
) -> Result<IndexStatus, String> {
    let idx = indexer.lock().map_err(|e| e.to_string())?;
    let total_sessions = idx.store.get_session_count().map_err(|e| e.to_string())?;
    let index_size_bytes = idx
        .store
        .get_index_size_bytes()
        .map_err(|e| e.to_string())?;

    let state = index_state.lock().map_err(|e| e.to_string())?;

    Ok(IndexStatus {
        is_indexing: state.is_indexing,
        last_indexed_at: state.last_indexed_at,
        total_sessions,
        index_size_bytes,
    })
}
