use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Implementation plan from Claude Code
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    pub id: String,
    pub title: String,
    pub status: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub content: String,
    pub file_path: String,
}

/// Get all plans from plans directory
///
/// Searches for markdown files in:
/// - `~/.claude/plans/`
///
/// Extracts title from first `#` heading in the markdown file.
#[tauri::command]
pub fn get_plans() -> Result<Vec<Plan>, String> {
    let home_dir = dirs::home_dir().ok_or("Failed to get home directory")?;
    let plans_dir = home_dir.join(".claude/plans");

    if !plans_dir.exists() {
        return Ok(Vec::new());
    }

    let mut plans = Vec::new();

    let entries =
        fs::read_dir(&plans_dir).map_err(|e| format!("Failed to read plans directory: {}", e))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("Failed to read directory entry: {}", e))?;
        let path = entry.path();

        if path.extension().and_then(|s| s.to_str()) == Some("md") {
            match load_plan(&path) {
                Ok(plan) => plans.push(plan),
                Err(e) => {
                    eprintln!("Failed to load plan from {:?}: {}", path, e);
                    continue;
                }
            }
        }
    }

    // Sort by created_at (most recent first)
    plans.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    Ok(plans)
}

fn load_plan(path: &PathBuf) -> Result<Plan, String> {
    let content =
        fs::read_to_string(path).map_err(|e| format!("Failed to read plan file: {}", e))?;

    let metadata =
        fs::metadata(path).map_err(|e| format!("Failed to read file metadata: {}", e))?;

    let created_at = metadata
        .created()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);

    let updated_at = metadata
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);

    // Extract title from first # heading
    let title = extract_title(&content);

    // Generate ID from filename (without extension)
    let id = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown")
        .to_string();

    // Infer status from content
    let status = infer_status(&content);

    Ok(Plan {
        id,
        title,
        status,
        created_at,
        updated_at,
        content,
        file_path: path.to_string_lossy().to_string(),
    })
}

fn extract_title(content: &str) -> String {
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(stripped) = trimmed.strip_prefix("# ") {
            return stripped.trim().to_string();
        }
    }

    "Untitled Plan".to_string()
}

fn infer_status(content: &str) -> String {
    let content_lower = content.to_lowercase();

    if content_lower.contains("completed") || content_lower.contains("done") {
        "completed".to_string()
    } else if content_lower.contains("in progress") || content_lower.contains("implementing") {
        "in_progress".to_string()
    } else if content_lower.contains("approved") {
        "approved".to_string()
    } else {
        "draft".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_title() {
        let content = "# Test Plan\n\nSome content here";
        assert_eq!(extract_title(content), "Test Plan");

        let content2 = "## Not This\n# Actual Title\n## Also Not This";
        assert_eq!(extract_title(content2), "Actual Title");

        let content3 = "No title here";
        assert_eq!(extract_title(content3), "Untitled Plan");
    }

    #[test]
    fn test_infer_status() {
        assert_eq!(infer_status("This is completed"), "completed");
        assert_eq!(infer_status("Work in progress"), "in_progress");
        assert_eq!(infer_status("Plan approved"), "approved");
        assert_eq!(infer_status("Just a draft"), "draft");
    }
}
