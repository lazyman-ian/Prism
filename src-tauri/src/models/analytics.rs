use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Analytics {
    pub total_sessions: i64,
    pub total_duration_ms: i64,
    pub total_messages: i64,
    pub total_tool_uses: i64,
    pub avg_session_duration_ms: i64,
    pub by_project: HashMap<String, ProjectStats>,
    pub by_tool: HashMap<String, ToolStats>,
    pub by_date: Vec<DailyStats>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyStats {
    pub date: String,
    pub session_count: i64,
    pub total_duration_ms: i64,
    pub message_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolStats {
    pub tool_name: String,
    pub use_count: i64,
    pub avg_duration_ms: i64,
    pub success_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectStats {
    pub project_name: String,
    pub session_count: i64,
    pub total_duration_ms: i64,
    pub last_activity: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchQuery {
    pub query: String,
    pub limit: Option<usize>,
    pub project: Option<String>,
    pub date_range: Option<(i64, i64)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub session_id: String,
    pub title: String,
    pub snippet: String,
    pub match_positions: Vec<(usize, usize)>,
    pub score: f32,
    pub project_name: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResults {
    pub results: Vec<SearchResult>,
    pub total_hits: usize,
    pub search_time_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexStats {
    pub total_sessions: i64,
    pub indexed_sessions: i64,
    pub failed_sessions: i64,
    pub duration_ms: u64,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexStatus {
    pub is_indexing: bool,
    pub last_indexed_at: Option<i64>,
    pub total_sessions: i64,
    pub index_size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexProgress {
    pub total: usize,
    pub current: usize,
    pub percent: u8,
    pub message: String,
}

/// Shared mutable state for tracking indexing status across commands.
pub struct IndexState {
    pub is_indexing: bool,
    pub last_indexed_at: Option<i64>,
}
