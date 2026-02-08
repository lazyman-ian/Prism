# API Contract - 前后端接口契约

> 前后端必须严格遵守此契约。任何修改必须同步更新此文档。

## 原则

1. **契约先行**: 写代码前先定义 API
2. **类型一致**: TypeScript 和 Rust 类型必须匹配
3. **版本管理**: API 变更必须记录版本
4. **测试验证**: 所有 API 必须有集成测试

---

## Tauri Commands (Rust → TypeScript)

### 1. 索引管理

#### `index_all_sessions`

**描述**: 全量/增量索引所有 session（跳过未变化文件）

**Rust 签名**:

```rust
#[tauri::command]
fn index_all_sessions(
    app: tauri::AppHandle,
    indexer: State<'_, Mutex<Indexer>>
) -> Result<IndexStats, String>
```

**TypeScript 调用**:

```typescript
import { invoke } from "@tauri-apps/api/core";

interface IndexStats {
  total_sessions: number;
  indexed_sessions: number;
  failed_sessions: number;
  duration_ms: number;
  errors: string[];
}

const stats = await invoke<IndexStats>("index_all_sessions");
```

**返回值**:

```typescript
{
  total_sessions: 334,
  indexed_sessions: 230,
  failed_sessions: 4,
  duration_ms: 8500,
  errors: ["Failed to parse session abc123: invalid JSON"]
}
```

**错误处理**:

```typescript
try {
  const stats = await invoke<IndexStats>("index_all_sessions");
} catch (error) {
  // error 是 String 类型
  console.error("Indexing failed:", error);
}
```

**Events**: 索引期间 emit `indexing-progress` 事件（见 Events 章节）

---

#### `get_index_status`

**描述**: 获取当前索引状态

**Rust 签名**:

```rust
#[tauri::command]
fn get_index_status(
    indexer: State<'_, Mutex<Indexer>>
) -> Result<IndexStatus, String>
```

**TypeScript 调用**:

```typescript
interface IndexStatus {
  is_indexing: boolean;
  last_indexed_at: number | null; // timestamp ms
  total_sessions: number;
  index_size_bytes: number;
}

const status = await invoke<IndexStatus>("get_index_status");
```

---

### 2. Session 查询

#### `get_sessions`

**描述**: 分页查询 sessions（支持 cursor 分页）

**Rust 签名**:

```rust
#[tauri::command]
fn get_sessions(
    query: SessionQuery,
    indexer: State<'_, Mutex<Indexer>>
) -> Result<SessionList, String>
```

**TypeScript 调用**:

```typescript
interface SessionQuery {
  limit: number; // 每页数量 (1-100, 自动 clamp)
  cursor?: string; // 游标（首次查询为 null，格式: "started_at:id"）
  project?: string; // 过滤：项目名
  branch?: string; // 过滤：git 分支
  date_range?: [number, number]; // 过滤：时间范围 [start_ms, end_ms]
  sort_by?: "date" | "duration" | "message_count"; // 排序字段
  sort_order?: "asc" | "desc"; // 排序方向
}

interface SessionList {
  sessions: SessionSummary[];
  next_cursor: string | null; // 下一页游标
  total_count: number; // 总数（仅首页返回，后续页为 -1）
  has_more: boolean; // 是否有下一页
}

interface SessionSummary {
  id: string;
  project_name: string;
  project_path: string;
  git_branch: string | null;
  started_at: number; // timestamp ms
  ended_at: number | null;
  duration_ms: number | null;
  message_count: number;
  user_message_count: number;
  tool_use_count: number;
  claude_version: string | null;
}

// 首页
const page1 = await invoke<SessionList>("get_sessions", {
  query: {
    limit: 50,
    project: "my-project",
    sort_by: "date",
    sort_order: "desc",
  },
});

// 翻页
if (page1.has_more) {
  const page2 = await invoke<SessionList>("get_sessions", {
    query: { limit: 50, cursor: page1.next_cursor },
  });
}
```

---

#### `get_session`

**描述**: 获取完整 session 详情（含 messages、tool_uses、file_changes）

**Rust 签名**:

```rust
#[tauri::command]
fn get_session(
    id: String,
    indexer: State<'_, Mutex<Indexer>>
) -> Result<Session, String>
```

**TypeScript 调用**:

