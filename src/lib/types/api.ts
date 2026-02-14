// API types matching API_CONTRACT.md

// Session types
export interface SessionQuery {
  limit: number;
  cursor?: string;
  project?: string;
  branch?: string;
  date_range?: [number, number];
  sort_by?: "date" | "duration" | "message_count";
  sort_order?: "asc" | "desc";
}

export interface SessionSummary {
  id: string;
  project_name: string;
  project_path: string;
  git_branch: string | null;
  started_at: number;
  ended_at: number | null;
  duration_ms: number | null;
  message_count: number;
  user_message_count: number;
  tool_use_count: number;
  claude_version: string;
}

export interface SessionList {
  sessions: SessionSummary[];
  next_cursor: string | null;
  total_count: number;
  has_more: boolean;
}

export interface Message {
  id: string;
  session_id: string;
  parent_id: string | null;
  type: "user" | "assistant" | "system" | "tool-use" | "progress";
  timestamp: number;
  content: string;
  tool_name: string | null;
}

export interface ToolUse {
  id: number;
  session_id: string;
  tool_name: string;
  timestamp: number;
  duration_ms: number | null;
  input_preview: string;
  success: boolean;
}

export interface Session {
  id: string;
  project_name: string;
  project_path: string;
  git_branch: string | null;
  started_at: number;
  ended_at: number | null;
  duration_ms: number | null;
  claude_version: string;
  messages: Message[];
  tool_uses: ToolUse[];
  file_changes: string[];
}

// Search types
export interface SearchQuery {
  query: string;
  limit?: number;
  project?: string;
  date_range?: [number, number];
}

export interface SearchResult {
  session_id: string;
  title: string;
  snippet: string;
  match_positions: [number, number][];
  score: number;
  project_name: string;
  timestamp: number;
}

export interface SearchResults {
  results: SearchResult[];
  total_hits: number;
  search_time_ms: number;
}

// Analytics types
export interface ProjectStats {
  project_name: string;
  session_count: number;
  total_duration_ms: number;
  last_activity: number;
}

export interface ToolStats {
  tool_name: string;
  use_count: number;
  avg_duration_ms: number;
  success_rate: number;
}

export interface DailyStats {
  date: string;
  session_count: number;
  total_duration_ms: number;
  message_count: number;
}

export interface Analytics {
  total_sessions: number;
  total_duration_ms: number;
  total_messages: number;
  total_tool_uses: number;
  avg_session_duration_ms: number;
  by_project: Record<string, ProjectStats>;
  by_tool: Record<string, ToolStats>;
  by_date: DailyStats[];
}

// Cost types
export interface TokenUsage {
  id: number;
  session_id: string;
  message_index: number;
  model: string;
  input_tokens: number;
  output_tokens: number;
  cache_creation_tokens: number;
  cache_read_tokens: number;
  cost_usd: number;
  timestamp: number;
}

export interface CostAnalytics {
  total_cost_usd: number;
  total_input_tokens: number;
  total_output_tokens: number;
  total_cache_creation_tokens: number;
  total_cache_read_tokens: number;
  cache_savings_usd: number;
  by_model: Record<string, ModelCostStats>;
  by_project: Record<string, number>;
  by_date: DailyCostStats[];
}

export interface ModelCostStats {
  model: string;
  input_tokens: number;
  output_tokens: number;
  cache_creation_tokens: number;
  cache_read_tokens: number;
  total_cost_usd: number;
  session_count: number;
}

export interface DailyCostStats {
  date: string;
  total_cost_usd: number;
  input_tokens: number;
  output_tokens: number;
}

// Task types
export interface Task {
  id: string;
  subject: string;
  description: string;
  status: "pending" | "in_progress" | "completed";
  owner: string | null;
  blocked_by: string[];
  created_at: number;
  updated_at: number;
}

// Plan types
export interface Plan {
  id: string;
  title: string;
  status: "draft" | "approved" | "in_progress" | "completed";
  created_at: number;
  updated_at: number;
  content: string;
  file_path: string;
}

// Index types
export interface IndexStats {
  total_sessions: number;
  indexed_sessions: number;
  failed_sessions: number;
  duration_ms: number;
  errors: string[];
}

export interface IndexStatus {
  is_indexing: boolean;
  last_indexed_at: number | null;
  total_sessions: number;
  index_size_bytes: number;
}

// Event types
export interface IndexProgress {
  total: number;
  current: number;
  percent: number;
  message: string;
}

export interface FileChangeEvent {
  session_id: string;
  change_type: "created" | "modified" | "deleted";
  timestamp: number;
}
