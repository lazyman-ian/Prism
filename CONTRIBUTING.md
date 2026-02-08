# Contributing to AI Dev Studio

Thank you for your interest in contributing! This document provides guidelines for contributing to the project.

## Code of Conduct

Please read and follow our [Code of Conduct](CODE_OF_CONDUCT.md).

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/YOUR_USERNAME/AI-DEV-Studio.git`
3. Create a feature branch: `git checkout -b feature/your-feature-name`
4. Make your changes
5. Run tests: `make test`
6. Commit your changes (see commit guidelines below)
7. Push to your fork: `git push origin feature/your-feature-name`
8. Open a Pull Request

## Development Setup

### Prerequisites

- Node.js 18+
- Rust 1.75+
- Tauri prerequisites (see [Tauri docs](https://tauri.app/v1/guides/getting-started/prerequisites))

### Install Dependencies

```bash
npm install
```

### Run in Development Mode

```bash
npm run tauri dev
# or
make dev
```

## Code Standards

### TypeScript/Svelte

- Use TypeScript strict mode
- Follow Svelte 5 runes syntax (`$state`, `$derived`, `$effect`)
- Use `{@render children()}` instead of `<slot>`
- Run `npm run check` before committing

### Rust

- Follow Rust conventions
- Run `cargo clippy` to check for issues
- Run `cargo fmt` to format code
- All public APIs should have documentation

### Commit Messages

Follow [Conventional Commits](https://www.conventionalcommits.org/):

```
type(scope): subject

body (optional)
```

**Types**:

- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `test`: Test changes
- `refactor`: Code refactoring
- `chore`: Build/tooling changes

**Examples**:

```
feat(search): add full-text search with Tantivy
fix(indexer): prevent is_indexing flag stuck on lock failure
docs: update installation instructions
```

## Testing

### Run All Tests

```bash
make test
```

### Rust Tests

```bash
cd src-tauri
cargo test --all-features
```

### Frontend Tests

```bash
npm test -- --run
```

### E2E Tests

```bash
npm run test:e2e
```

## Pull Request Process

1. **Update Documentation**: If you add/change features, update relevant docs
2. **Add Tests**: New features should include tests
3. **Run All Tests**: Ensure `make test` passes
4. **Code Quality**: Run `make lint` and fix any issues
5. **One Feature Per PR**: Keep PRs focused on a single feature/fix
6. **Descriptive Title**: Use conventional commit format for PR title
7. **Clear Description**: Explain what and why, not just how

### PR Template

When you open a PR, please include:

- **Summary**: Brief description of changes
- **Motivation**: Why is this change needed?
- **Testing**: How was this tested?
- **Screenshots**: (if UI changes)
- **Breaking Changes**: (if any)

## Project Structure

```
src/                   # Frontend (SvelteKit 5)
  lib/
    components/       # UI components (shadcn-svelte)
    stores/           # Svelte stores with runes
  routes/             # SPA routes

src-tauri/            # Backend (Rust + Tauri 2)
  src/
    commands/         # Tauri commands
    indexer/          # SQLite + Tantivy indexing
    utils/            # Helper functions

docs/                 # Documentation
  API_CONTRACT.md     # Frontend-backend interface (mandatory reference)
  DESIGN_SYSTEM.md    # UI/UX guidelines
  TEST_STRATEGY.md    # Testing approach
```

## Key Technical Decisions

- **No `tailwind.config.ts`**: Tailwind CSS v4 uses CSS-first configuration
- **Svelte 5 Runes**: Modern reactivity (`$state`, `$derived`, `$effect`)
- **SQLite WAL Mode**: Better concurrency for reads/writes
- **Tantivy**: Fast full-text search (3ms response time)
- **Cursor-Based Pagination**: Better performance than OFFSET

See [CLAUDE.md](CLAUDE.md) for complete technical context.

## Questions?

- Open an issue for bugs or feature requests
- Use GitHub Discussions for questions and ideas

Thank you for contributing! 🎉
