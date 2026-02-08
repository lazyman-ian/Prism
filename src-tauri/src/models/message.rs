use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub session_id: String,
    pub parent_id: Option<String>,
    #[serde(rename = "type")]
    pub message_type: String,
    pub timestamp: i64,
    pub content: Option<String>,
    pub tool_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolUse {
    pub id: i64,
    pub session_id: String,
    pub tool_name: String,
    pub timestamp: i64,
    pub duration_ms: Option<i64>,
    pub input_preview: Option<String>,
    pub success: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: i64,
    pub display: String,
    pub project: Option<String>,
    pub session_id: Option<String>,
    pub timestamp: i64,
}
