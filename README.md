# Prism

**Reveal the Full Spectrum of Your AI Coding Sessions**

> Your Claude Code sessions are a goldmine of data. Prism turns them into actionable insights — cost breakdowns, efficiency scores, and interactive timelines.

<!-- TODO: Add screenshot/GIF here -->

## Why Prism?

Every Claude Code session generates detailed JSONL transcripts with token usage, model selection, tool calls, and timing data. But this data sits in `~/.claude/` as raw files — invisible and unanalyzed.

Prism reads these files (read-only), indexes them into a local SQLite database, and presents three dimensions of insight:

| Spectrum       | What it reveals                                                                |
| -------------- | ------------------------------------------------------------------------------ |
| **Cost**       | Token-to-dollar conversion, per-model spend, cache efficiency, daily trends    |
| **Efficiency** | Session quality scores, tool success rates, retry patterns, optimal work hours |
| **Timeline**   | Message-by-message replay, cost accumulation curves, interaction rhythm        |

## Features

### Cost Spectrum

- **Real-time cost tracking** — Opus ($15/$75), Sonnet ($3/$15), Haiku ($0.80/$4) per 1M tokens
- **Cache efficiency analysis** — See how much prompt caching saves you
- **Model breakdown** — Which model is eating your budget?
- **Daily spend trends** — 30/90 day cost visualization
- **Smart insights** — Automated warnings when spend trends up or cache rates drop

### Efficiency Spectrum

- **Session scoring** — 4-dimension efficiency score (cost, tools, iterations, time)
- **Tool effectiveness** — Success rates, diversity, and failure patterns
- **Iteration quality** — Retry detection, conversation depth analysis
- **Time utilization** — Active coding time vs idle gaps

### Timeline Spectrum

- **Session replay** — Visual timeline showing every message and tool call
- **Cost accumulation** — SVG chart of cumulative spend within a session
- **Interaction rhythm** — See time gaps, tool density, and conversation flow
- **Click-to-navigate** — Jump to any message in the full transcript

### Core Platform

- **Session browser** — Browse, filter, and search all Claude Code sessions
- **Full-text search** — Powered by Tantivy (sub-millisecond queries)
- **Real-time sync** — File watcher detects new sessions automatically (< 1s latency)
- **Task & plan viewer** — Track tasks and implementation plans
- **Activity heatmap** — GitHub-style contribution visualization
- **Dashboard** — Cost hero banner, KPI cards, spectrum bars, insight panels

## Tech Stack

| Layer         | Technology                                           |
| ------------- | ---------------------------------------------------- |
| Frontend      | SvelteKit 5 + Tailwind CSS 4 + Svelte 5 Runes        |
| Backend       | Rust + Tauri 2                                       |
| Database      | SQLite (WAL mode) + cursor-based pagination          |
| Search        | Tantivy full-text search engine                      |
| File Watching | notify crate with FSEvents (macOS) / inotify (Linux) |

## Quick Start

### Prerequisites

- Node.js 18+
- Rust 1.75+
- [Tauri CLI](https://v2.tauri.app/start/prerequisites/)

### Install & Run

```bash
git clone https://github.com/user/prism.git
cd prism
npm install
make dev
```

Prism will automatically find and index your Claude Code sessions from `~/.claude/projects/`.

### Build

```bash
make build
```

The built app will be in `src-tauri/target/release/`.

## How It Works

```
~/.claude/projects/          Prism reads JSONL files (read-only)
       |
       v
   JSONL Parser  ------>  Token Usage Extraction
       |                        |
       v                        v
   SQLite Index            Cost Calculator
       |                   (per-model pricing)
       v                        |
   Tantivy Search              v
       |                  Efficiency Scorer
       v                  (4-dimension algorithm)
   SvelteKit UI  <---------+
```

**Privacy**: Prism runs entirely locally. No data leaves your machine. Session files are read-only — Prism never modifies your `~/.claude/` directory.

## Project Structure

```
src/                        # SvelteKit frontend
  lib/
    components/
      dashboard/            # CostHero, SpectrumBar, InsightPanel, KPICard...
      sessions/             # SessionTimeline, CostTimeline, MessageTimeline...
      analytics/            # LineChart, BarChart
    api/                    # Tauri invoke wrappers
    types/                  # TypeScript type definitions
  routes/                   # SPA routes (/, /sessions, /analytics, /tasks...)

src-tauri/src/              # Rust backend
  indexer/
    jsonl_parser.rs         # JSONL transcript parser + token extraction
    sqlite_store.rs         # SQLite schema, queries, migrations
    search_index.rs         # Tantivy full-text search
    cost_calculator.rs      # Per-model pricing engine
    efficiency.rs           # 4-dimension scoring algorithm
    file_watcher.rs         # FSEvents/inotify watcher
  commands/                 # Tauri IPC commands
  models/                   # Rust data models (Session, TokenUsage, Cost...)
```

## Testing

```bash
make test          # Run all tests (Rust + Frontend)
make test-rust     # Rust tests only (153 tests)
make lint          # Clippy + svelte-check
make fmt           # cargo fmt + prettier
```

## Roadmap

- [ ] Skill manager — browse, edit, and create AI coding skills
- [ ] Plugin hub — manage MCP servers and plugins
- [ ] Multi-tool support — Codex, Cursor, Windsurf session import
- [ ] Export — PDF/Markdown session reports
- [ ] Team analytics — aggregate insights across developers

## Contributing

Contributions are welcome! See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## License

MIT License. See [LICENSE](LICENSE) for details.

## Acknowledgments

Built with [Tauri](https://tauri.app/), [SvelteKit](https://svelte.dev/), [Tantivy](https://github.com/quickwit-oss/tantivy), and [Tailwind CSS](https://tailwindcss.com/).
