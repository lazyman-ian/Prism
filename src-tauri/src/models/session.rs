use serde::{Deserialize, Serialize};

use super::message::{Message, ToolUse};

/// Summary for list views (no full content)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSummary {
    pub id: String,
    pub project_name: String,
    pub project_path: String,
    pub git_branch: Option<String>,
    pub started_at: i64,
    pub ended_at: Option<i64>,
    pub duration_ms: Option<i64>,
    pub message_count: i32,
    pub user_message_count: i32,
    pub tool_use_count: i32,
    pub claude_version: Option<String>,
    pub total_input_tokens: Option<i64>,
    pub total_output_tokens: Option<i64>,
    pub total_cost_usd: Option<f64>,
    pub efficiency_score: Option<f64>,
}

/// Full session detail with messages and tool uses
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub project_name: String,
    pub project_path: String,
    pub git_branch: Option<String>,
    pub started_at: i64,
    pub ended_at: Option<i64>,
    pub duration_ms: Option<i64>,
    pub claude_version: Option<String>,
    pub messages: Vec<Message>,
    pub tool_uses: Vec<ToolUse>,
    pub file_changes: Vec<String>,
}

/// Internal record stored in SQLite (includes indexing metadata)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionRecord {
    pub id: String,
    pub project_path: String,
    pub project_name: String,
    pub git_branch: Option<String>,
    pub started_at: i64,
    pub ended_at: Option<i64>,
    pub duration_ms: Option<i64>,
    pub message_count: i32,
    pub user_message_count: i32,
    pub tool_use_count: i32,
    pub claude_version: Option<String>,
    pub file_size_bytes: i64,
    pub jsonl_path: String,
    pub last_indexed_at: Option<i64>,
    pub total_input_tokens: Option<i64>,
    pub total_output_tokens: Option<i64>,
    pub total_cost_usd: Option<f64>,
    pub efficiency_score: Option<f64>,
}

impl SessionRecord {
    pub fn to_summary(&self) -> SessionSummary {
        SessionSummary {
            id: self.id.clone(),
            project_name: self.project_name.clone(),
            project_path: self.project_path.clone(),
            git_branch: self.git_branch.clone(),
            started_at: self.started_at,
            ended_at: self.ended_at,
            duration_ms: self.duration_ms,
            message_count: self.message_count,
            user_message_count: self.user_message_count,
            tool_use_count: self.tool_use_count,
            claude_version: self.claude_version.clone(),
            total_input_tokens: self.total_input_tokens,
            total_output_tokens: self.total_output_tokens,
            total_cost_usd: self.total_cost_usd,
            efficiency_score: self.efficiency_score,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionQuery {
    pub limit: i64,
    pub cursor: Option<String>,
    pub project: Option<String>,
    pub branch: Option<String>,
    pub date_range: Option<(i64, i64)>,
    pub sort_by: Option<String>,
    pub sort_order: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionList {
    pub sessions: Vec<SessionSummary>,
    pub next_cursor: Option<String>,
    pub total_count: i64,
    pub has_more: bool,
}
