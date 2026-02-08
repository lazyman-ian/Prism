# Security Policy

## File System Permissions

### Granted Access

The application has **read-only** access to the following directories:

```
$HOME/.claude/**
```

This includes:

- `~/.claude/projects/**/*.jsonl` - Session transcripts
- `~/.claude/history.jsonl` - Global command history
- `~/.claude/tasks/**` - Task management files
- `~/.claude/plans/**` - Implementation plans
- `~/.claude/usage-data/**` - Token usage metrics
- `~/.claude/file-history/**` - File edit snapshots
- `~/.claude/plugins/**` - Plugin data and configs
- `~/.claude/settings.json` - User configuration
- `~/.claude/projects/*/memory/**` - Project-specific memories

### Rationale

The broad `~/.claude/**` permission is necessary because:

1. **Dynamic project paths**: Projects are stored in `~/.claude/projects/{PROJECT_NAME}/` with user-defined names that cannot be predicted at build time.

2. **JSONL file discovery**: Session transcripts use UUID-based filenames (e.g., `abc123-def456.jsonl`) that require directory traversal.

3. **Cross-project analysis**: Features like "All Sessions" view and global search require access to all project directories.

### Security Measures

#### Read-Only Access

- The application **cannot write, modify, or delete** any files in `~/.claude/`
- All data modifications happen in the app's local database (SQLite)
- Original JSONL files remain untouched

#### Data Privacy

- All data stays **local** - no network requests to external servers
- No telemetry or analytics collection
- Session data never leaves your machine

#### Permission Model

Tauri's capability system ensures:

- Only explicitly allowed paths are accessible
- No access to other home directory contents
- Sandboxed execution environment

### Planned Improvements

Future versions may implement more granular permissions if Tauri 2 supports:

- Per-project directory scoping
- Dynamic permission requests
- User-controlled permission grants

## Reporting Security Issues

If you discover a security vulnerability:

1. **Do NOT** open a public GitHub issue
2. Open a security advisory via GitHub's "Security" tab
3. Include:
   - Description of the vulnerability
   - Steps to reproduce
   - Potential impact
   - Suggested fix (if any)

We will respond within 48 hours and work on a fix.

## Security Best Practices

### For Users

1. **Verify builds**: Only download from official sources
2. **Review permissions**: Check `src-tauri/capabilities/default.json` before installing
3. **Keep updated**: Install security patches promptly
4. **Report issues**: If something feels wrong, report it

### For Developers

1. **Input validation**: All user inputs are validated before use
2. **SQL safety**: Parameterized queries only - no string concatenation
3. **Error handling**: No sensitive data in error messages
4. **Dependencies**: Regular security audits with `npm audit` and `cargo audit`

## Compliance

- **GDPR**: No personal data collection or transmission
- **Local-first**: All data processing happens on user's machine
- **Open source**: Code is auditable by anyone

## Updates

This policy is reviewed and updated with each major release.

Last updated: 2026-02-07
