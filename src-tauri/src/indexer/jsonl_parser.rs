use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use chrono::DateTime;
use log::warn;
use serde_json::Value;

use crate::models::{AppError, Message, SessionRecord, TokenUsage, ToolUse};
use crate::utils::paths::{dir_name_to_project_path, extract_project_name};

pub struct ParsedSession {
    pub session: SessionRecord,
    pub messages: Vec<Message>,
    pub tool_uses: Vec<ToolUse>,
    pub token_usages: Vec<TokenUsage>,
    pub text_content: String,
    pub file_changes: Vec<String>,
}

pub fn parse_jsonl_file(path: &Path) -> Result<ParsedSession, AppError> {
    let file = File::open(path)?;
    let file_size = file.metadata()?.len() as i64;
    let reader = BufReader::with_capacity(64 * 1024, file);

    let mut session_id = String::new();
    let mut project_path = String::new();
    let mut project_name = String::new();
    let mut git_branch: Option<String> = None;
    let mut claude_version: Option<String> = None;
    let mut first_timestamp: Option<i64> = None;
    let mut last_timestamp: Option<i64> = None;
    let mut messages = Vec::new();
    let mut tool_uses = Vec::new();
    let mut user_message_count = 0i32;
    let mut message_count = 0i32;
    let mut tool_use_count = 0i32;
    let mut text_parts: Vec<String> = Vec::new();
    let mut file_changes: Vec<String> = Vec::new();
    let mut token_usages: Vec<TokenUsage> = Vec::new();
    let mut msg_index = 0i32;

    for line_result in reader.lines() {
        let line = match line_result {
            Ok(l) => l,
            Err(_) => continue,
        };

        if line.trim().is_empty() {
            continue;
        }

        let entry: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(_) => continue,
        };

        // Extract session metadata from first entry
        if session_id.is_empty() {
            if let Some(sid) = entry.get("sessionId").and_then(|v| v.as_str()) {
                session_id = sid.to_string();
            }
            if let Some(cwd) = entry.get("cwd").and_then(|v| v.as_str()) {
                project_path = cwd.to_string();
                project_name = Path::new(cwd)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| cwd.to_string());
            }
            if let Some(branch) = entry.get("gitBranch").and_then(|v| v.as_str()) {
                git_branch = Some(branch.to_string());
            }
            if let Some(ver) = entry.get("version").and_then(|v| v.as_str()) {
                claude_version = Some(ver.to_string());
            }
        }

        let ts = parse_timestamp(&entry);
        let ts_val = match ts {
            Some(t) => {
                if first_timestamp.is_none() || t < first_timestamp.unwrap_or(i64::MAX) {
                    first_timestamp = Some(t);
                }
                if last_timestamp.is_none() || t > last_timestamp.unwrap_or(0) {
                    last_timestamp = Some(t);
                }
                t
            }
            None => {
                if entry
                    .get("type")
                    .and_then(|v| v.as_str())
                    .is_some_and(|t| t == "user" || t == "assistant")
                {
                    warn!(
                        "Missing/invalid timestamp in {} entry (session: {})",
                        entry
                            .get("type")
                            .and_then(|v| v.as_str())
                            .unwrap_or("unknown"),
                        &session_id
                    );
                }
                0
            }
        };

        let entry_type = entry.get("type").and_then(|v| v.as_str()).unwrap_or("");
        match entry_type {
            "user" => {
                user_message_count += 1;
                message_count += 1;
                let uuid = entry
                    .get("uuid")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let parent = entry
                    .get("parentUuid")
                    .and_then(|v| v.as_str())
                    .map(String::from);
                let preview = extract_user_content_preview(&entry);
                if let Some(ref p) = preview {
                    text_parts.push(p.clone());
                }
                messages.push(Message {
                    id: uuid,
                    session_id: session_id.clone(),
                    parent_id: parent,
                    message_type: "user".to_string(),
                    timestamp: ts_val,
                    content: preview,
                    tool_name: None,
                });
            }
            "assistant" => {
                message_count += 1;
                let uuid = entry
                    .get("uuid")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let parent = entry
                    .get("parentUuid")
                    .and_then(|v| v.as_str())
                    .map(String::from);
                let (preview, tool_name, is_tool_use) = extract_assistant_content(&entry);
                if let Some(ref p) = preview {
                    text_parts.push(p.clone());
                }
                if is_tool_use {
                    tool_use_count += 1;
                    if let Some(ref tn) = tool_name {
                        if matches!(tn.as_str(), "Write" | "Edit") {
                            if let Some(fp) = extract_file_path_from_tool(&entry) {
                                if !file_changes.contains(&fp) {
                                    file_changes.push(fp);
                                }
                            }
                        }
                        tool_uses.push(ToolUse {
                            id: 0,
                            session_id: session_id.clone(),
                            tool_name: tn.clone(),
                            timestamp: ts_val,
                            duration_ms: None,
                            input_preview: preview.clone(),
                            success: None,
                        });
                    }
                }
                messages.push(Message {
                    id: uuid,
                    session_id: session_id.clone(),
                    parent_id: parent,
                    message_type: if is_tool_use {
                        "tool_use".to_string()
                    } else {
                        "assistant".to_string()
                    },
                    timestamp: ts_val,
                    content: preview,
                    tool_name,
                });

                if let Some(tu) = extract_token_usage(&entry, &session_id, msg_index, ts_val) {
                    token_usages.push(tu);
                }
                msg_index += 1;
            }
            _ => {}
        }
    }

    // If session_id wasn't found in file, derive from filename
    if session_id.is_empty() {
        session_id = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
    }

    // If project info wasn't found, derive from path
    if project_path.is_empty() {
        if let Some(parent) = path.parent() {
            let dir_name = parent
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            project_path = dir_name_to_project_path(&dir_name);
            project_name = extract_project_name(&dir_name);
        }
    }

    let started_at = first_timestamp.unwrap_or(0);
    let ended_at = last_timestamp;
    let duration_ms = match (first_timestamp, last_timestamp) {
        (Some(s), Some(e)) => Some(e - s),
        _ => None,
    };

    let session = SessionRecord {
        id: session_id,
        project_path,
        project_name,
        git_branch,
        started_at,
        ended_at,
        duration_ms,
        message_count,
        user_message_count,
        tool_use_count,
        claude_version,
        file_size_bytes: file_size,
        jsonl_path: path.to_string_lossy().to_string(),
        last_indexed_at: Some(chrono::Utc::now().timestamp_millis()),
        total_input_tokens: None,
        total_output_tokens: None,
        total_cost_usd: None,
        efficiency_score: None,
    };

    let text_content = text_parts.join("\n");

    Ok(ParsedSession {
        session,
        messages,
        tool_uses,
        token_usages,
        text_content,
        file_changes,
    })
}

