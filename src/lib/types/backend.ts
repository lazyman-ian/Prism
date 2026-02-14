/**
 * TypeScript types matching Rust backend models
 *
 * Generated from:
 * - src-tauri/src/models/session.rs
 * - src-tauri/src/models/message.rs
 * - src-tauri/src/models/analytics.rs
 * - docs/API_CONTRACT.md (v0.2.0)
 *
 * IMPORTANT: Keep in sync with Rust structs
 * Last synced: 2026-02-07 (API Contract v0.2.0)
 */

// ============================================================================
// Session Types
// ============================================================================

/**
 * Session summary for list views (lightweight, no full content)
 *
 * @remarks
 * Used in paginated session lists, search results, and dashboard views.
 * For complete session details including messages and tool uses, use Session.
 *
 * @see Session for full session details
 */
export interface SessionSummary {
  /** Unique session ID (UUID format) */
  id: string;

  /** Project display name (e.g., "housesigma-ios-native") */
  project_name: string;

  /** Absolute path to project directory */
  project_path: string;

  /** Git branch name (null if detached HEAD or not in git repo) */
  git_branch: string | null;

  /** Session start timestamp in milliseconds (Unix epoch) */
  started_at: number;

  /** Session end timestamp in milliseconds (null if still active) */
  ended_at: number | null;

  /** Total session duration in milliseconds (null if still active) */
  duration_ms: number | null;

  /** Total message count (user + assistant + tool messages) */
  message_count: number;

  /** User message count only */
  user_message_count: number;

  /** Total tool invocation count */
  tool_use_count: number;

  /** Claude model version (e.g., "claude-sonnet-4-5", null if unknown) */
  claude_version: string | null;

  /**
   * Top 3 most used tools in this session
   * @remarks Frontend-only field for Card View badges (computed from tool_uses)
   * @example ["Read", "Edit", "Bash"]
   */
  top_tools?: ToolName[];
}

/**
 * Complete session details including messages, tool uses, and file changes
 *
 * @remarks
 * Used for session detail view. Contains full conversation history and
 * metadata. Messages and tool uses are loaded from indexed data (not raw JSONL).
 * For raw JSONL data, use get_session_full command.
 *
 * @see SessionSummary for lightweight list views
 */
export interface Session {
  /** Unique session ID (UUID format) */
  id: string;

  /** Project display name */
  project_name: string;

  /** Absolute path to project directory */
  project_path: string;

  /** Git branch name (null if not available) */
  git_branch: string | null;

  /** Session start timestamp in milliseconds */
  started_at: number;

  /** Session end timestamp in milliseconds (null if active) */
  ended_at: number | null;

  /** Total duration in milliseconds (null if active) */
  duration_ms: number | null;

  /** Claude model version (null if unknown) */
  claude_version: string | null;

  /** Array of messages in chronological order (content truncated to 200 chars) */
  messages: Message[];

  /** Array of tool invocations with execution details */
  tool_uses: ToolUse[];

  /** List of file paths that were modified during this session */
  file_changes: string[];
}

/**
 * Internal record stored in SQLite (includes indexing metadata)
 * Matches: SessionRecord in session.rs
 */
export interface SessionRecord {
  id: string;
  project_path: string;
  project_name: string;
  git_branch: string | null;
  started_at: number;
  ended_at: number | null;
  duration_ms: number | null;
  message_count: number;
  user_message_count: number;
  tool_use_count: number;
  claude_version: string | null;
  file_size_bytes: number;
  jsonl_path: string;
  last_indexed_at: number | null;
}

/**
 * Query parameters for paginated session list
 *
 * @remarks
 * Supports cursor-based pagination for efficient large dataset traversal.
 * Cursor format: "started_at:id" (human-readable for debugging).
 * First page: cursor = null, subsequent pages: use next_cursor from previous response.
 *
 * @example
 * ```typescript
 * // First page
 * const page1 = await invoke<SessionList>('get_sessions', {
 *   query: { limit: 50, sort_by: 'date', sort_order: 'desc' }
 * });
 *
 * // Next page
 * if (page1.has_more) {
 *   const page2 = await invoke<SessionList>('get_sessions', {
 *     query: { limit: 50, cursor: page1.next_cursor }
 *   });
 * }
 * ```
 */
