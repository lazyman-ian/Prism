use std::fs;
use std::io::{BufRead, BufReader};

use tauri::State;

use crate::indexer::Indexer;
use crate::models::*;

#[tauri::command]
pub fn get_sessions(
    query: SessionQuery,
    indexer: State<'_, std::sync::Mutex<Indexer>>,
) -> Result<SessionList, String> {
    let idx = indexer.lock().map_err(|e| e.to_string())?;
    idx.store.get_sessions(&query).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_session(
    id: String,
    indexer: State<'_, std::sync::Mutex<Indexer>>,
) -> Result<Session, String> {
    let idx = indexer.lock().map_err(|e| e.to_string())?;
    let record = idx
        .store
        .get_session(&id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("Session not found: {}", id))?;

    let messages = idx
        .store
        .get_session_messages(&id)
        .map_err(|e| e.to_string())?;
    let tool_uses = idx
        .store
        .get_session_tool_uses(&id)
        .map_err(|e| e.to_string())?;
    let file_changes = idx
        .store
        .get_session_file_changes(&id)
        .map_err(|e| e.to_string())?;

    Ok(Session {
        id: record.id,
        project_name: record.project_name,
        project_path: record.project_path,
        git_branch: record.git_branch,
        started_at: record.started_at,
        ended_at: record.ended_at,
        duration_ms: record.duration_ms,
        claude_version: record.claude_version,
        messages,
        tool_uses,
        file_changes,
    })
}

/// Read the full JSONL file for a session and return all entries as JSON.
#[tauri::command]
pub fn get_session_full(
    session_id: String,
    indexer: State<'_, std::sync::Mutex<Indexer>>,
) -> Result<Vec<serde_json::Value>, String> {
    let idx = indexer.lock().map_err(|e| e.to_string())?;
    let session = idx
        .store
        .get_session(&session_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("Session not found: {}", session_id))?;

    let file = fs::File::open(&session.jsonl_path).map_err(|e| e.to_string())?;
    let reader = BufReader::with_capacity(64 * 1024, file);
    let mut entries = Vec::new();

    for line in reader.lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => continue,
        };
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str::<serde_json::Value>(&line) {
            Ok(v) => entries.push(v),
            Err(_) => continue,
        }
    }

    Ok(entries)
}

#[tauri::command]
pub fn get_project_names(
    indexer: State<'_, std::sync::Mutex<Indexer>>,
) -> Result<Vec<String>, String> {
    let idx = indexer.lock().map_err(|e| e.to_string())?;
    idx.store.get_project_names().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn export_session(
    session_id: String,
    format: String,
    indexer: State<'_, std::sync::Mutex<Indexer>>,
) -> Result<String, String> {
    let idx = indexer.lock().map_err(|e| e.to_string())?;
    let session = idx
        .store
        .get_session(&session_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("Session not found: {}", session_id))?;

    let file = fs::File::open(&session.jsonl_path).map_err(|e| e.to_string())?;
    let reader = BufReader::with_capacity(64 * 1024, file);
    let mut entries = Vec::new();

    for line in reader.lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => continue,
        };
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str::<serde_json::Value>(&line) {
            Ok(v) => entries.push(v),
            Err(_) => continue,
        }
    }

    match format.as_str() {
        "markdown" | "md" => Ok(format_as_markdown(&session, &entries)),
        _ => Err(format!("Unsupported export format: {}", format)),
    }
}