fn parse_timestamp(entry: &Value) -> Option<i64> {
    entry.get("timestamp").and_then(|v| {
        if let Some(s) = v.as_str() {
            DateTime::parse_from_rfc3339(s)
                .ok()
                .map(|dt| dt.timestamp_millis())
        } else {
            v.as_i64()
        }
    })
}

fn extract_user_content_preview(entry: &Value) -> Option<String> {
    let message = entry.get("message")?;
    let content = message.get("content")?;
    if let Some(s) = content.as_str() {
        return Some(truncate(s, 200));
    }
    if let Some(arr) = content.as_array() {
        for item in arr {
            if item.get("type").and_then(|v| v.as_str()) == Some("text") {
                if let Some(text) = item.get("text").and_then(|v| v.as_str()) {
                    return Some(truncate(text, 200));
                }
            }
        }
    }
    None
}

fn extract_assistant_content(entry: &Value) -> (Option<String>, Option<String>, bool) {
    let message = match entry.get("message") {
        Some(m) => m,
        None => return (None, None, false),
    };
    let content = match message.get("content") {
        Some(c) => c,
        None => return (None, None, false),
    };

    if let Some(arr) = content.as_array() {
        for item in arr {
            let item_type = item.get("type").and_then(|v| v.as_str()).unwrap_or("");
            match item_type {
                "text" => {
                    let text = item.get("text").and_then(|v| v.as_str()).unwrap_or("");
                    return (Some(truncate(text, 200)), None, false);
                }
                "tool_use" => {
                    let name = item
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("unknown")
                        .to_string();
                    let input = item.get("input").map(|v| truncate(&v.to_string(), 200));
                    return (input, Some(name), true);
                }
                _ => {}
            }
        }
    }

    (None, None, false)
}