export interface SessionQuery {
  /** Number of sessions per page (1-100, automatically clamped) */
  limit: number;

  /**
   * Pagination cursor from previous response (null for first page)
   * @format "started_at:id"
   */
  cursor?: string | null;

  /** Filter by project name (exact match) */
  project?: string | null;

  /** Filter by git branch name (exact match) */
  branch?: string | null;

  /**
   * Filter by date range (inclusive)
   * @format [start_ms, end_ms]
   */
  date_range?: [number, number] | null;

  /**
   * Sort field
   * @default "date"
   */
  sort_by?: "date" | "duration" | "message_count" | null;

  /**
   * Sort direction
   * @default "desc"
   */
  sort_order?: "asc" | "desc" | null;
}

/**
 * Paginated session list response with cursor-based pagination
 *
 * @remarks
 * - `total_count` is only calculated on first page (cursor = null).
 *   Subsequent pages return -1 to avoid expensive count queries.
 * - `has_more` is determined by fetching limit+1 records.
 * - Use `next_cursor` to fetch the next page.
 *
 * @see SessionQuery for query parameters
 */
export interface SessionList {
  /** Array of session summaries (up to `limit` items) */
  sessions: SessionSummary[];

  /**
   * Cursor for next page (null if no more results)
   * @format "started_at:id"
   */
  next_cursor: string | null;

  /**
   * Total number of matching sessions
   * @remarks Only accurate on first page (cursor = null), returns -1 on subsequent pages
   */
  total_count: number;

  /** Whether more results are available (true if next_cursor is not null) */
  has_more: boolean;
}

// ============================================================================
// Message Types
// ============================================================================

/**
 * Message in a conversation session
 *
 * @remarks
 * Messages are stored in tree structure (parent-child relationships).
 * Content is truncated to 200 characters for performance.
 * For full content, use `get_session_full` to retrieve raw JSONL.
 */
export interface Message {
  /** Unique message ID (UUID format) */
  id: string;

  /** Parent session ID */
  session_id: string;

  /** Parent message ID (null for root messages) */
  parent_id: string | null;

  /**
   * Message type
   * @remarks "user" | "assistant" | "tool_use" | "progress"
   */
  type: string;

  /** Message timestamp in milliseconds */
  timestamp: number;

  /**
   * Message content (truncated to 200 characters)
   * @remarks null for tool-use messages
   */
  content: string | null;

  /**
   * Tool name for tool-use messages
   * @remarks null for user/assistant messages
   */
  tool_name: string | null;
}

/**
 * Tool invocation tracking with execution details
 *
 * @remarks
 * Tracks each tool call during a session, including performance metrics
 * and success status. Used for analytics and debugging.
 */
export interface ToolUse {
  /** Auto-increment ID (primary key) */
  id: number;

  /** Parent session ID */
  session_id: string;

  /** Tool name (e.g., "Read", "Edit", "Bash") */
  tool_name: string;

  /** Tool invocation timestamp in milliseconds */
  timestamp: number;

  /**
   * Tool execution duration in milliseconds
   * @remarks null if duration not recorded
   */
  duration_ms: number | null;

  /**
   * Tool input preview (truncated to 200 characters)
   * @remarks null if input not available
   */
  input_preview: string | null;

  /**
   * Whether tool execution succeeded
   * @remarks null if status unknown
   */
  success: boolean | null;
}

/**
 * Command history entry
 * Matches: HistoryEntry in message.rs
 */
export interface HistoryEntry {
  id: number;
  display: string;
  project: string | null;
  session_id: string | null;
  timestamp: number;
}

// ============================================================================
// Analytics Types
// ============================================================================

