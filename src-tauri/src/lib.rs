mod commands;
mod indexer;
mod models;
mod utils;

#[cfg(test)]
mod tests;

use std::sync::Mutex;

use indexer::file_watcher::FileWatcher;
use indexer::Indexer;
use models::IndexState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            let indexer = Indexer::new().map_err(|e| {
                log::error!("Failed to initialize indexer: {}", e);
                e.to_string()
            })?;
            app.manage(Mutex::new(indexer));
            app.manage(Mutex::new(None::<FileWatcher>));
            app.manage(Mutex::new(IndexState {
                is_indexing: false,
                last_indexed_at: None,
            }));

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::indexing::index_all_sessions,
            commands::indexing::get_index_status,
            commands::sessions::get_sessions,
            commands::sessions::get_session,
            commands::sessions::get_session_full,
            commands::sessions::get_project_names,
            commands::sessions::export_session,
            commands::search::search_sessions,
            commands::analytics::get_analytics,
            commands::history::get_history,
            commands::watcher::start_watcher,
            commands::watcher::stop_watcher,
            commands::tasks::get_tasks,
            commands::tasks::update_task_status,
            commands::plans::get_plans,
            commands::cost::get_cost_analytics,
            commands::cost::get_session_cost,
            commands::efficiency::get_session_efficiency,
            commands::efficiency::get_hourly_efficiency,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