fn truncate(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        let mut end = max_len;
        while !s.is_char_boundary(end) && end > 0 {
            end -= 1;
        }
        format!("{}...", &s[..end])
    }
}

fn extract_file_path_from_tool(entry: &Value) -> Option<String> {
    let message = entry.get("message")?;
    let content = message.get("content")?;
    let arr = content.as_array()?;
    for item in arr {
        if item.get("type").and_then(|v| v.as_str()) == Some("tool_use") {
            let input = item.get("input")?;
            // Write/Edit both use file_path
            if let Some(fp) = input.get("file_path").and_then(|v| v.as_str()) {
                return Some(fp.to_string());
            }
        }
    }
    None
}

fn extract_token_usage(
    entry: &Value,
    session_id: &str,
    msg_index: i32,
    timestamp: i64,
) -> Option<TokenUsage> {
    let message = entry.get("message")?;
    let usage = message.get("usage")?;
    let model = message
        .get("model")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown")
        .to_string();

    Some(TokenUsage {
        id: 0,
        session_id: session_id.to_string(),
        message_index: msg_index,
        model,
        input_tokens: usage
            .get("input_tokens")
            .and_then(|v| v.as_i64())
            .unwrap_or(0),
        output_tokens: usage
            .get("output_tokens")
            .and_then(|v| v.as_i64())
            .unwrap_or(0),
        cache_creation_tokens: usage
            .get("cache_creation_input_tokens")
            .and_then(|v| v.as_i64())
            .unwrap_or(0),
        cache_read_tokens: usage
            .get("cache_read_input_tokens")
            .and_then(|v| v.as_i64())
            .unwrap_or(0),
        cost_usd: 0.0,
        timestamp,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    fn make_jsonl_entry(entry_type: &str, session_id: &str, timestamp: &str) -> String {
        match entry_type {
            "user" => format!(
                r#"{{"type":"user","sessionId":"{}","cwd":"/Users/test/project","version":"2.1.34","gitBranch":"main","timestamp":"{}","uuid":"u1","parentUuid":null,"message":{{"role":"user","content":"Hello Claude"}}}}"#,
                session_id, timestamp
            ),
            "assistant" => format!(
                r#"{{"type":"assistant","sessionId":"{}","timestamp":"{}","uuid":"a1","parentUuid":"u1","message":{{"role":"assistant","content":[{{"type":"text","text":"Hi there!"}}],"model":"claude-sonnet-4-5-20250929"}}}}"#,
                session_id, timestamp
            ),
            "tool_use" => format!(
                r#"{{"type":"assistant","sessionId":"{}","timestamp":"{}","uuid":"t1","parentUuid":"a1","message":{{"role":"assistant","content":[{{"type":"tool_use","id":"tool1","name":"Read","input":{{"file_path":"/tmp/test.txt"}}}}]}}}}"#,
                session_id, timestamp
            ),
            _ => String::new(),
        }
    }

    #[test]
    fn test_parse_basic_session() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(
            file,
            "{}",
            make_jsonl_entry("user", "test-session-1", "2026-02-07T10:00:00.000Z")
        )
        .unwrap();
        writeln!(
            file,
            "{}",
            make_jsonl_entry("assistant", "test-session-1", "2026-02-07T10:00:01.000Z")
        )
        .unwrap();
        writeln!(
            file,
            "{}",
            make_jsonl_entry("tool_use", "test-session-1", "2026-02-07T10:00:02.000Z")
        )
        .unwrap();

        let result = parse_jsonl_file(file.path()).unwrap();

        assert_eq!(result.session.id, "test-session-1");
        assert_eq!(result.session.project_name, "project");
        assert_eq!(result.session.user_message_count, 1);
        assert_eq!(result.session.message_count, 3);
        assert_eq!(result.session.tool_use_count, 1);
        assert!(result.session.duration_ms.unwrap() > 0);
        assert_eq!(result.messages.len(), 3);
        assert_eq!(result.tool_uses.len(), 1);
        assert_eq!(result.tool_uses[0].tool_name, "Read");
    }

    #[test]
    fn test_parse_empty_file() {
        let file = NamedTempFile::new().unwrap();
        let result = parse_jsonl_file(file.path()).unwrap();
        assert_eq!(result.session.message_count, 0);
        assert!(result.messages.is_empty());
    }

    #[test]
    fn test_parse_corrupted_lines() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, "not json at all").unwrap();
        writeln!(file, "{{broken json").unwrap();
        writeln!(
            file,
            "{}",
            make_jsonl_entry("user", "s1", "2026-02-07T10:00:00.000Z")
        )
        .unwrap();

        let result = parse_jsonl_file(file.path()).unwrap();
        assert_eq!(result.session.message_count, 1);
    }

    #[test]
    fn test_truncate_utf8_safe() {
        let s = "Hello 你好世界";
        let result = truncate(s, 8);
        assert!(result.len() <= 11); // 8 + "..."
        assert!(result.ends_with("..."));
    }

    #[test]
    fn test_parse_unicode_content() {
        let mut file = NamedTempFile::new().unwrap();
        // Chinese
        writeln!(
            file,
            r#"{{"type":"user","sessionId":"s1","timestamp":"2026-02-07T10:00:00.000Z","uuid":"u1","message":{{"role":"user","content":"你好世界 Chinese test"}}}}"#
        )
        .unwrap();
        // Japanese
        writeln!(
            file,
            r#"{{"type":"user","sessionId":"s1","timestamp":"2026-02-07T10:00:01.000Z","uuid":"u2","message":{{"role":"user","content":"日本語テスト Japanese test"}}}}"#
        )
        .unwrap();
        // Emoji
        writeln!(
            file,
            r#"{{"type":"user","sessionId":"s1","timestamp":"2026-02-07T10:00:02.000Z","uuid":"u3","message":{{"role":"user","content":"🚀 🎉 Emoji test"}}}}"#
        )
        .unwrap();
        // RTL (Arabic)
        writeln!(
            file,
            r#"{{"type":"user","sessionId":"s1","timestamp":"2026-02-07T10:00:03.000Z","uuid":"u4","message":{{"role":"user","content":"مرحبا RTL test"}}}}"#
        )
        .unwrap();

        let result = parse_jsonl_file(file.path()).unwrap();
        assert_eq!(result.messages.len(), 4);
        assert!(result.messages[0]
            .content
            .as_ref()
            .unwrap()
            .contains("你好世界"));
        assert!(result.messages[1]
            .content
            .as_ref()
            .unwrap()
            .contains("日本語"));
        assert!(result.messages[2].content.as_ref().unwrap().contains("🚀"));
        assert!(result.messages[3]
            .content
            .as_ref()
            .unwrap()
            .contains("مرحبا"));
    }

    #[test]
    fn test_parse_large_message() {
        let mut file = NamedTempFile::new().unwrap();
        let large_content = "x".repeat(1_500_000);
        writeln!(
            file,
            r#"{{"type":"user","sessionId":"s1","timestamp":"2026-02-07T10:00:00.000Z","uuid":"u1","message":{{"role":"user","content":"{}"}}}}"#,
            large_content
        )
        .unwrap();

        let result = parse_jsonl_file(file.path()).unwrap();
        assert_eq!(result.messages.len(), 1);
        // Content is truncated to 200 chars + "..."
        assert!(result.messages[0].content.as_ref().unwrap().len() <= 203);
    }

    #[test]
    fn test_parse_missing_required_fields() {
        let mut file = NamedTempFile::new().unwrap();
        // Entry with type but no message content (still counted)
        writeln!(file, r#"{{"type":"user","sessionId":"s1","timestamp":"2026-02-07T10:00:00.000Z","uuid":"u1"}}"#).unwrap();
        // Valid entry with content
        writeln!(
            file,
            "{}",
            make_jsonl_entry("user", "s1", "2026-02-07T10:00:01.000Z")
        )
        .unwrap();

        let result = parse_jsonl_file(file.path()).unwrap();
        // Parser counts both (one has None content, one has Some(content))
        assert_eq!(result.session.message_count, 2);
        assert_eq!(result.messages.len(), 2);
        assert!(result.messages[0].content.is_none());
        assert!(result.messages[1].content.is_some());
    }

    #[test]
    fn test_parse_malformed_timestamp() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(
            file,
            r#"{{"type":"user","sessionId":"s1","timestamp":"not-a-date","uuid":"u1","message":{{"role":"user","content":"test"}}}}"#
        )
        .unwrap();

        let result = parse_jsonl_file(file.path()).unwrap();
        // Should handle gracefully with timestamp = 0
        assert_eq!(result.messages.len(), 1);
        assert_eq!(result.messages[0].timestamp, 0);
    }

    #[test]
    fn test_parse_truncated_file() {
        let mut file = NamedTempFile::new().unwrap();
        // Write valid entry
        writeln!(
            file,
            "{}",
            make_jsonl_entry("user", "s1", "2026-02-07T10:00:00.000Z")
        )
        .unwrap();
        // Write incomplete JSON (simulating interrupted write)
        write!(file, r#"{{"type":"user","content":"incomplete"#).unwrap();

        let result = parse_jsonl_file(file.path()).unwrap();
        // Should parse valid entry, skip incomplete line
        assert_eq!(result.session.message_count, 1);
    }

    #[test]
    fn test_parse_special_characters() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(
            file,
            r#"{{"type":"user","sessionId":"s1","timestamp":"2026-02-07T10:00:00.000Z","uuid":"u1","message":{{"role":"user","content":"Quote: \"test\" Newline: \n Backslash: \\"}}}}"#
        )
        .unwrap();

        let result = parse_jsonl_file(file.path()).unwrap();
        assert_eq!(result.messages.len(), 1);
        let content = result.messages[0].content.as_ref().unwrap();
        assert!(content.contains("Quote:"));
        assert!(content.contains("Newline:"));
        assert!(content.contains("Backslash:"));
    }

    #[test]
    fn test_parse_performance_small_file() {
        use std::time::Instant;

        let mut file = NamedTempFile::new().unwrap();
        // Create 100 lines of JSONL
        for i in 0..100 {
            writeln!(
                file,
                "{}",
                make_jsonl_entry(
                    "user",
                    "s1",
                    &format!("2026-02-07T10:00:{:02}.000Z", i % 60)
                )
            )
            .unwrap();
        }

        let start = Instant::now();
        let result = parse_jsonl_file(file.path()).unwrap();
        let elapsed = start.elapsed();

        assert_eq!(result.session.message_count, 100);
        // Should parse 100 lines in < 10ms
        assert!(
            elapsed.as_millis() < 10,
            "Parsing took {}ms, expected <10ms",
            elapsed.as_millis()
        );
    }

    #[test]
    fn test_parse_session_metadata_extraction() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(
            file,
            r#"{{"type":"user","sessionId":"test-123","cwd":"/Users/test/myproject","version":"2.1.34","gitBranch":"feature/xyz","timestamp":"2026-02-07T10:00:00.000Z","uuid":"u1","message":{{"role":"user","content":"test"}}}}"#
        )
        .unwrap();

        let result = parse_jsonl_file(file.path()).unwrap();
        assert_eq!(result.session.id, "test-123");
        assert_eq!(result.session.project_path, "/Users/test/myproject");
        assert_eq!(result.session.project_name, "myproject");
        assert_eq!(result.session.git_branch.as_deref(), Some("feature/xyz"));
        assert_eq!(result.session.claude_version.as_deref(), Some("2.1.34"));
    }

    #[test]
    fn test_parse_file_changes_tracking() {
        let mut file = NamedTempFile::new().unwrap();
        // Write tool use
        writeln!(
            file,
            r#"{{"type":"assistant","sessionId":"s1","timestamp":"2026-02-07T10:00:00.000Z","uuid":"t1","message":{{"role":"assistant","content":[{{"type":"tool_use","id":"tool1","name":"Write","input":{{"file_path":"/tmp/test1.txt"}}}}]}}}}"#
        )
        .unwrap();
        // Edit tool use
        writeln!(
            file,
            r#"{{"type":"assistant","sessionId":"s1","timestamp":"2026-02-07T10:00:01.000Z","uuid":"t2","message":{{"role":"assistant","content":[{{"type":"tool_use","id":"tool2","name":"Edit","input":{{"file_path":"/tmp/test2.txt"}}}}]}}}}"#
        )
        .unwrap();
        // Non-file tool (should not be tracked)
        writeln!(
            file,
            r#"{{"type":"assistant","sessionId":"s1","timestamp":"2026-02-07T10:00:02.000Z","uuid":"t3","message":{{"role":"assistant","content":[{{"type":"tool_use","id":"tool3","name":"Bash","input":{{"command":"ls"}}}}]}}}}"#
        )
        .unwrap();

        let result = parse_jsonl_file(file.path()).unwrap();
        assert_eq!(result.file_changes.len(), 2);
        assert!(result.file_changes.contains(&"/tmp/test1.txt".to_string()));
        assert!(result.file_changes.contains(&"/tmp/test2.txt".to_string()));
    }

    #[test]
    fn test_parse_concurrent_access() {
        use std::sync::Arc;
        use std::thread;

        let mut file = NamedTempFile::new().unwrap();
        for i in 0..50 {
            writeln!(
                file,
                "{}",
                make_jsonl_entry(
                    "user",
                    "s1",
                    &format!("2026-02-07T10:00:{:02}.000Z", i % 60)
                )
            )
            .unwrap();
        }

        let path = Arc::new(file.path().to_path_buf());
        let mut handles = vec![];

        // Spawn 3 threads reading the same file
        for _ in 0..3 {
            let path_clone = Arc::clone(&path);
            let handle = thread::spawn(move || {
                let result = parse_jsonl_file(&path_clone).unwrap();
                assert_eq!(result.session.message_count, 50);
            });
            handles.push(handle);
        }

        // Wait for all threads to complete
        for handle in handles {
            handle.join().unwrap();
        }
    }

    #[test]
    fn test_parse_token_usage() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, r#"{{"type":"user","sessionId":"s1","cwd":"/test/proj","timestamp":"2026-02-07T10:00:00.000Z","uuid":"u1","message":{{"role":"user","content":"test"}}}}"#).unwrap();
        writeln!(file, r#"{{"type":"assistant","sessionId":"s1","timestamp":"2026-02-07T10:00:01.000Z","uuid":"a1","parentUuid":"u1","message":{{"role":"assistant","model":"claude-sonnet-4-5-20250929","content":[{{"type":"text","text":"response"}}],"usage":{{"input_tokens":100,"cache_creation_input_tokens":500,"cache_read_input_tokens":200,"output_tokens":50}}}}}}"#).unwrap();

        let result = parse_jsonl_file(file.path()).unwrap();
        assert_eq!(result.token_usages.len(), 1);
        let tu = &result.token_usages[0];
        assert_eq!(tu.model, "claude-sonnet-4-5-20250929");
        assert_eq!(tu.input_tokens, 100);
        assert_eq!(tu.output_tokens, 50);
        assert_eq!(tu.cache_creation_tokens, 500);
        assert_eq!(tu.cache_read_tokens, 200);
        assert_eq!(tu.message_index, 0);
    }

    #[test]
    fn test_parse_no_usage_field() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(
            file,
            "{}",
            make_jsonl_entry("assistant", "s1", "2026-02-07T10:00:00.000Z")
        )
        .unwrap();

        let result = parse_jsonl_file(file.path()).unwrap();
        assert_eq!(result.token_usages.len(), 0);
    }
}
