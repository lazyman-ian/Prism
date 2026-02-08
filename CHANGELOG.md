# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Initial release of AI Dev Studio
- Session browser with full-text search (Claude Code support)
- Task management system
- Plan viewer
- Analytics dashboard with token usage tracking
- Real-time file monitoring
- Insights and usage pattern analysis

### Technical

- Tauri 2 + SvelteKit 5 architecture
- SQLite database with WAL mode
- Tantivy full-text search engine
- File watching with notify crate
- Cursor-based pagination for performance
- 50+ backend unit tests
- E2E test coverage

## Release Notes

### Version Numbering

- **Major** (X.0.0): Breaking changes
- **Minor** (0.X.0): New features, backwards compatible
- **Patch** (0.0.X): Bug fixes, backwards compatible

### Upgrade Instructions

For upgrade instructions between versions, see the respective release notes in the [Releases](https://github.com/lazyman-ian/AI-DEV-Studio/releases) page.
