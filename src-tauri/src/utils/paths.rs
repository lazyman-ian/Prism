use std::path::PathBuf;

use crate::models::AppError;

pub fn claude_base_dir() -> Result<PathBuf, AppError> {
    let home =
        dirs::home_dir().ok_or_else(|| AppError::Path("Cannot determine home directory".into()))?;
    Ok(home.join(".claude"))
}

pub fn claude_projects_dir() -> Result<PathBuf, AppError> {
    Ok(claude_base_dir()?.join("projects"))
}

pub fn claude_history_path() -> Result<PathBuf, AppError> {
    Ok(claude_base_dir()?.join("history.jsonl"))
}

pub fn app_data_dir() -> Result<PathBuf, AppError> {
    let home =
        dirs::home_dir().ok_or_else(|| AppError::Path("Cannot determine home directory".into()))?;
    let new_dir = home.join(".prism");
    let old_dir = home.join(".ai-dev-studio");

    // Migrate old directory if it exists
    if old_dir.exists() && !new_dir.exists() {
        match std::fs::rename(&old_dir, &new_dir) {
            Ok(()) => log::info!("Migrated app data from {:?} to {:?}", old_dir, new_dir),
            Err(e) => {
                // If rename failed but new_dir now exists, another thread completed migration
                if !new_dir.exists() {
                    return Err(AppError::Path(format!("Migration failed: {}", e)));
                }
                // Safe to continue, migration succeeded elsewhere
                log::info!("App data already migrated to {:?}", new_dir);
            }
        }
    }

    std::fs::create_dir_all(&new_dir)?;
    Ok(new_dir)
}

pub fn sqlite_db_path() -> Result<PathBuf, AppError> {
    Ok(app_data_dir()?.join("index.db"))
}

pub fn tantivy_index_dir() -> Result<PathBuf, AppError> {
    let dir = app_data_dir()?.join("search_index");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Extract project name from the Claude project directory name.
/// E.g., "-Users-lazyman-work-myproject" → "myproject"
pub fn extract_project_name(dir_name: &str) -> String {
    dir_name.rsplit('-').next().unwrap_or(dir_name).to_string()
}

/// Extract full project path from directory name.
/// E.g., "-Users-lazyman-work-myproject" → "/Users/lazyman/work/myproject"
pub fn dir_name_to_project_path(dir_name: &str) -> String {
    dir_name.replace('-', "/")
}

/// Check if a path looks like a Claude session file based on its name.
/// Session files are either extensionless (UUID filenames) or .jsonl files.
/// Does NOT check filesystem existence (safe for watcher callbacks where file may be deleted).
pub fn is_session_file(path: &std::path::Path) -> bool {
    match path.extension() {
        None => true,
        Some(ext) => ext == "jsonl",
    }
}
