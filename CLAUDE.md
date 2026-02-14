# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project

Prism — a unified workspace for managing AI coding assistant resources (sessions, skills, plugins) across multiple CLI tools.

**Current Focus**: Claude Code sessions, tasks, and plans. Reads `~/.claude/` directory (read-only) and maintains its own index at `~/.prism/`.

**Roadmap**: Skills management, plugin hub, and multi-tool support (Codex, Cursor, etc.)

**Stack**: Tauri 2 + SvelteKit 5 + Rust + SQLite + Tantivy + Tailwind CSS 4

## Commands

| Action                | Command                                                              |
| --------------------- | -------------------------------------------------------------------- |
| Dev                   | `cargo tauri dev` or `make dev`                                      |
| Build                 | `cargo tauri build` or `make build`                                  |
| Test all              | `make test`                                                          |
| Test Rust only        | `make test-rust` (avoids shell alias issues with `cd`)               |
| Test single Rust test | `cd src-tauri && cargo test test_name`                               |
| Test frontend         | `npm test -- --run`                                                  |
| Lint                  | `make lint` (clippy + svelte-check)                                  |
| Format                | `make fmt` (cargo fmt + prettier)                                    |
| Type check            | `npm run check`                                                      |
| Bench                 | `cd src-tauri && cargo bench`                                        |
| Check DB data         | `sqlite3 ~/.prism/index.db "SELECT COUNT(*) FROM sessions"`          |
| Check indexed files   | `sqlite3 ~/.prism/index.db "SELECT path FROM file_metadata LIMIT 5"` |

## Architecture

```
Frontend (Svelte 5)  →  invoke()  →  Tauri Commands  →  Rust Backend  →  SQLite/Tantivy
                                                                           ↑
                                                         File Watcher  →  ~/.claude/
```

### Rust Backend (`src-tauri/src/`)

**State management**: Three `Mutex`-wrapped objects in Tauri managed state:

- `Indexer` — owns SQLite connection + Tantivy writer
- `Option<FileWatcher>` — starts empty, activated via command
- `IndexState` — tracks `is_indexing` and `last_indexed_at`

**Indexer** has three layers:

1. **JSONL Parser** (`indexer/jsonl_parser.rs`) — parses Claude session transcript files, extracts messages/tool_uses/metadata. Incremental: skips files unchanged by size.
2. **SQLite Store** (`indexer/sqlite_store.rs`) — WAL mode, schema: sessions, messages, tool_uses, history, file_metadata. Cursor-based pagination.
3. **Search Index** (`indexer/search_index.rs`) — Tantivy full-text search. Schema: session_id, project_name, content, timestamp. Batch writer pattern (create → add docs → commit).

**File Watcher** (`indexer/file_watcher.rs`) — notify crate with 500ms debounce. Filters by `is_session_file()`. Real-time sync: FSEvents → 500ms debounce → incremental re-index (< 50ms) → Tauri event → frontend refresh. Total latency < 1s.

**Commands** (`commands/`) — all use `#[tauri::command]`, receive `State<'_, Mutex<T>>`. Return `Result<T, String>`.

**Paths** (`utils/paths.rs`):

- Source: `~/.claude/projects/` (session JSONL files)
- App data: `~/.prism/` (index.db + search_index/)
- `extract_project_name()`: dir name like `-Users-lazyman-work-foo` → `foo`

### Frontend (`src/`)

**Routing** (SPA mode via adapter-static, fallback: index.html):

- `/` Dashboard — `/sessions` — `/tasks` — `/plans` — `/analytics` — `/monitor` — `/insights` — `/settings`
- `/sessions/[id]` for session detail

**Stores** (`lib/stores/`) — custom stores using Svelte 5 runes. Pattern:

```typescript
const isTauri =
  typeof window !== "undefined" && "isTauri" in window && !!window.isTauri;
if (isTauri) {
  await invoke("command_name", { params });
} else {
  return mockData;
} // Browser dev fallback
```