/**
 * Comprehensive analytics data across all sessions
 *
 * @remarks
 * Aggregates statistics by project, tool, and date.
 * Can be filtered by date range using get_analytics command.
 * Replaces separate get_dashboard_stats, get_daily_stats, get_tool_stats, get_project_stats.
 *
 * @example
 * ```typescript
 * // All time analytics
 * const all = await invoke<Analytics>('get_analytics', { dateRange: null });
 *
 * // Last 30 days
 * const recent = await invoke<Analytics>('get_analytics', {
 *   dateRange: [Date.now() - 30 * 24 * 3600 * 1000, Date.now()]
 * });
 * ```
 */
export interface Analytics {
  /** Total number of sessions */
  total_sessions: number;

  /** Total time spent across all sessions (milliseconds) */
  total_duration_ms: number;

  /** Total message count (all types) */
  total_messages: number;

  /** Total tool invocation count */
  total_tool_uses: number;

  /** Average session duration (milliseconds) */
  avg_session_duration_ms: number;

  /** Statistics grouped by project name */
  by_project: Record<string, ProjectStats>;

  /** Statistics grouped by tool name */
  by_tool: Record<string, ToolStats>;

  /** Daily statistics in chronological order */
  by_date: DailyStats[];
}

/**
 * Daily activity statistics
 *
 * @remarks
 * Used for time-series charts and activity heatmaps.
 * Date format is ISO 8601 (YYYY-MM-DD) for consistency.
 */
export interface DailyStats {
  /**
   * Date string in ISO 8601 format
   * @format "YYYY-MM-DD"
   * @example "2026-02-07"
   */
  date: string;

  /** Number of sessions on this date */
  session_count: number;

  /** Total time spent on this date (milliseconds) */
  total_duration_ms: number;

  /** Total messages sent on this date */
  message_count: number;
}

/**
 * Tool usage statistics and performance metrics
 *
 * @remarks
 * Tracks how often each tool is used and its performance characteristics.
 * Success rate indicates reliability (1.0 = always succeeds, 0.0 = always fails).
 */
export interface ToolStats {
  /** Tool name (e.g., "Read", "Edit", "Bash") */
  tool_name: string;

  /** Total number of times this tool was invoked */
  use_count: number;

  /** Average execution duration (milliseconds) */
  avg_duration_ms: number;

  /**
   * Success rate (0.0 to 1.0)
   * @minimum 0.0
   * @maximum 1.0
   * @example 0.95 means 95% of invocations succeeded
   */
  success_rate: number;
}

/**
 * Per-project activity statistics
 *
 * @remarks
 * Aggregates sessions, duration, and last activity timestamp by project.
 * Used for project-level dashboards and trending analysis.
 */
export interface ProjectStats {
  /** Project name */
  project_name: string;

  /** Number of sessions in this project */
  session_count: number;

  /** Total time spent on this project (milliseconds) */
  total_duration_ms: number;

  /** Timestamp of most recent session (milliseconds) */
  last_activity: number;
}

/**
 * Search query parameters
 * Matches: SearchQuery in analytics.rs
 */
export interface SearchQuery {
  query: string;
  limit?: number | null;
  project?: string | null;
  date_range?: [number, number] | null;
}

/**
 * Individual search result with highlighting information
 *
 * @remarks
 * Results are ranked by BM25 score (higher = more relevant).
 * `snippet` contains HTML with `<b>` tags for matched terms.
 * `match_positions` are byte offsets within the snippet for custom highlighting.
 *
 * @example
 * ```typescript
 * // Display search results
 * results.forEach(result => {
 *   // Option 1: Use pre-highlighted snippet (HTML)
 *   element.innerHTML = result.snippet;
 *
 *   // Option 2: Custom highlighting using match_positions
 *   const highlighted = highlightCustom(result.snippet, result.match_positions);
 * });
 * ```
 */
export interface SearchResult {
  /** Session ID for this result */
  session_id: string;

  /**
   * Result title (first line of content, max 100 chars)
   * @maxLength 100
   */
  title: string;

  /**
   * Content snippet with HTML highlighting
   * @remarks Contains `<b>` tags around matched terms
   */
  snippet: string;

  /**
   * Array of match positions within snippet
   * @remarks Format: [[start, end], ...] - byte offsets for custom highlighting
   * @example [[0, 5], [23, 30]] means matches at bytes 0-5 and 23-30
   */
  match_positions: Array<[number, number]>;