```typescript
interface Session {
  id: string;
  project_name: string;
  project_path: string;
  git_branch: string | null;
  started_at: number;
  ended_at: number | null;
  duration_ms: number | null;
  claude_version: string | null;
  messages: Message[];
  tool_uses: ToolUse[];
  file_changes: string[]; // 修改的文件路径列表
}

interface Message {
  id: string;
  session_id: string;
  parent_id: string | null;
  type: string; // 'user' | 'assistant' | 'tool_use'
  timestamp: number;
  content: string | null; // 截断到 200 字符
  tool_name: string | null;
}

interface ToolUse {
  id: number;
  session_id: string;
  tool_name: string;
  timestamp: number;
  duration_ms: number | null;
  input_preview: string | null; // 截断到 200 字符
  success: boolean | null;
}

const session = await invoke<Session>("get_session", { id: "abc-123" });
```

---

#### `get_session_full`

**描述**: 获取 session 的原始 JSONL 数据（用于详情页展示完整对话）

**Rust 签名**:

```rust
#[tauri::command]
fn get_session_full(
    session_id: String,
    indexer: State<'_, Mutex<Indexer>>
) -> Result<Vec<serde_json::Value>, String>
```

**TypeScript 调用**:

```typescript
const entries = await invoke<any[]>("get_session_full", {
  sessionId: "abc-123",
});
```

---

#### `get_project_names`

**描述**: 获取所有项目名列表

**Rust 签名**:

```rust
#[tauri::command]
fn get_project_names(
    indexer: State<'_, Mutex<Indexer>>
) -> Result<Vec<String>, String>
```

**TypeScript 调用**:

```typescript
const projects = await invoke<string[]>("get_project_names");
```

---

### 3. 搜索

#### `search_sessions`

**描述**: 全文搜索 sessions（BM25 排序，支持过滤）

**Rust 签名**:

```rust
#[tauri::command]
fn search_sessions(
    query: SearchQuery,
    indexer: State<'_, Mutex<Indexer>>
) -> Result<SearchResults, String>
```

**TypeScript 调用**:

```typescript
interface SearchQuery {
  query: string; // 搜索关键词
  limit?: number; // 结果数量 (默认 20)
  project?: string; // 过滤：项目名
  date_range?: [number, number]; // 过滤：时间范围
}

interface SearchResults {
  results: SearchResult[];
  total_hits: number;
  search_time_ms: number;
}

interface SearchResult {
  session_id: string;
  title: string; // 内容首行（最多 100 字符）
  snippet: string; // HTML 高亮片段（<b> 标签）
  match_positions: [number, number][]; // 匹配位置 [start, end]
  score: number; // BM25 分数
  project_name: string;
  timestamp: number;
}

const results = await invoke<SearchResults>("search_sessions", {
  query: {
    query: "authentication bug",
    limit: 20,
    project: "my-project",
  },
});
```

---

### 4. 分析

#### `get_analytics`

**描述**: 获取使用分析数据（合并了所有统计查询）

**Rust 签名**:

```rust
#[tauri::command]
fn get_analytics(
    date_range: Option<(i64, i64)>,
    indexer: State<'_, Mutex<Indexer>>
) -> Result<Analytics, String>
```

**TypeScript 调用**:

```typescript
interface Analytics {
  total_sessions: number;
  total_duration_ms: number;
  total_messages: number;
  total_tool_uses: number;
  avg_session_duration_ms: number;
  by_project: Record<string, ProjectStats>;
  by_tool: Record<string, ToolStats>;
  by_date: DailyStats[];
}

interface ProjectStats {
  project_name: string;
  session_count: number;
  total_duration_ms: number;
  last_activity: number; // timestamp ms
}

interface ToolStats {
  tool_name: string;
  use_count: number;
  avg_duration_ms: number;
  success_rate: number; // 0.0 - 1.0
}

interface DailyStats {
  date: string; // YYYY-MM-DD
  session_count: number;
  total_duration_ms: number;
  message_count: number;
}

// 最近 30 天
const analytics = await invoke<Analytics>("get_analytics", {
  dateRange: [Date.now() - 30 * 24 * 3600 * 1000, Date.now()],
});

// 全部数据
const allAnalytics = await invoke<Analytics>("get_analytics", {
  dateRange: null,
});
```

---

### 5. 历史记录

#### `get_history`

**描述**: 获取 Claude Code 命令历史

**Rust 签名**:

```rust
#[tauri::command]
fn get_history(
    limit: Option<i64>,
    indexer: State<'_, Mutex<Indexer>>
) -> Result<Vec<HistoryEntry>, String>
```

**TypeScript 调用**:

```typescript
interface HistoryEntry {
  id: number;
  display: string;
  project: string | null;
  session_id: string | null;
  timestamp: number;
}

const history = await invoke<HistoryEntry[]>("get_history", { limit: 100 });
```

---

### 6. 实时监控

#### `start_watcher`

**描述**: 启动文件监控（监控 ~/.claude/projects/ 目录）

**Rust 签名**:

```rust
#[tauri::command]
async fn start_watcher(
    app: tauri::AppHandle,
    watcher_state: State<'_, Mutex<Option<FileWatcher>>>
) -> Result<(), String>
```

**TypeScript 调用**:

```typescript
await invoke("start_watcher");
```

**事件监听**:

```typescript
import { listen } from "@tauri-apps/api/event";

interface FileChangeEvent {
  session_id: string;
  change_type: "created" | "modified" | "deleted";
  timestamp: number;
}

const unlisten = await listen<FileChangeEvent>(
  "session-file-changed",
  (event) => {
    console.log("File changed:", event.payload);
    refetchSessions();
  },
);

// 组件卸载时
onDestroy(() => {
  unlisten();
});
```

---

#### `stop_watcher`

**Rust 签名**:

```rust
#[tauri::command]
async fn stop_watcher(
    watcher_state: State<'_, Mutex<Option<FileWatcher>>>
) -> Result<(), String>
```

**TypeScript 调用**:

```typescript
await invoke("stop_watcher");
```

---

### 7. 任务和计划（Phase 6 - 未实现）

#### `get_tasks`

**描述**: 获取任务列表

**Rust 签名**:

```rust
#[tauri::command]
fn get_tasks() -> Result<Vec<Task>, String>
```

**TypeScript 调用**:

```typescript
interface Task {
  id: string;
  subject: string;
  description: string;
  status: "pending" | "in_progress" | "completed";
  owner: string | null;
  blocked_by: string[];
  created_at: number;
  updated_at: number;
}

const tasks = await invoke<Task[]>("get_tasks");
```

---

#### `get_plans`

**描述**: 获取实现计划列表

**Rust 签名**:

```rust
#[tauri::command]
fn get_plans() -> Result<Vec<Plan>, String>
```

**TypeScript 调用**:

```typescript
interface Plan {
  id: string;
  title: string;
  status: "draft" | "approved" | "in_progress" | "completed";
  created_at: number;
  updated_at: number;
  content: string;
  file_path: string;
}

const plans = await invoke<Plan[]>("get_plans");
```

---

## Tauri Events (Rust → TypeScript)

### 索引进度

**Event**: `indexing-progress`

**触发**: 每完成约 10% 的索引进度

**Payload**:

```typescript
interface IndexProgress {
  total: number;
  current: number;
  percent: number; // 0-100
  message: string;
}
```

**监听**:

```typescript
const unlisten = await listen<IndexProgress>("indexing-progress", (event) => {
  const { percent, message } = event.payload;
  updateProgressBar(percent);
  setStatusMessage(message);
});
```

---

### 文件变化

**Event**: `session-file-changed`

**触发**: 文件监控检测到 JSONL 文件变化时（已自动重新索引）

**Payload**:

```typescript
interface FileChangeEvent {
  session_id: string;
  change_type: "created" | "modified" | "deleted";
  timestamp: number;
}
```

---

## 错误处理规范

### Rust 端

所有 command 返回 `Result<T, String>`：

```rust
#[tauri::command]
fn my_command() -> Result<MyData, String> {
    do_something()
        .map_err(|e| format!("Operation failed: {}", e))?;
    Ok(data)
}
```

### TypeScript 端

所有 invoke 必须用 try-catch：

```typescript
try {
  const result = await invoke<T>("command_name", { ...args });
} catch (error) {
  console.error("Command failed:", error);
  toast.error(`操作失败: ${error}`);
}
```

---

## 注意事项

### Cursor 分页

- Cursor 格式为 `"started_at:id"`（对开发者可读，便于调试）
- `total_count` 仅首页计算（cursor 为 null 时），后续页返回 -1
- `has_more` 通过 fetch limit+1 判断

### 搜索

- `snippet` 返回 HTML（使用 `<b>` 标签高亮匹配词）
- `match_positions` 基于 Tantivy SnippetGenerator，是 snippet 内的字节偏移
- `title` 取内容首行，最多 100 字符

### 增量索引

- `index_all_sessions` 自动跳过文件大小未变化的文件
- 通常 < 1s 完成增量索引
- 首次全量索引约 10s（334 sessions, 447MB）

---

## Changelog

| 版本  | 日期       | 变更                                                                                                                                                                                |
| ----- | ---------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 0.1.0 | 2026-02-07 | 初始 API 定义                                                                                                                                                                       |
| 0.2.0 | 2026-02-07 | API 对齐实现：cursor 分页、match_positions、IndexProgress events、get_index_status/start_watcher/stop_watcher 新增、合并 analytics 命令、Session 含 messages/tool_uses/file_changes |

---

**重要**: 此文档是前后端的契约，任何不一致都会导致运行时错误！