fn format_as_markdown(
    session: &crate::models::SessionRecord,
    entries: &[serde_json::Value],
) -> String {
    let mut md = String::with_capacity(entries.len() * 200);

    // Header
    md.push_str(&format!("# Session: {}\n\n", session.project_name));
    md.push_str(&format!("- **Project**: {}\n", session.project_path));
    if let Some(ref branch) = session.git_branch {
        md.push_str(&format!("- **Branch**: {}\n", branch));
    }

    let start_date = chrono::DateTime::from_timestamp_millis(session.started_at)
        .map(|dt| dt.format("%Y-%m-%d %H:%M:%S UTC").to_string())
        .unwrap_or_else(|| session.started_at.to_string());
    md.push_str(&format!("- **Started**: {}\n", start_date));

    if let Some(duration) = session.duration_ms {
        let mins = duration / 60_000;
        let secs = (duration % 60_000) / 1000;
        md.push_str(&format!("- **Duration**: {}m {}s\n", mins, secs));
    }
    if let Some(ref ver) = session.claude_version {
        md.push_str(&format!("- **Claude Version**: {}\n", ver));
    }
    md.push_str(&format!("- **Messages**: {}\n", session.message_count));
    md.push_str(&format!("- **Tool Uses**: {}\n", session.tool_use_count));
    md.push_str("\n---\n\n");

    for entry in entries {
        let entry_type = entry.get("type").and_then(|v| v.as_str()).unwrap_or("");
        match entry_type {
            "user" => {
                md.push_str("## User\n\n");
                if let Some(content) = extract_full_content(entry) {
                    md.push_str(&content);
                    md.push_str("\n\n");
                }
            }
            "assistant" => {
                let message = match entry.get("message") {
                    Some(m) => m,
                    None => continue,
                };
                let content = match message.get("content") {
                    Some(c) => c,
                    None => continue,
                };

                if let Some(arr) = content.as_array() {
                    for item in arr {
                        let item_type = item.get("type").and_then(|v| v.as_str()).unwrap_or("");
                        match item_type {
                            "text" => {
                                md.push_str("## Assistant\n\n");
                                if let Some(text) = item.get("text").and_then(|v| v.as_str()) {
                                    md.push_str(text);
                                    md.push_str("\n\n");
                                }
                            }
                            "tool_use" => {
                                let name = item
                                    .get("name")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("unknown");
                                md.push_str(&format!("### Tool: {}\n\n", name));
                                if let Some(input) = item.get("input") {
                                    md.push_str("```json\n");
                                    if let Ok(pretty) = serde_json::to_string_pretty(input) {
                                        md.push_str(&pretty);
                                    }
                                    md.push_str("\n```\n\n");
                                }
                            }
                            "tool_result" => {
                                md.push_str("### Tool Result\n\n");
                                if let Some(content_val) = item.get("content") {
                                    if let Some(s) = content_val.as_str() {
                                        md.push_str("```\n");
                                        md.push_str(s);
                                        md.push_str("\n```\n\n");
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            _ => {}
        }
    }

    md
}

fn extract_full_content(entry: &serde_json::Value) -> Option<String> {
    let message = entry.get("message")?;
    let content = message.get("content")?;
    if let Some(s) = content.as_str() {
        return Some(s.to_string());
    }
    if let Some(arr) = content.as_array() {
        let mut parts = Vec::new();
        for item in arr {
            if item.get("type").and_then(|v| v.as_str()) == Some("text") {
                if let Some(text) = item.get("text").and_then(|v| v.as_str()) {
                    parts.push(text.to_string());
                }
            }
        }
        if !parts.is_empty() {
            return Some(parts.join("\n"));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::SessionRecord;

    fn test_session() -> SessionRecord {
        SessionRecord {
            id: "test-123".to_string(),
            project_path: "/Users/test/my-project".to_string(),
            project_name: "my-project".to_string(),
            git_branch: Some("main".to_string()),
            started_at: 1738886400000, // 2025-02-07T00:00:00Z
            ended_at: Some(1738890000000),
            duration_ms: Some(3600000),
            message_count: 5,
            user_message_count: 2,
            tool_use_count: 1,
            claude_version: Some("claude-sonnet-4-5".to_string()),
            file_size_bytes: 1024,
            jsonl_path: "/tmp/test.jsonl".to_string(),
            last_indexed_at: None,
            total_input_tokens: None,
            total_output_tokens: None,
            total_cost_usd: None,
            efficiency_score: None,
        }
    }

    #[test]
    fn test_export_markdown_header() {
        let session = test_session();
        let entries: Vec<serde_json::Value> = vec![];
        let md = format_as_markdown(&session, &entries);

        assert!(md.contains("# Session: my-project"));
        assert!(md.contains("**Project**: /Users/test/my-project"));
        assert!(md.contains("**Branch**: main"));
        assert!(md.contains("**Duration**: 60m 0s"));
        assert!(md.contains("**Claude Version**: claude-sonnet-4-5"));
        assert!(md.contains("**Messages**: 5"));
        assert!(md.contains("**Tool Uses**: 1"));
    }

    #[test]
    fn test_export_markdown_conversation() {
        let session = test_session();
        let entries: Vec<serde_json::Value> = vec![
            serde_json::json!({
                "type": "user",
                "message": { "role": "user", "content": "Hello Claude" }
            }),
            serde_json::json!({
                "type": "assistant",
                "message": {
                    "role": "assistant",
                    "content": [{ "type": "text", "text": "Hi! How can I help?" }]
                }
            }),
            serde_json::json!({
                "type": "assistant",
                "message": {
                    "role": "assistant",
                    "content": [{
                        "type": "tool_use",
                        "name": "Read",
                        "input": { "file_path": "/tmp/test.txt" }
                    }]
                }
            }),
        ];
        let md = format_as_markdown(&session, &entries);

        assert!(md.contains("## User\n\nHello Claude"));
        assert!(md.contains("## Assistant\n\nHi! How can I help?"));
        assert!(md.contains("### Tool: Read"));
        assert!(md.contains("\"file_path\": \"/tmp/test.txt\""));
    }

    #[test]
    fn test_extract_full_content_string() {
        let entry = serde_json::json!({
            "message": { "content": "plain text content" }
        });
        assert_eq!(
            extract_full_content(&entry),
            Some("plain text content".to_string())
        );
    }

    #[test]
    fn test_extract_full_content_array() {
        let entry = serde_json::json!({
            "message": {
                "content": [
                    { "type": "text", "text": "part 1" },
                    { "type": "text", "text": "part 2" }
                ]
            }
        });
        assert_eq!(
            extract_full_content(&entry),
            Some("part 1\npart 2".to_string())
        );
    }
}
