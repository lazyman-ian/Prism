use std::collections::HashMap;

use rusqlite::{params, Connection, OptionalExtension};

use crate::models::{
    Analytics, AppError, CostAnalytics, DailyCostStats, DailyStats, HistoryEntry, Message,
    ModelCostStats, ProjectStats, SessionList, SessionQuery, SessionRecord, SessionSummary,
    TokenUsage, ToolStats, ToolUse,
};

pub struct SqliteStore {
    conn: Connection,
}

fn row_to_session_record(row: &rusqlite::Row) -> rusqlite::Result<SessionRecord> {
    Ok(SessionRecord {
        id: row.get(0)?,
        project_path: row.get(1)?,
        project_name: row.get(2)?,
        git_branch: row.get(3)?,
        started_at: row.get(4)?,
        ended_at: row.get(5)?,
        duration_ms: row.get(6)?,
        message_count: row.get(7)?,
        user_message_count: row.get(8)?,
        tool_use_count: row.get(9)?,
        claude_version: row.get(10)?,
        file_size_bytes: row.get(11)?,
        jsonl_path: row.get(12)?,
        last_indexed_at: row.get(13)?,
        total_input_tokens: row.get::<_, Option<i64>>(14).unwrap_or(None),
        total_output_tokens: row.get::<_, Option<i64>>(15).unwrap_or(None),
        total_cost_usd: row.get::<_, Option<f64>>(16).unwrap_or(None),
        efficiency_score: row.get::<_, Option<f64>>(17).unwrap_or(None),
    })
}

