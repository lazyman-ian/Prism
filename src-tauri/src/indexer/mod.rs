pub mod cost_calculator;
pub mod efficiency;
pub mod file_watcher;
pub mod jsonl_parser;
pub mod search_index;
pub mod sqlite_store;

use std::collections::HashMap;
use std::path::Path;
use std::time::Instant;

use log::info;
use walkdir::WalkDir;

use crate::models::*;
use crate::utils::paths;

pub use jsonl_parser::parse_jsonl_file;
pub use search_index::SearchIndex;
pub use sqlite_store::SqliteStore;

pub struct Indexer {
    pub store: SqliteStore,
    pub search: SearchIndex,
}

impl Indexer {
    pub fn new() -> Result<Self, AppError> {
        let db_path = paths::sqlite_db_path()?;
        let search_dir = paths::tantivy_index_dir()?;

        let store = SqliteStore::open(&db_path)?;
        let search = SearchIndex::open(&search_dir)?;

        Ok(Indexer { store, search })
    }

    #[allow(dead_code)]
    pub fn with_data_dir(data_dir: &Path) -> Result<Self, AppError> {
        let db_path = data_dir.join("index.db");
        let search_dir = data_dir.join("search_index");
        std::fs::create_dir_all(&search_dir)?;

        let store = SqliteStore::open(&db_path)?;
        let search = SearchIndex::open(&search_dir)?;

        Ok(Indexer { store, search })
    }

    pub fn index_all_sessions(
        &self,
        progress_callback: Option<&dyn Fn(IndexProgress)>,
    ) -> Result<IndexStats, AppError> {
        let start = Instant::now();
        let projects_dir = paths::claude_projects_dir()?;

        if !projects_dir.exists() {
            return Ok(IndexStats {
                total_sessions: 0,
                indexed_sessions: 0,
                failed_sessions: 0,
                duration_ms: 0,
                errors: vec![],
            });
        }

        // Collect all JSONL files first (for progress tracking)
        let all_files: Vec<_> = WalkDir::new(&projects_dir)
            .follow_links(true)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_file() && paths::is_session_file(e.path()))
            .collect();

        let total_files = all_files.len();

        // Build a map of already-indexed files for incremental indexing
        let existing = self.store.get_all_indexed_files()?;
        let existing_map: HashMap<String, i64> = existing.into_iter().collect();

        let search_writer = self.search.create_writer()?;
        let mut indexed_count = 0i64;
        let mut failed_count = 0i64;
        let mut errors = Vec::new();
        let mut last_progress_pct = 0u8;

        for (i, entry) in all_files.iter().enumerate() {
            let path = entry.path();
            let path_str = path.to_string_lossy().to_string();

            // Emit progress every 10%
            if let Some(cb) = &progress_callback {
                let pct = if total_files > 0 {
                    ((i * 100) / total_files) as u8
                } else {
                    0
                };
                if pct >= last_progress_pct + 10 || i == 0 {
                    cb(IndexProgress {
                        total: total_files,
                        current: i,
                        percent: pct,
                        message: format!("Indexing {}/{} files...", i, total_files),
                    });
                    last_progress_pct = pct;
                }
            }

            // Skip if already indexed and file size unchanged
            let current_size = entry.metadata().map(|m| m.len() as i64).unwrap_or(0);
            if let Some(&old_size) = existing_map.get(&path_str) {
                if old_size == current_size {
                    continue;
                }
            }

            match parse_jsonl_file(path) {
                Ok(parsed) => {
                    self.store.delete_session_data(&parsed.session.id)?;
                    self.store.upsert_session(&parsed.session)?;
                    self.store.insert_messages(&parsed.messages)?;
                    self.store.insert_tool_uses(&parsed.tool_uses)?;
                    self.store
                        .insert_file_changes(&parsed.session.id, &parsed.file_changes)?;

                    let usages_with_cost: Vec<_> = parsed
                        .token_usages
                        .into_iter()
                        .map(|mut tu| {
                            tu.cost_usd = cost_calculator::calculate_cost(
                                &tu.model,
                                tu.input_tokens,
                                tu.output_tokens,
                                tu.cache_creation_tokens,
                                tu.cache_read_tokens,
                            );
                            tu
                        })
                        .collect();
                    if !usages_with_cost.is_empty() {
                        self.store.insert_token_usages(&usages_with_cost)?;
                        let total_input: i64 =
                            usages_with_cost.iter().map(|u| u.input_tokens).sum();
                        let total_output: i64 =
                            usages_with_cost.iter().map(|u| u.output_tokens).sum();
                        let total_cost: f64 = usages_with_cost.iter().map(|u| u.cost_usd).sum();
                        self.store.update_session_cost_totals(
                            &parsed.session.id,
                            total_input,
                            total_output,
                            total_cost,
                        )?;
                    }

                    let eff = efficiency::calculate_efficiency(
                        &parsed.session.id,
                        parsed.session.message_count,
                        parsed.session.user_message_count,
                        parsed.session.duration_ms,
                        &usages_with_cost,
                        &parsed.tool_uses,
                    );
                    self.store
                        .update_session_efficiency(&parsed.session.id, eff.overall_score)?;

                    self.store.upsert_indexed_file(&path_str, current_size)?;

                    self.search.add_session(
                        &search_writer,
                        &parsed.session.id,
                        &parsed.session.project_name,
                        &parsed.text_content,
                        parsed.session.started_at,
                    )?;

                    indexed_count += 1;
                }
                Err(e) => {
                    let err_msg = format!("Failed to parse {}: {}", path.display(), e);
                    log::warn!("{}", err_msg);
                    errors.push(err_msg);
                    failed_count += 1;
                }
            }
        }

