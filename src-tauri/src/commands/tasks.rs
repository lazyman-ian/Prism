use std::fs;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};

/// Task from Claude Code Task Management
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub subject: String,
    pub description: String,
    #[serde(rename = "activeForm")]
    pub active_form: Option<String>,
    pub owner: Option<String>,
    pub status: String,
    pub blocks: Vec<String>,
    #[serde(rename = "blockedBy")]
    pub blocked_by: Vec<String>,
    #[serde(rename = "createdAt")]
    pub created_at: Option<i64>,
    #[serde(rename = "updatedAt")]
    pub updated_at: Option<i64>,
}

/// Get all tasks from team task directories
///
/// Searches for task JSON files in:
/// - `~/.claude/tasks/[team-name]/`
/// - Falls back to current project's team if exists
#[tauri::command]
pub fn get_tasks(team_name: Option<String>) -> Result<Vec<Task>, String> {
    let home_dir = dirs::home_dir().ok_or("Failed to get home directory")?;
    let tasks_base = home_dir.join(".claude/tasks");

    let team_dir = if let Some(name) = team_name {
        tasks_base.join(name)
    } else {
        // Default to first found team directory
        find_first_team_dir(&tasks_base)?
    };

    if !team_dir.exists() {
        return Ok(Vec::new());
    }

    let mut tasks = Vec::new();

    let entries = fs::read_dir(&team_dir)
        .map_err(|e| format!("Failed to read tasks directory: {}", e))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("Failed to read directory entry: {}", e))?;
        let path = entry.path();

        if path.extension().and_then(|s| s.to_str()) == Some("json") {
            match load_task(&path) {
                Ok(task) => tasks.push(task),
                Err(e) => {
                    eprintln!("Failed to load task from {:?}: {}", path, e);
                    continue;
                }
            }
        }
    }

    // Sort by ID (numeric)
    tasks.sort_by(|a, b| {
        let a_id: u32 = a.id.parse().unwrap_or(0);
        let b_id: u32 = b.id.parse().unwrap_or(0);
        a_id.cmp(&b_id)
    });

    Ok(tasks)
}

fn load_task(path: &PathBuf) -> Result<Task, String> {
    let content = fs::read_to_string(path)
        .map_err(|e| format!("Failed to read task file: {}", e))?;

    serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse task JSON: {}", e))
}

fn find_first_team_dir(tasks_base: &PathBuf) -> Result<PathBuf, String> {
    if !tasks_base.exists() {
        return Err("Tasks directory does not exist".to_string());
    }

    let entries = fs::read_dir(tasks_base)
        .map_err(|e| format!("Failed to read tasks directory: {}", e))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("Failed to read directory entry: {}", e))?;
        let path = entry.path();

        if path.is_dir() {
            return Ok(path);
        }
    }

    Err("No team directories found".to_string())
}

/// Update task status
///
/// Updates the status field of a task JSON file in ~/.claude/tasks/[team]/task-[id].json
#[tauri::command]
pub fn update_task_status(
    task_id: String,
    status: String,
    team_name: Option<String>,
) -> Result<(), String> {
    let home_dir = dirs::home_dir().ok_or("Failed to get home directory")?;
    let tasks_base = home_dir.join(".claude/tasks");

    let team_dir = if let Some(name) = team_name {
        tasks_base.join(name)
    } else {
        find_first_team_dir(&tasks_base)?
    };

    if !team_dir.exists() {
        return Err(format!("Team directory does not exist: {:?}", team_dir));
    }

    // Find task file
    let task_file = team_dir.join(format!("task-{}.json", task_id));

    if !task_file.exists() {
        return Err(format!("Task file not found: {:?}", task_file));
    }

    // Read current task
    let mut task = load_task(&task_file)?;

    // Update status and timestamp
    task.status = status;
    task.updated_at = Some(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64
    );

    // Write back
    let json = serde_json::to_string_pretty(&task)
        .map_err(|e| format!("Failed to serialize task: {}", e))?;

    fs::write(&task_file, json)
        .map_err(|e| format!("Failed to write task file: {}", e))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_json_parsing() {
        let json = r#"{
            "id": "1",
            "subject": "Test Task",
            "description": "Test description",
            "activeForm": "Testing",
            "owner": "test-agent",
            "status": "in_progress",
            "blocks": ["2"],
            "blockedBy": [],
            "createdAt": 1704672000000,
            "updatedAt": 1704675600000
        }"#;

        let task: Task = serde_json::from_str(json).unwrap();
        assert_eq!(task.id, "1");
        assert_eq!(task.subject, "Test Task");
        assert_eq!(task.status, "in_progress");
        assert_eq!(task.blocks, vec!["2"]);
    }
}