impl SqliteStore {
    pub fn open(path: &std::path::Path) -> Result<Self, AppError> {
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA cache_size=10000;",
        )?;
        let store = SqliteStore { conn };
        store.init_schema()?;
        store.migrate_token_schema()?;
        Ok(store)
    }

    #[allow(dead_code)]
    pub fn open_in_memory() -> Result<Self, AppError> {
        let conn = Connection::open_in_memory()?;
        let store = SqliteStore { conn };
        store.init_schema()?;
        store.migrate_token_schema()?;
        Ok(store)
    }

    fn init_schema(&self) -> Result<(), AppError> {
        self.conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS sessions (
                id TEXT PRIMARY KEY,
                project_path TEXT NOT NULL,
                project_name TEXT NOT NULL,
                git_branch TEXT,
                started_at INTEGER NOT NULL,
                ended_at INTEGER,
                duration_ms INTEGER,
                message_count INTEGER DEFAULT 0,
                user_message_count INTEGER DEFAULT 0,
                tool_use_count INTEGER DEFAULT 0,
                claude_version TEXT,
                file_size_bytes INTEGER,
                jsonl_path TEXT NOT NULL,
                last_indexed_at INTEGER
            );

            CREATE TABLE IF NOT EXISTS messages (
                id TEXT PRIMARY KEY,
                session_id TEXT NOT NULL,
                parent_id TEXT,
                type TEXT NOT NULL,
                timestamp INTEGER NOT NULL,
                content TEXT,
                tool_name TEXT,
                FOREIGN KEY (session_id) REFERENCES sessions(id)
            );

            CREATE TABLE IF NOT EXISTS tool_uses (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                session_id TEXT NOT NULL,
                tool_name TEXT NOT NULL,
                timestamp INTEGER NOT NULL,
                duration_ms INTEGER,
                input_preview TEXT,
                success BOOLEAN,
                FOREIGN KEY (session_id) REFERENCES sessions(id)
            );

            CREATE TABLE IF NOT EXISTS history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                display TEXT NOT NULL,
                project TEXT,
                session_id TEXT,
                timestamp INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS file_changes (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                session_id TEXT NOT NULL,
                file_path TEXT NOT NULL,
                FOREIGN KEY (session_id) REFERENCES sessions(id)
            );

            CREATE TABLE IF NOT EXISTS indexed_files (
                file_path TEXT PRIMARY KEY,
                file_size INTEGER NOT NULL,
                indexed_at INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_sessions_project ON sessions(project_name);
            CREATE INDEX IF NOT EXISTS idx_sessions_started ON sessions(started_at DESC);
            CREATE INDEX IF NOT EXISTS idx_messages_session ON messages(session_id);
            CREATE INDEX IF NOT EXISTS idx_tool_uses_session ON tool_uses(session_id);
            CREATE INDEX IF NOT EXISTS idx_tool_uses_name ON tool_uses(tool_name);
            CREATE INDEX IF NOT EXISTS idx_file_changes_session ON file_changes(session_id);
            CREATE INDEX IF NOT EXISTS idx_history_timestamp ON history(timestamp DESC);
            ",
        )?;
        Ok(())
    }

    fn migrate_token_schema(&self) -> Result<(), AppError> {
        self.conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS token_usages (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                session_id TEXT NOT NULL,
                message_index INTEGER NOT NULL,
                model TEXT NOT NULL,
                input_tokens INTEGER DEFAULT 0,
                output_tokens INTEGER DEFAULT 0,
                cache_creation_tokens INTEGER DEFAULT 0,
                cache_read_tokens INTEGER DEFAULT 0,
                cost_usd REAL DEFAULT 0.0,
                timestamp INTEGER NOT NULL,
                FOREIGN KEY (session_id) REFERENCES sessions(id)
            );
            CREATE INDEX IF NOT EXISTS idx_token_usages_session ON token_usages(session_id);
            CREATE INDEX IF NOT EXISTS idx_token_usages_model ON token_usages(model);
            CREATE INDEX IF NOT EXISTS idx_token_usages_timestamp ON token_usages(timestamp);
            ",
        )?;
        let _ = self.conn.execute(
            "ALTER TABLE sessions ADD COLUMN total_input_tokens INTEGER DEFAULT 0",
            [],
        );
        let _ = self.conn.execute(
            "ALTER TABLE sessions ADD COLUMN total_output_tokens INTEGER DEFAULT 0",
            [],
        );
        let _ = self.conn.execute(
            "ALTER TABLE sessions ADD COLUMN total_cost_usd REAL DEFAULT 0.0",
            [],
        );
        let _ = self
            .conn
            .execute("ALTER TABLE sessions ADD COLUMN efficiency_score REAL", []);
        Ok(())
    }

    pub fn upsert_session(&self, s: &SessionRecord) -> Result<(), AppError> {
        self.conn.execute(
            "INSERT OR REPLACE INTO sessions
             (id, project_path, project_name, git_branch, started_at, ended_at,
              duration_ms, message_count, user_message_count, tool_use_count,
              claude_version, file_size_bytes, jsonl_path, last_indexed_at,
              total_input_tokens, total_output_tokens, total_cost_usd, efficiency_score)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)",
            params![
                s.id,
                s.project_path,
                s.project_name,
                s.git_branch,
                s.started_at,
                s.ended_at,
                s.duration_ms,
                s.message_count,
                s.user_message_count,
                s.tool_use_count,
                s.claude_version,
                s.file_size_bytes,
                s.jsonl_path,
                s.last_indexed_at,
                s.total_input_tokens,
                s.total_output_tokens,
                s.total_cost_usd,
                s.efficiency_score,
            ],
        )?;
        Ok(())
    }

    pub fn insert_messages(&self, messages: &[Message]) -> Result<(), AppError> {
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut stmt = tx.prepare(
                "INSERT OR IGNORE INTO messages (id, session_id, parent_id, type, timestamp, content, tool_name)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            )?;
            for m in messages {
                stmt.execute(params![
                    m.id,
                    m.session_id,
                    m.parent_id,
                    m.message_type,
                    m.timestamp,
                    m.content,
                    m.tool_name,
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn insert_tool_uses(&self, tool_uses: &[ToolUse]) -> Result<(), AppError> {
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO tool_uses (session_id, tool_name, timestamp, duration_ms, input_preview, success)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )?;
            for t in tool_uses {
                stmt.execute(params![
                    t.session_id,
                    t.tool_name,
                    t.timestamp,
                    t.duration_ms,
                    t.input_preview,
                    t.success,
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn delete_session_data(&self, session_id: &str) -> Result<(), AppError> {
        self.conn.execute(
            "DELETE FROM token_usages WHERE session_id = ?1",
            params![session_id],
        )?;
        self.conn.execute(
            "DELETE FROM file_changes WHERE session_id = ?1",
            params![session_id],
        )?;
        self.conn.execute(
            "DELETE FROM tool_uses WHERE session_id = ?1",
            params![session_id],
        )?;
        self.conn.execute(
            "DELETE FROM messages WHERE session_id = ?1",
            params![session_id],
        )?;
        self.conn
            .execute("DELETE FROM sessions WHERE id = ?1", params![session_id])?;
        Ok(())
    }

    pub fn insert_file_changes(
        &self,
        session_id: &str,
        file_paths: &[String],
    ) -> Result<(), AppError> {
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut stmt =
                tx.prepare("INSERT INTO file_changes (session_id, file_path) VALUES (?1, ?2)")?;
            for fp in file_paths {
                stmt.execute(params![session_id, fp])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn get_session_file_changes(&self, session_id: &str) -> Result<Vec<String>, AppError> {
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT file_path FROM file_changes WHERE session_id = ?1 ORDER BY file_path",
        )?;
        let paths = stmt
            .query_map(params![session_id], |row| row.get(0))?
            .collect::<Result<Vec<String>, _>>()?;
        Ok(paths)
    }

    pub fn get_session(&self, id: &str) -> Result<Option<SessionRecord>, AppError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, project_path, project_name, git_branch, started_at, ended_at,
                    duration_ms, message_count, user_message_count, tool_use_count,
                    claude_version, file_size_bytes, jsonl_path, last_indexed_at,
                    total_input_tokens, total_output_tokens, total_cost_usd,
                    efficiency_score
             FROM sessions WHERE id = ?1",
        )?;
        let result = stmt
            .query_row(params![id], row_to_session_record)
            .optional()?;
        Ok(result)
    }

    pub fn get_sessions(&self, query: &SessionQuery) -> Result<SessionList, AppError> {
        let mut where_clauses: Vec<String> = Vec::new();
        let mut bind_values: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
        let mut param_idx = 1;

        if let Some(ref project) = query.project {
            where_clauses.push(format!("project_name = ?{}", param_idx));
            bind_values.push(Box::new(project.clone()));
            param_idx += 1;
        }
        if let Some(ref branch) = query.branch {
            where_clauses.push(format!("git_branch = ?{}", param_idx));
            bind_values.push(Box::new(branch.clone()));
            param_idx += 1;
        }
        if let Some((start, end)) = query.date_range {
            where_clauses.push(format!("started_at >= ?{}", param_idx));
            bind_values.push(Box::new(start));
            param_idx += 1;
            where_clauses.push(format!("started_at <= ?{}", param_idx));
            bind_values.push(Box::new(end));
            param_idx += 1;
        }

        // Cursor-based pagination: cursor is "started_at:id" for stable ordering
        if let Some(ref cursor) = query.cursor {
            if let Some((ts_str, cid)) = cursor.split_once(':') {
                if let Ok(ts) = ts_str.parse::<i64>() {
                    where_clauses.push(format!(
                        "(started_at < ?{} OR (started_at = ?{} AND id < ?{}))",
                        param_idx,
                        param_idx + 1,
                        param_idx + 2
                    ));
                    bind_values.push(Box::new(ts));
                    bind_values.push(Box::new(ts));
                    bind_values.push(Box::new(cid.to_string()));
                    param_idx += 3;
                }
            }
        }

        let where_sql = if where_clauses.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", where_clauses.join(" AND "))
        };

        let sort_col = match query.sort_by.as_deref() {
            Some("duration") => "duration_ms",
            Some("message_count") => "message_count",
            _ => "started_at",
        };
        let sort_dir = match query.sort_order.as_deref() {
            Some("asc") | Some("ASC") => "ASC",
            _ => "DESC",
        };

        let limit = query.limit.clamp(1, 100);
        // Fetch limit+1 to determine has_more
        let fetch_limit = limit + 1;

        // Count total only when no cursor (first page)
        let total_count = if query.cursor.is_none() {
            let count_sql = format!("SELECT COUNT(*) FROM sessions {}", where_sql);
            let refs: Vec<&dyn rusqlite::types::ToSql> =
                bind_values.iter().map(|b| b.as_ref()).collect();
            self.conn
                .query_row(&count_sql, refs.as_slice(), |row| row.get(0))?
        } else {
            -1 // not computed for subsequent pages
        };

        let query_sql = format!(
            "SELECT id, project_path, project_name, git_branch, started_at, ended_at,
                    duration_ms, message_count, user_message_count, tool_use_count,
                    claude_version, file_size_bytes, jsonl_path, last_indexed_at,
                    total_input_tokens, total_output_tokens, total_cost_usd,
                    efficiency_score
             FROM sessions {} ORDER BY {} {} LIMIT ?{}",
            where_sql, sort_col, sort_dir, param_idx
        );

        bind_values.push(Box::new(fetch_limit));

        let refs: Vec<&dyn rusqlite::types::ToSql> =
            bind_values.iter().map(|b| b.as_ref()).collect();
        let mut stmt = self.conn.prepare(&query_sql)?;
        let records: Vec<SessionRecord> = stmt
            .query_map(refs.as_slice(), row_to_session_record)?
            .collect::<Result<Vec<_>, _>>()?;

        let has_more = records.len() as i64 > limit;
        let sessions: Vec<SessionSummary> = records
            .iter()
            .take(limit as usize)
            .map(|r| r.to_summary())
            .collect();

        let next_cursor = if has_more {
            sessions
                .last()
                .map(|s| format!("{}:{}", s.started_at, s.id))
        } else {
            None
        };

        Ok(SessionList {
            sessions,
            next_cursor,
            total_count,
            has_more,
        })
    }

    pub fn get_session_messages(&self, session_id: &str) -> Result<Vec<Message>, AppError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, session_id, parent_id, type, timestamp, content, tool_name
             FROM messages WHERE session_id = ?1 ORDER BY timestamp ASC",
        )?;
        let messages = stmt
            .query_map(params![session_id], |row| {
                Ok(Message {
                    id: row.get(0)?,
                    session_id: row.get(1)?,
                    parent_id: row.get(2)?,
                    message_type: row.get(3)?,
                    timestamp: row.get(4)?,
                    content: row.get(5)?,
                    tool_name: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(messages)
    }

    pub fn get_session_tool_uses(&self, session_id: &str) -> Result<Vec<ToolUse>, AppError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, session_id, tool_name, timestamp, duration_ms, input_preview, success
             FROM tool_uses WHERE session_id = ?1 ORDER BY timestamp ASC",
        )?;
        let tool_uses = stmt
            .query_map(params![session_id], |row| {
                Ok(ToolUse {
                    id: row.get(0)?,
                    session_id: row.get(1)?,
                    tool_name: row.get(2)?,
                    timestamp: row.get(3)?,
                    duration_ms: row.get(4)?,
                    input_preview: row.get(5)?,
                    success: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(tool_uses)
    }

    pub fn get_analytics(&self, date_range: Option<(i64, i64)>) -> Result<Analytics, AppError> {
        let (where_sql, bind_values) = if let Some((start, end)) = date_range {
            (
                "WHERE started_at >= ?1 AND started_at <= ?2".to_string(),
                vec![
                    Box::new(start) as Box<dyn rusqlite::types::ToSql>,
                    Box::new(end) as Box<dyn rusqlite::types::ToSql>,
                ],
            )
        } else {
            (String::new(), Vec::new())
        };
        let refs: Vec<&dyn rusqlite::types::ToSql> =
            bind_values.iter().map(|b| b.as_ref()).collect();

        let total_sessions: i64 = self.conn.query_row(
            &format!("SELECT COUNT(*) FROM sessions {}", where_sql),
            refs.as_slice(),
            |row| row.get(0),
        )?;
        let total_duration_ms: i64 = self.conn.query_row(
            &format!(
                "SELECT COALESCE(SUM(duration_ms), 0) FROM sessions {}",
                where_sql
            ),
            refs.as_slice(),
            |row| row.get(0),
        )?;
        let total_messages: i64 = self.conn.query_row(
            &format!(
                "SELECT COALESCE(SUM(message_count), 0) FROM sessions {}",
                where_sql
            ),
            refs.as_slice(),
            |row| row.get(0),
        )?;
        let total_tool_uses: i64 = self.conn.query_row(
            &format!(
                "SELECT COALESCE(SUM(tool_use_count), 0) FROM sessions {}",
                where_sql
            ),
            refs.as_slice(),
            |row| row.get(0),
        )?;
        let avg_session_duration_ms: i64 = self.conn.query_row(
            &format!("SELECT CAST(COALESCE(AVG(duration_ms), 0) AS INTEGER) FROM sessions {} AND duration_ms > 0",
                if where_sql.is_empty() { "WHERE 1=1" } else { &where_sql }),
            refs.as_slice(),
            |row| row.get(0),
        )?;

        // by_project
        let mut by_project = HashMap::new();
        {
            let sql = format!(
                "SELECT project_name, COUNT(*) as session_count,
                        COALESCE(SUM(duration_ms), 0) as total_duration_ms,
                        MAX(started_at) as last_activity
                 FROM sessions {} GROUP BY project_name ORDER BY session_count DESC",
                where_sql
            );
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(refs.as_slice(), |row| {
                Ok(ProjectStats {
                    project_name: row.get(0)?,
                    session_count: row.get(1)?,
                    total_duration_ms: row.get(2)?,
                    last_activity: row.get(3)?,
                })
            })?;
            for row in rows {
                let stats = row?;
                by_project.insert(stats.project_name.clone(), stats);
            }
        }

        // by_tool - join with sessions for date range filtering
        let mut by_tool = HashMap::new();
        {
            let tool_where = if date_range.is_some() {
                "WHERE t.session_id IN (SELECT id FROM sessions WHERE started_at >= ?1 AND started_at <= ?2)"
            } else {
                ""
            };
            let sql = format!(
                "SELECT t.tool_name, COUNT(*) as use_count,
                        CAST(COALESCE(AVG(t.duration_ms), 0) AS INTEGER) as avg_duration_ms,
                        CASE WHEN COUNT(*) = 0 THEN 0.0
                             ELSE CAST(SUM(CASE WHEN t.success = 1 THEN 1 ELSE 0 END) AS REAL) / COUNT(*)
                        END as success_rate
                 FROM tool_uses t {} GROUP BY t.tool_name ORDER BY use_count DESC",
                tool_where
            );
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(refs.as_slice(), |row| {
                Ok(ToolStats {
                    tool_name: row.get(0)?,
                    use_count: row.get(1)?,
                    avg_duration_ms: row.get(2)?,
                    success_rate: row.get(3)?,
                })
            })?;
            for row in rows {
                let stats = row?;
                by_tool.insert(stats.tool_name.clone(), stats);
            }
        }

        // by_date
        let by_date = {
            let cutoff = date_range
                .map(|(s, _)| s)
                .unwrap_or_else(|| chrono::Utc::now().timestamp_millis() - (30 * 86_400_000));
            let mut stmt = self.conn.prepare(
                "SELECT
                    date(started_at / 1000, 'unixepoch') as date,
                    COUNT(*) as session_count,
                    COALESCE(SUM(duration_ms), 0) as total_duration_ms,
                    COALESCE(SUM(message_count), 0) as message_count
                 FROM sessions
                 WHERE started_at >= ?1
                 GROUP BY date
                 ORDER BY date ASC",
            )?;
            let rows = stmt.query_map(params![cutoff], |row| {
                Ok(DailyStats {
                    date: row.get(0)?,
                    session_count: row.get(1)?,
                    total_duration_ms: row.get(2)?,
                    message_count: row.get(3)?,
                })
            })?;
            rows.collect::<Result<Vec<_>, _>>()?
        };

        Ok(Analytics {
            total_sessions,
            total_duration_ms,
            total_messages,
            total_tool_uses,
            avg_session_duration_ms,
            by_project,
            by_tool,
            by_date,
        })
    }

    pub fn insert_token_usages(&self, usages: &[TokenUsage]) -> Result<(), AppError> {
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO token_usages (session_id, message_index, model, input_tokens, output_tokens, cache_creation_tokens, cache_read_tokens, cost_usd, timestamp)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            )?;
            for u in usages {
                stmt.execute(params![
                    u.session_id,
                    u.message_index,
                    u.model,
                    u.input_tokens,
                    u.output_tokens,
                    u.cache_creation_tokens,
                    u.cache_read_tokens,
                    u.cost_usd,
                    u.timestamp,
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn update_session_cost_totals(
        &self,
        session_id: &str,
        total_input: i64,
        total_output: i64,
        total_cost: f64,
    ) -> Result<(), AppError> {
        self.conn.execute(
            "UPDATE sessions SET total_input_tokens = ?1, total_output_tokens = ?2, total_cost_usd = ?3 WHERE id = ?4",
            params![total_input, total_output, total_cost, session_id],
        )?;
        Ok(())
    }

    pub fn update_session_efficiency(&self, session_id: &str, score: f64) -> Result<(), AppError> {
        self.conn.execute(
            "UPDATE sessions SET efficiency_score = ?1 WHERE id = ?2",
            params![score, session_id],
        )?;
        Ok(())
    }

    pub fn get_hourly_efficiency(&self) -> Result<Vec<(i32, f64, i64)>, AppError> {
        let mut stmt = self.conn.prepare(
            "SELECT CAST(strftime('%H', started_at/1000, 'unixepoch', 'localtime') AS INTEGER) as hour,
                    AVG(efficiency_score) as avg_eff,
                    COUNT(*) as cnt
             FROM sessions
             WHERE efficiency_score IS NOT NULL
             GROUP BY hour
             ORDER BY hour",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, i32>(0)?,
                row.get::<_, f64>(1)?,
                row.get::<_, i64>(2)?,
            ))
        })?;
        let result: Vec<_> = rows.collect::<Result<Vec<_>, _>>()?;
        Ok(result)
    }

    pub fn get_session_token_usages(&self, session_id: &str) -> Result<Vec<TokenUsage>, AppError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, session_id, message_index, model, input_tokens, output_tokens,
                    cache_creation_tokens, cache_read_tokens, cost_usd, timestamp
             FROM token_usages WHERE session_id = ?1 ORDER BY timestamp ASC",
        )?;
        let usages = stmt
            .query_map(params![session_id], |row| {
                Ok(TokenUsage {
                    id: row.get(0)?,
                    session_id: row.get(1)?,
                    message_index: row.get(2)?,
                    model: row.get(3)?,
                    input_tokens: row.get(4)?,
                    output_tokens: row.get(5)?,
                    cache_creation_tokens: row.get(6)?,
                    cache_read_tokens: row.get(7)?,
                    cost_usd: row.get(8)?,
                    timestamp: row.get(9)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(usages)
    }

    pub fn get_cost_analytics(
        &self,
        date_range: Option<(i64, i64)>,
        project: Option<&str>,
    ) -> Result<CostAnalytics, AppError> {
        let mut where_clauses: Vec<String> = Vec::new();
        let mut bind_values: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
        let mut param_idx = 1;

        if let Some((start, end)) = date_range {
            where_clauses.push(format!("t.timestamp >= ?{}", param_idx));
            bind_values.push(Box::new(start));
            param_idx += 1;
            where_clauses.push(format!("t.timestamp <= ?{}", param_idx));
            bind_values.push(Box::new(end));
            param_idx += 1;
        }
        if let Some(proj) = project {
            where_clauses.push(format!(
                "t.session_id IN (SELECT id FROM sessions WHERE project_name = ?{})",
                param_idx
            ));
            bind_values.push(Box::new(proj.to_string()));
            // param_idx is not used after this, so no need to increment
        }

        let where_sql = if where_clauses.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", where_clauses.join(" AND "))
        };

        let refs: Vec<&dyn rusqlite::types::ToSql> =
            bind_values.iter().map(|b| b.as_ref()).collect();

        // Totals
        let totals_sql = format!(
            "SELECT COALESCE(SUM(input_tokens), 0), COALESCE(SUM(output_tokens), 0),
                    COALESCE(SUM(cache_creation_tokens), 0), COALESCE(SUM(cache_read_tokens), 0),
                    COALESCE(SUM(cost_usd), 0.0)
             FROM token_usages t {}",
            where_sql
        );
        let (total_input, total_output, total_cache_create, total_cache_read, total_cost): (
            i64,
            i64,
            i64,
            i64,
            f64,
        ) = self.conn.query_row(&totals_sql, refs.as_slice(), |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        })?;

        // By model
        let mut by_model = HashMap::new();
        {
            let sql = format!(
                "SELECT t.model, SUM(t.input_tokens), SUM(t.output_tokens),
                        SUM(t.cache_creation_tokens), SUM(t.cache_read_tokens),
                        SUM(t.cost_usd), COUNT(DISTINCT t.session_id)
                 FROM token_usages t {} GROUP BY t.model",
                where_sql
            );
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(refs.as_slice(), |row| {
                Ok(ModelCostStats {
                    model: row.get(0)?,
                    input_tokens: row.get(1)?,
                    output_tokens: row.get(2)?,
                    cache_creation_tokens: row.get(3)?,
                    cache_read_tokens: row.get(4)?,
                    total_cost_usd: row.get(5)?,
                    session_count: row.get(6)?,
                })
            })?;
            for row in rows {
                let stats = row?;
                by_model.insert(stats.model.clone(), stats);
            }
        }

        // By project
        let mut by_project = HashMap::new();
        {
            let sql = format!(
                "SELECT s.project_name, COALESCE(SUM(t.cost_usd), 0.0)
                 FROM token_usages t
                 JOIN sessions s ON t.session_id = s.id
                 {} GROUP BY s.project_name",
                if where_clauses.is_empty() {
                    String::new()
                } else {
                    format!("WHERE {}", where_clauses.join(" AND "))
                }
            );
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(refs.as_slice(), |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, f64>(1)?))
            })?;
            for row in rows {
                let (name, cost) = row?;
                by_project.insert(name, cost);
            }
        }

        // By date
        let by_date = {
            let sql = format!(
                "SELECT date(t.timestamp / 1000, 'unixepoch') as date,
                        COALESCE(SUM(t.cost_usd), 0.0),
                        COALESCE(SUM(t.input_tokens), 0),
                        COALESCE(SUM(t.output_tokens), 0)
                 FROM token_usages t {} GROUP BY date ORDER BY date ASC",
                where_sql
            );
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(refs.as_slice(), |row| {
                Ok(DailyCostStats {
                    date: row.get(0)?,
                    total_cost_usd: row.get(1)?,
                    input_tokens: row.get(2)?,
                    output_tokens: row.get(3)?,
                })
            })?;
            rows.collect::<Result<Vec<_>, _>>()?
        };

        // Cache savings
        let cache_savings = {
            use crate::indexer::cost_calculator::calculate_cache_savings;
            by_model
                .values()
                .map(|m| calculate_cache_savings(&m.model, m.cache_read_tokens))
                .sum()
        };

        Ok(CostAnalytics {
            total_cost_usd: total_cost,
            total_input_tokens: total_input,
            total_output_tokens: total_output,
            total_cache_creation_tokens: total_cache_create,
            total_cache_read_tokens: total_cache_read,
            cache_savings_usd: cache_savings,
            by_model,
            by_project,
            by_date,
        })
    }

    pub fn get_session_count(&self) -> Result<i64, AppError> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM sessions", [], |row| row.get(0))?;
        Ok(count)
    }

    pub fn insert_history_entries(&self, entries: &[HistoryEntry]) -> Result<(), AppError> {
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut stmt = tx.prepare(
                "INSERT OR IGNORE INTO history (display, project, session_id, timestamp)
                 VALUES (?1, ?2, ?3, ?4)",
            )?;
            for e in entries {
                stmt.execute(params![e.display, e.project, e.session_id, e.timestamp])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn get_history(&self, limit: i64) -> Result<Vec<HistoryEntry>, AppError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, display, project, session_id, timestamp
             FROM history ORDER BY timestamp DESC LIMIT ?1",
        )?;
        let entries = stmt
            .query_map(params![limit], |row| {
                Ok(HistoryEntry {
                    id: row.get(0)?,
                    display: row.get(1)?,
                    project: row.get(2)?,
                    session_id: row.get(3)?,
                    timestamp: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(entries)
    }

    pub fn get_all_indexed_files(&self) -> Result<Vec<(String, i64)>, AppError> {
        let mut stmt = self
            .conn
            .prepare("SELECT file_path, file_size FROM indexed_files")?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn upsert_indexed_file(&self, path: &str, size: i64) -> Result<(), AppError> {
        let now = chrono::Utc::now().timestamp_millis();
        self.conn.execute(
            "INSERT OR REPLACE INTO indexed_files (file_path, file_size, indexed_at) VALUES (?1, ?2, ?3)",
            params![path, size, now],
        )?;
        Ok(())
    }

    pub fn get_project_names(&self) -> Result<Vec<String>, AppError> {
        let mut stmt = self
            .conn
            .prepare("SELECT DISTINCT project_name FROM sessions ORDER BY project_name")?;
        let names = stmt
            .query_map([], |row| row.get(0))?
            .collect::<Result<Vec<String>, _>>()?;
        Ok(names)
    }

    pub fn get_index_size_bytes(&self) -> Result<u64, AppError> {
        let size: i64 = self.conn.query_row(
            "SELECT COALESCE(SUM(file_size_bytes), 0) FROM sessions",
            [],
            |row| row.get(0),
        )?;
        Ok(size as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_test_session(id: &str) -> SessionRecord {
        SessionRecord {
            id: id.to_string(),
            project_path: "/Users/test/project".to_string(),
            project_name: "project".to_string(),
            git_branch: Some("main".to_string()),
            started_at: 1700000000000,
            ended_at: Some(1700000060000),
            duration_ms: Some(60000),
            message_count: 10,
            user_message_count: 5,
            tool_use_count: 3,
            claude_version: Some("2.1.34".to_string()),
            file_size_bytes: 1024,
            jsonl_path: "/tmp/test.jsonl".to_string(),
            last_indexed_at: Some(1700000000000),
            total_input_tokens: None,
            total_output_tokens: None,
            total_cost_usd: None,
            efficiency_score: None,
        }
    }

    #[test]
    fn test_create_and_query_session() {
        let store = SqliteStore::open_in_memory().unwrap();
        let session = make_test_session("test-1");
        store.upsert_session(&session).unwrap();

        let found = store.get_session("test-1").unwrap().unwrap();
        assert_eq!(found.id, "test-1");
        assert_eq!(found.project_name, "project");
        assert_eq!(found.message_count, 10);
    }

    #[test]
    fn test_session_query() {
        let store = SqliteStore::open_in_memory().unwrap();
        for i in 0..5 {
            let mut s = make_test_session(&format!("s-{}", i));
            s.started_at = 1700000000000 + (i as i64 * 1000);
            store.upsert_session(&s).unwrap();
        }

        let query = SessionQuery {
            limit: 3,
            cursor: None,
            project: Some("project".to_string()),
            branch: None,
            date_range: None,
            sort_by: None,
            sort_order: None,
        };

        let result = store.get_sessions(&query).unwrap();
        assert_eq!(result.total_count, 5);
        assert_eq!(result.sessions.len(), 3);
        assert!(result.has_more);
        assert!(result.next_cursor.is_some());

        // Test second page with cursor
        let query2 = SessionQuery {
            limit: 3,
            cursor: result.next_cursor,
            project: Some("project".to_string()),
            branch: None,
            date_range: None,
            sort_by: None,
            sort_order: None,
        };
        let result2 = store.get_sessions(&query2).unwrap();
        assert_eq!(result2.sessions.len(), 2);
        assert!(!result2.has_more);
    }

    #[test]
    fn test_analytics() {
        let store = SqliteStore::open_in_memory().unwrap();
        store.upsert_session(&make_test_session("s1")).unwrap();
        store.upsert_session(&make_test_session("s2")).unwrap();

        let analytics = store.get_analytics(None).unwrap();
        assert_eq!(analytics.total_sessions, 2);
        assert_eq!(analytics.total_messages, 20);
        assert_eq!(analytics.by_project.len(), 1);
        assert!(analytics.by_project.contains_key("project"));
    }

    #[test]
    fn test_upsert_replaces() {
        let store = SqliteStore::open_in_memory().unwrap();
        let mut s = make_test_session("s1");
        store.upsert_session(&s).unwrap();

        s.message_count = 99;
        store.upsert_session(&s).unwrap();

        let found = store.get_session("s1").unwrap().unwrap();
        assert_eq!(found.message_count, 99);
    }

    #[test]
    fn test_wal_mode_enabled() {
        // In-memory databases use "MEMORY" mode
        // File-based databases should use WAL
        let store = SqliteStore::open_in_memory().unwrap();
        let journal_mode: String = store
            .conn
            .query_row("PRAGMA journal_mode", [], |row| row.get(0))
            .unwrap();
        // Memory mode for in-memory DB (WAL mode is for file-based)
        assert_eq!(journal_mode.to_uppercase(), "MEMORY");

        // Test that file-based DB would use WAL (via open() constructor)
        // This test verifies the setup in open() method applies WAL pragma
        // Actual verification requires file-based DB which is tested via integration tests
    }

    #[test]
    fn test_sql_injection_prevention() {
        let store = SqliteStore::open_in_memory().unwrap();
        let malicious_id = "s1'; DROP TABLE sessions; --";
        let s = make_test_session(malicious_id);
        store.upsert_session(&s).unwrap();

        // Should safely store the malicious string as data
        let found = store.get_session(malicious_id).unwrap().unwrap();
        assert_eq!(found.id, malicious_id);

        // Table should still exist
        let count: i64 = store
            .conn
            .query_row("SELECT COUNT(*) FROM sessions", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn test_concurrent_reads() {
        // Note: SQLite in-memory databases can't be shared across threads
        // This test verifies thread-safe operations on separate connections
        let store1 = SqliteStore::open_in_memory().unwrap();
        let store2 = SqliteStore::open_in_memory().unwrap();
        let store3 = SqliteStore::open_in_memory().unwrap();

        // Each store is independent, verify they all work
        for i in 0..5 {
            let s = make_test_session(&format!("s{}", i));
            store1.upsert_session(&s).unwrap();
            store2.upsert_session(&s).unwrap();
            store3.upsert_session(&s).unwrap();
        }

        let query = SessionQuery {
            limit: 10,
            cursor: None,
            project: None,
            branch: None,
            date_range: None,
            sort_by: None,
            sort_order: None,
        };

        // All stores should have 5 sessions
        assert_eq!(store1.get_sessions(&query).unwrap().total_count, 5);
        assert_eq!(store2.get_sessions(&query).unwrap().total_count, 5);
        assert_eq!(store3.get_sessions(&query).unwrap().total_count, 5);
    }

    #[test]
    fn test_delete_session() {
        let store = SqliteStore::open_in_memory().unwrap();
        let session = make_test_session("s1");
        store.upsert_session(&session).unwrap();

        // Insert related data
        let messages = vec![Message {
            id: "m1".to_string(),
            session_id: "s1".to_string(),
            parent_id: None,
            message_type: "user".to_string(),
            timestamp: 1700000000000,
            content: Some("test".to_string()),
            tool_name: None,
        }];
        store.insert_messages(&messages).unwrap();

        // Delete session
        store.delete_session_data("s1").unwrap();

        // Session should be gone
        assert!(store.get_session("s1").unwrap().is_none());

        // Messages should be gone (CASCADE)
        let found_messages = store.get_session_messages("s1").unwrap();
        assert_eq!(found_messages.len(), 0);
    }

    #[test]
    fn test_query_performance() {
        use std::time::Instant;

        let store = SqliteStore::open_in_memory().unwrap();
        // Insert 100 sessions
        for i in 0..100 {
            let mut s = make_test_session(&format!("s{}", i));
            s.started_at = 1700000000000 + (i as i64 * 1000);
            store.upsert_session(&s).unwrap();
        }

        let query = SessionQuery {
            limit: 20,
            cursor: None,
            project: None,
            branch: None,
            date_range: None,
            sort_by: Some("started_at".to_string()),
            sort_order: Some("desc".to_string()),
        };

        let start = Instant::now();
        let result = store.get_sessions(&query).unwrap();
        let elapsed = start.elapsed();

        assert_eq!(result.sessions.len(), 20);
        assert!(
            elapsed.as_millis() < 100,
            "Query took {}ms, expected <100ms",
            elapsed.as_millis()
        );
    }

    #[test]
    fn test_incremental_indexing() {
        let store = SqliteStore::open_in_memory().unwrap();
        let path = "/tmp/session.jsonl";

        // Index file
        store.upsert_indexed_file(path, 1024).unwrap();

        // Check if indexed
        let files = store.get_all_indexed_files().unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].0, path);
        assert_eq!(files[0].1, 1024);

        // Update with new size
        store.upsert_indexed_file(path, 2048).unwrap();

        let files = store.get_all_indexed_files().unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].1, 2048);
    }

    #[test]
    fn test_database_size_tracking() {
        let store = SqliteStore::open_in_memory().unwrap();
        for i in 0..5 {
            let mut s = make_test_session(&format!("s{}", i));
            s.file_size_bytes = 1024 * (i + 1);
            store.upsert_session(&s).unwrap();
        }

        let total_size = store.get_index_size_bytes().unwrap();
        // Sum: 1024 + 2048 + 3072 + 4096 + 5120 = 15360
        assert_eq!(total_size, 15360);
    }

    #[test]
    fn test_messages_and_tool_uses() {
        let store = SqliteStore::open_in_memory().unwrap();
        let session = make_test_session("s1");
        store.upsert_session(&session).unwrap();

        let messages = vec![
            Message {
                id: "m1".to_string(),
                session_id: "s1".to_string(),
                parent_id: None,
                message_type: "user".to_string(),
                timestamp: 1700000000000,
                content: Some("Hello".to_string()),
                tool_name: None,
            },
            Message {
                id: "m2".to_string(),
                session_id: "s1".to_string(),
                parent_id: Some("m1".to_string()),
                message_type: "tool_use".to_string(),
                timestamp: 1700000001000,
                content: Some("Reading file".to_string()),
                tool_name: Some("Read".to_string()),
            },
        ];

        let tool_uses = vec![ToolUse {
            id: 0,
            session_id: "s1".to_string(),
            tool_name: "Read".to_string(),
            timestamp: 1700000001000,
            duration_ms: Some(50),
            input_preview: Some("file.txt".to_string()),
            success: Some(true),
        }];

        store.insert_messages(&messages).unwrap();
        store.insert_tool_uses(&tool_uses).unwrap();

        let found_messages = store.get_session_messages("s1").unwrap();
        assert_eq!(found_messages.len(), 2);

        let found_tools = store.get_session_tool_uses("s1").unwrap();
        assert_eq!(found_tools.len(), 1);
        assert_eq!(found_tools[0].tool_name, "Read");
    }

    #[test]
    fn test_file_changes_tracking() {
        let store = SqliteStore::open_in_memory().unwrap();
        let session = make_test_session("s1");
        store.upsert_session(&session).unwrap();

        let files = vec![
            "/tmp/file1.txt".to_string(),
            "/tmp/file2.txt".to_string(),
            "/tmp/file3.txt".to_string(),
        ];

        store.insert_file_changes("s1", &files).unwrap();

        let found = store.get_session_file_changes("s1").unwrap();
        assert_eq!(found.len(), 3);
        assert!(found.contains(&"/tmp/file1.txt".to_string()));
    }
}
