# AI Dev Studio

A unified workspace for managing AI coding assistant resources across multiple CLI tools. Browse sessions, manage skills and plugins, and analyze your AI-assisted development workflow.

**Current Focus**: Claude Code sessions, tasks, and plans
**Roadmap**: Skills, plugins, and multi-tool support (Codex, Cursor, etc.)

## Features

### Available Now (v0.1)

- 📊 **Session Browser** - Browse and search Claude Code sessions
- ✅ **Task Management** - Track and manage tasks across sessions
- 📋 **Plan Viewer** - View and analyze implementation plans
- 📈 **Analytics Dashboard** - Visualize usage patterns and token consumption
- 🔍 **Full-Text Search** - Fast search powered by Tantivy
- 📱 **Monitor** - Real-time file watching and indexing status
- 💡 **Insights** - Deep analysis of your coding patterns

### Coming Soon

- 🎯 **Skill Manager** - Browse, edit, and create AI coding skills
- 🔌 **Plugin Hub** - Manage plugins across AI tools
- 🔄 **Multi-Tool Support** - Unified interface for Codex, Cursor, and more

## Tech Stack

- **Frontend**: SvelteKit 5 + Tailwind CSS 4 + shadcn-svelte
- **Backend**: Rust + Tauri 2
- **Database**: SQLite (WAL mode)
- **Search**: Tantivy full-text search engine
- **File Watching**: notify crate with FSEvents

## Installation

### Prerequisites

- Node.js 18+
- Rust 1.75+
- Tauri CLI

### Development

```bash
# Install dependencies
npm install

# Run in development mode
npm run tauri dev

# Or use Make
make dev
```

### Build

```bash
# Build for production
npm run tauri build

# Or use Make
make build
```

## Project Structure

```
.
├── src/                    # SvelteKit frontend
│   ├── lib/
│   │   ├── components/    # UI components
│   │   └── stores/        # Svelte stores
│   └── routes/            # SPA routes
├── src-tauri/             # Rust backend
│   └── src/
│       ├── commands/      # Tauri commands
│       ├── indexer/       # Indexing engine
│       └── utils/         # Utilities
└── docs/                  # Documentation
```

## Documentation

- [User Stories](docs/USER_STORIES.md) - Feature requirements and acceptance criteria
- [API Contract](docs/API_CONTRACT.md) - Frontend-backend interface
- [Design System](docs/DESIGN_SYSTEM.md) - UI/UX guidelines
- [Test Strategy](docs/TEST_STRATEGY.md) - Testing approach

See [docs/README.md](docs/README.md) for complete documentation index.

## Testing

```bash
# Run all tests
make test

# Rust tests only
cd src-tauri && cargo test --all-features

# Frontend tests
npm test -- --run

# E2E tests
npm run test:e2e
```

## Contributing

Contributions are welcome! Please read our [Contributing Guide](CONTRIBUTING.md) first.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

Built with [Tauri](https://tauri.app/), [SvelteKit](https://kit.svelte.dev/), and [Tantivy](https://github.com/quickwit-oss/tantivy).