  /**
   * BM25 relevance score
   * @remarks Higher score = more relevant
   */
  score: number;

  /** Project name for this session */
  project_name: string;

  /** Session start timestamp in milliseconds */
  timestamp: number;
}

/**
 * Search results with metadata
 * Matches: SearchResults in analytics.rs
 */
export interface SearchResults {
  results: SearchResult[];
  total_hits: number;
  search_time_ms: number; // u64
}

/**
 * Indexing statistics
 * Matches: IndexStats in analytics.rs
 */
export interface IndexStats {
  total_sessions: number;
  indexed_sessions: number;
  failed_sessions: number;
  duration_ms: number; // u64
  errors: string[];
}

/**
 * Current indexing status and metadata
 *
 * @remarks
 * Used to display index health in UI and determine when re-indexing is needed.
 * `is_indexing` indicates whether an index operation is currently running.
 *
 * @see IndexStats for indexing operation results
 * @see IndexProgress for real-time indexing progress
 */
export interface IndexStatus {
  /** Whether an indexing operation is currently in progress */
  is_indexing: boolean;

  /**
   * Timestamp of last completed index operation (milliseconds)
   * @remarks null if never indexed
   */
  last_indexed_at: number | null;

  /** Total number of sessions currently in index */
  total_sessions: number;

  /**
   * Total size of index data (bytes)
   * @remarks Tantivy index size on disk
   */
  index_size_bytes: number;
}

/**
 * Indexing progress
 * Matches: IndexProgress in analytics.rs
 */
export interface IndexProgress {
  total: number;
  current: number;
  percent: number; // u8 (0-100)
  message: string;
}

// ============================================================================
// Helper Types for Frontend
// ============================================================================

/**
 * Filters for session list
 */
export interface SessionFilters {
  project?: string;
  branch?: string;
  dateFrom?: number;
  dateTo?: number;
  sortBy?: "started_at" | "duration_ms" | "message_count";
  sortOrder?: "asc" | "desc";
}

/**
 * Message type enum for type safety
 */
export type MessageType =
  | "user"
  | "assistant"
  | "tool-use"
  | "progress"
  | "system";

/**
 * Tool name enum (common tools)
 */
export type ToolName =
  | "Read"
  | "Write"
  | "Edit"
  | "Bash"
  | "Glob"
  | "Grep"
  | "Task"
  | "WebSearch"
  | "WebFetch"
  | "AskUserQuestion"
  | string; // Allow custom tools

// ============================================================================
// Cost & Token Types
// ============================================================================

/**
 * Token usage record from a single assistant message
 * Matches: TokenUsage in cost.rs
 */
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

/**
 * Cost analytics aggregation
 * Matches: CostAnalytics in cost.rs
 */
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

/**
 * Per-model cost statistics
 * Matches: ModelCostStats in cost.rs
 */
export interface ModelCostStats {
  model: string;
  input_tokens: number;
  output_tokens: number;
  cache_creation_tokens: number;
  cache_read_tokens: number;
  total_cost_usd: number;
  session_count: number;
}

/**
 * Daily cost statistics
 * Matches: DailyCostStats in cost.rs
 */
export interface DailyCostStats {
  date: string;
  total_cost_usd: number;
  input_tokens: number;
  output_tokens: number;
}

/**
 * Efficiency score for a session
 */
export interface EfficiencyScore {
  session_id: string;
  overall_score: number;
  dimensions: {
    cost_efficiency: number;
    tool_effectiveness: number;
    iteration_quality: number;
    time_utilization: number;
  };
}

// ============================================================================
// Task & Plan Types (Phase 6 - for mock data only)
// ============================================================================

/**
 * Task from Claude Code Task Management
 * NOTE: These will be implemented in Phase 6
 */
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

/**
 * Implementation plan
 * NOTE: These will be implemented in Phase 6
 */
export interface Plan {
  id: string;
  title: string;
  status: "draft" | "approved" | "in_progress" | "completed";
  created_at: number;
  updated_at: number;
  content: string;
  file_path: string;
}