        self.search.commit_writer(search_writer)?;

        // Index history
        if let Err(e) = self.index_history() {
            log::warn!("Failed to index history: {}", e);
        }

        // Final progress
        if let Some(cb) = &progress_callback {
            cb(IndexProgress {
                total: total_files,
                current: total_files,
                percent: 100,
                message: "Indexing complete".to_string(),
            });
        }

        let duration = start.elapsed().as_millis() as u64;
        let total_sessions = self.store.get_session_count()?;

        info!(
            "Indexing complete: {}/{} files indexed ({} failed) in {}ms",
            indexed_count, total_files, failed_count, duration
        );

        Ok(IndexStats {
            total_sessions,
            indexed_sessions: indexed_count,
            failed_sessions: failed_count,
            duration_ms: duration,
            errors,
        })
    }

    pub fn index_single_file(&self, path: &Path) -> Result<(), AppError> {
        let parsed = parse_jsonl_file(path)?;

        self.store.delete_session_data(&parsed.session.id)?;
        self.store.upsert_session(&parsed.session)?;
        self.store.insert_messages(&parsed.messages)?;
        self.store.insert_tool_uses(&parsed.tool_uses)?;
        self.store
            .insert_file_changes(&parsed.session.id, &parsed.file_changes)?;

        let usages_with_cost: Vec<_> = parsed
            .token_usages
            .into_iter()
            .map(|mut tu| {
                tu.cost_usd = cost_calculator::calculate_cost(
                    &tu.model,
                    tu.input_tokens,
                    tu.output_tokens,
                    tu.cache_creation_tokens,
                    tu.cache_read_tokens,
                );
                tu
            })
            .collect();
        if !usages_with_cost.is_empty() {
            self.store.insert_token_usages(&usages_with_cost)?;
            let total_input: i64 = usages_with_cost.iter().map(|u| u.input_tokens).sum();
            let total_output: i64 = usages_with_cost.iter().map(|u| u.output_tokens).sum();
            let total_cost: f64 = usages_with_cost.iter().map(|u| u.cost_usd).sum();
            self.store.update_session_cost_totals(
                &parsed.session.id,
                total_input,
                total_output,
                total_cost,
            )?;
        }

        let eff = efficiency::calculate_efficiency(
            &parsed.session.id,
            parsed.session.message_count,
            parsed.session.user_message_count,
            parsed.session.duration_ms,
            &usages_with_cost,
            &parsed.tool_uses,
        );
        self.store
            .update_session_efficiency(&parsed.session.id, eff.overall_score)?;

        let writer = self.search.create_writer()?;
        self.search.add_session(
            &writer,
            &parsed.session.id,
            &parsed.session.project_name,
            &parsed.text_content,
            parsed.session.started_at,
        )?;
        self.search.commit_writer(writer)?;

        Ok(())
    }

    fn index_history(&self) -> Result<(), AppError> {
        let history_path = paths::claude_history_path()?;
        if !history_path.exists() {
            return Ok(());
        }

        let file = std::fs::File::open(&history_path)?;
        let reader = std::io::BufReader::new(file);
        let mut entries = Vec::new();

        use std::io::BufRead;
        for line in reader.lines() {
            let line = match line {
                Ok(l) => l,
                Err(_) => continue,
            };
            if line.trim().is_empty() {
                continue;
            }
            let value: serde_json::Value = match serde_json::from_str(&line) {
                Ok(v) => v,
                Err(_) => continue,
            };

            let display = value
                .get("display")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let project = value
                .get("project")
                .and_then(|v| v.as_str())
                .map(String::from);
            let session_id = value
                .get("sessionId")
                .and_then(|v| v.as_str())
                .map(String::from);
            let timestamp = value.get("timestamp").and_then(|v| v.as_i64()).unwrap_or(0);

            entries.push(HistoryEntry {
                id: 0,
                display,
                project,
                session_id,
                timestamp,
            });
        }

        self.store.insert_history_entries(&entries)?;
        Ok(())
    }
}