**CSS**: Tailwind v4 via `@tailwindcss/postcss`. Config in `postcss.config.js`. Theme colors mapped via `@theme inline {}` in `src/app.css`. No `tailwind.config.ts` needed.

**UI**: shadcn-svelte primitives in `lib/components/ui/`. Business components in `lib/components/{dashboard,sessions,tasks,plans,analytics,search}/`.

## Standards

### Svelte 5

- Runes only: `$state`, `$derived`, `$effect`, `$props`
- Slots: `{@render children()}` (not `<slot>`)
- Class syntax: `class="..." class:active={condition}` (not `class:active` shorthand)

### Rust

- Error type: `AppError` (thiserror) → converts to `String` for Tauri
- Lock ordering: acquire `Indexer` lock before setting `IndexState.is_indexing`
- All commands registered in `lib.rs` invoke_handler
- **Test isolation**: Use `Indexer::with_data_dir(&tempdir)` in tests, never `Indexer::new()` (which uses shared `~/.prism/`). Integration tests run in parallel and will corrupt shared state.

### Tailwind CSS v4

- Import: `@import 'tailwindcss'` (not `@tailwind base/components/utilities`)
- PostCSS plugin: `@tailwindcss/postcss` (not `tailwindcss` or `@tailwindcss/vite`)
- Custom colors: `@theme inline {}` maps CSS vars to Tailwind names
- Global `@apply`: must be inside `@layer base {}`

### Brand Colors (Prism Design Language)

4 brand colors defined in `src/app.css` `@theme inline {}`. Use these instead of generic Tailwind colors:

| Role             | Tailwind class  | RGB (for canvas/charts) | Usage                                |
| ---------------- | --------------- | ----------------------- | ------------------------------------ |
| Sessions/Primary | `prism-purple`  | `rgb(145,119,199)`      | Session indicators, sidebar active   |
| Info/Tasks       | `prism-blue`    | `rgb(71,150,227)`       | Task status, chart defaults          |
| Success/Active   | `prism-emerald` | `rgb(16,163,127)`       | Active dots, success states, heatmap |
| Warning/Plans    | `prism-peach`   | `rgb(222,115,86)`       | Plans, warnings, insights            |
| Error            | `destructive`   | —                       | Keep as-is                           |

Usage patterns: `text-prism-purple`, `bg-prism-emerald/10`, `border-prism-blue/30`. For KPICard `iconColor` prop, use static `Record<PrismColor, string>` map (Tailwind can't resolve dynamic class construction).

### Frontend Development

- **Tauri 2.x detection**: Use `'isTauri' in window && !!window.isTauri` (NOT `'__TAURI__' in window` which only works in v1.x)
- **Empty state pattern**: Create `createEmptyX()` helpers for $state initialization to avoid type errors
- **Mock fallback**: Only use mock data when `!isTauri`, never hardcode in production paths

### Gotchas

- **`sd` command escapes `!!`**: Use `perl -pi -e` for replacements with `!!` to avoid `\!\!` escape issues
- **TypeScript field names**: ToolStats uses `use_count` not `count`; SessionSummary uses `started_at` not `created_at`
- **Hardcoded mocks**: Check for hardcoded fallback values (e.g., `total_sessions: 234`) when Tauri detection fails
- **Vitest crash**: `@sveltejs/vite-plugin-svelte` hot-update.js has a pre-existing TypeError. Use `npm run check` (svelte-check) for frontend verification, not `npm test`
- **Bulk color edits**: When replacing colors across Svelte files, use `replace_all: true` for simple text replacements. Tab indentation in `.svelte` files requires exact matching.

## AI-Driven Development

This is an AI-driven project. Claude makes all product, design, and implementation decisions autonomously. Do not ask the user for confirmation — proceed with best judgment based on the plan, codebase context, and industry best practices.

## Key Decisions

- **Frameless window**: `decorations: false` in tauri.conf.json, custom Titlebar.svelte
- **Incremental indexing**: compares stored vs actual file size to skip unchanged files
- **Cursor-based pagination**: avoids OFFSET performance issues on large result sets
- **Tantivy batch writes**: single writer per indexing operation, not per-document
