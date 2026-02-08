use std::sync::Mutex;

use tauri::{Emitter, Manager, State};

use crate::indexer::file_watcher::{FileWatcher, WatchEvent};
use crate::indexer::Indexer;
use crate::utils::paths;

#[tauri::command]
pub async fn start_watcher(
    app: tauri::AppHandle,
    watcher_state: State<'_, Mutex<Option<FileWatcher>>>,
) -> Result<(), String> {
    let projects_dir = paths::claude_projects_dir().map_err(|e| e.to_string())?;

    let watcher = FileWatcher::new(&projects_dir).map_err(|e| e.to_string())?;

    // Store watcher in state
    {
        let mut ws = watcher_state.lock().map_err(|e| e.to_string())?;
        *ws = Some(watcher);
    }

    // Start event polling loop
    let app_handle = app.clone();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(std::time::Duration::from_millis(500));

            let ws_state = match app_handle.try_state::<Mutex<Option<FileWatcher>>>() {
                Some(s) => s,
                None => break,
            };
            let ws_guard = match ws_state.lock() {
                Ok(g) => g,
                Err(_) => continue,
            };
            let watcher: &FileWatcher = match ws_guard.as_ref() {
                Some(w) => w,
                None => break,
            };

            // Collect events while lock is held
            let mut events = Vec::new();
            while let Some(event) = watcher.try_recv() {
                events.push(event);
            }
            drop(ws_guard);

            // Process events without holding watcher lock
            for event in events {
                let (change_type, path) = match event {
                    WatchEvent::Created(p) => ("created", p),
                    WatchEvent::Changed(p) => ("modified", p),
                    WatchEvent::Removed(p) => ("deleted", p),
                };

                // Re-index the changed file
                if change_type != "deleted" {
                    if let Some(idx_state) = app_handle.try_state::<Mutex<Indexer>>() {
                        if let Ok(idx) = idx_state.lock() {
                            let _ = idx.index_single_file(&path);
                        }
                    }
                }

                // Emit event to frontend
                let session_id = path
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();

                let _ = app_handle.emit(
                    "session-file-changed",
                    serde_json::json!({
                        "session_id": session_id,
                        "change_type": change_type,
                        "timestamp": chrono::Utc::now().timestamp_millis(),
                    }),
                );
            }
        }
    });

    Ok(())
}

#[tauri::command]
pub async fn stop_watcher(
    watcher_state: State<'_, Mutex<Option<FileWatcher>>>,
) -> Result<(), String> {
    let mut ws = watcher_state.lock().map_err(|e| e.to_string())?;
    *ws = None;
    Ok(())
}
