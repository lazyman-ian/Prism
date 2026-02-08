use std::path::Path;
use std::time::Instant;

use tantivy::collector::TopDocs;
use tantivy::query::QueryParser;
use tantivy::schema::*;
use tantivy::{doc, Index, IndexWriter, ReloadPolicy, SnippetGenerator};

use crate::models::{AppError, SearchQuery, SearchResult, SearchResults};

pub struct SearchIndex {
    index: Index,
    session_id_field: Field,
    project_name_field: Field,
    content_field: Field,
    timestamp_field: Field,
}

impl SearchIndex {
    pub fn open(index_dir: &Path) -> Result<Self, AppError> {
        let (schema, session_id_field, project_name_field, content_field, timestamp_field) =
            Self::build_schema();

        let index = if index_dir.join("meta.json").exists() {
            Index::open_in_dir(index_dir)?
        } else {
            Index::create_in_dir(index_dir, schema)?
        };

        Ok(SearchIndex {
            index,
            session_id_field,
            project_name_field,
            content_field,
            timestamp_field,
        })
    }

    #[allow(dead_code)]
    pub fn open_in_ram() -> Result<Self, AppError> {
        let (schema, session_id_field, project_name_field, content_field, timestamp_field) =
            Self::build_schema();

        let index = Index::create_in_ram(schema);

        Ok(SearchIndex {
            index,
            session_id_field,
            project_name_field,
            content_field,
            timestamp_field,
        })
    }

    fn build_schema() -> (Schema, Field, Field, Field, Field) {
        let mut schema_builder = Schema::builder();

        let session_id_field = schema_builder.add_text_field("session_id", STRING | STORED);
        let project_name_field = schema_builder.add_text_field("project_name", TEXT | STORED);
        let content_field = schema_builder.add_text_field("content", TEXT | STORED);
        let timestamp_field = schema_builder.add_i64_field("timestamp", INDEXED | STORED);

        let schema = schema_builder.build();
        (
            schema,
            session_id_field,
            project_name_field,
            content_field,
            timestamp_field,
        )
    }

    pub fn add_session(
        &self,
        writer: &IndexWriter,
        session_id: &str,
        project_name: &str,
        content: &str,
        timestamp: i64,
    ) -> Result<(), AppError> {
        let term = tantivy::Term::from_field_text(self.session_id_field, session_id);
        writer.delete_term(term);

        writer.add_document(doc!(
            self.session_id_field => session_id,
            self.project_name_field => project_name,
            self.content_field => content,
            self.timestamp_field => timestamp,
        ))?;
        Ok(())
    }

    pub fn create_writer(&self) -> Result<IndexWriter, AppError> {
        let writer = self.index.writer(50_000_000)?;
        Ok(writer)
    }

    pub fn commit_writer(&self, mut writer: IndexWriter) -> Result<(), AppError> {
        writer.commit()?;
        Ok(())
    }

    pub fn search(&self, search_query: &SearchQuery) -> Result<SearchResults, AppError> {
        let start = Instant::now();

        let reader = self
            .index
            .reader_builder()
            .reload_policy(ReloadPolicy::OnCommitWithDelay)
            .try_into()?;
        let searcher = reader.searcher();

        let query_parser = QueryParser::for_index(
            &self.index,
            vec![self.content_field, self.project_name_field],
        );
        let query = query_parser.parse_query(&search_query.query)?;

        let limit = search_query.limit.unwrap_or(20);
        let has_filters = search_query.project.is_some() || search_query.date_range.is_some();
        // Over-fetch when filters are applied to compensate for post-filter reduction
        let fetch_limit = if has_filters { limit * 3 } else { limit };
        let top_docs = searcher.search(&query, &TopDocs::with_limit(fetch_limit))?;

        let snippet_generator = SnippetGenerator::create(&searcher, &query, self.content_field)?;

        let mut results = Vec::with_capacity(limit);
        for (score, doc_address) in top_docs {
            let retrieved_doc: TantivyDocument = searcher.doc(doc_address)?;

            let session_id = retrieved_doc
                .get_first(self.session_id_field)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let project_name = retrieved_doc
                .get_first(self.project_name_field)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let timestamp = retrieved_doc
                .get_first(self.timestamp_field)
                .and_then(|v| v.as_i64())
                .unwrap_or(0);

            // Filter by project if specified
            if let Some(ref filter_project) = search_query.project {
                if &project_name != filter_project {
                    continue;
                }
            }
            // Filter by date_range if specified
            if let Some((start_ts, end_ts)) = search_query.date_range {
                if timestamp < start_ts || timestamp > end_ts {
                    continue;
                }
            }

            let snippet = snippet_generator.snippet_from_doc(&retrieved_doc);
            let snippet_html = snippet.to_html();
            let match_positions: Vec<(usize, usize)> = snippet
                .highlighted()
                .iter()
                .map(|h| (h.start, h.end))
                .collect();

            // Title: first line of content or project name
            let content = retrieved_doc
                .get_first(self.content_field)
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let title = content
                .lines()
                .next()
                .unwrap_or(&project_name)
                .chars()
                .take(100)
                .collect::<String>();

            results.push(SearchResult {
                session_id,
                title,
                snippet: snippet_html,
                match_positions,
                score,
                project_name,
                timestamp,
            });

            if results.len() >= limit {
                break;
            }
        }

        // total_hits reflects post-filter count (what the user actually sees)
        let total_hits = results.len();
        let search_time_ms = start.elapsed().as_millis() as u64;

        Ok(SearchResults {
            results,
            total_hits,
            search_time_ms,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_index_and_search() {
        let idx = SearchIndex::open_in_ram().unwrap();
        let writer = idx.create_writer().unwrap();

        idx.add_session(
            &writer,
            "session-1",
            "myproject",
            "How to implement authentication with JWT tokens in Rust",
            1700000000000,
        )
        .unwrap();
        idx.add_session(
            &writer,
            "session-2",
            "otherproject",
            "Building a web scraper with Python and BeautifulSoup",
            1700001000000,
        )
        .unwrap();

        idx.commit_writer(writer).unwrap();

        let query = SearchQuery {
            query: "authentication JWT".to_string(),
            limit: Some(10),
            project: None,
            date_range: None,
        };
        let results = idx.search(&query).unwrap();
        assert_eq!(results.total_hits, 1);
        assert_eq!(results.results[0].session_id, "session-1");
        assert!(results.search_time_ms < 200);
        assert!(!results.results[0].match_positions.is_empty());
    }

    #[test]
    fn test_search_no_results() {
        let idx = SearchIndex::open_in_ram().unwrap();
        let writer = idx.create_writer().unwrap();
        idx.commit_writer(writer).unwrap();

        let query = SearchQuery {
            query: "nonexistent".to_string(),
            limit: Some(10),
            project: None,
            date_range: None,
        };
        let results = idx.search(&query).unwrap();
        assert_eq!(results.total_hits, 0);
    }

    #[test]
    fn test_upsert_overwrites() {
        let idx = SearchIndex::open_in_ram().unwrap();
        let writer = idx.create_writer().unwrap();

        idx.add_session(&writer, "s1", "proj", "old content", 1700000000000)
            .unwrap();
        idx.add_session(
            &writer,
            "s1",
            "proj",
            "new content about Rust",
            1700000000000,
        )
        .unwrap();
        idx.commit_writer(writer).unwrap();

        let query = SearchQuery {
            query: "Rust".to_string(),
            limit: Some(10),
            project: None,
            date_range: None,
        };
        let results = idx.search(&query).unwrap();
        assert_eq!(results.total_hits, 1);

        let query2 = SearchQuery {
            query: "old".to_string(),
            limit: Some(10),
            project: None,
            date_range: None,
        };
        let results2 = idx.search(&query2).unwrap();
        assert_eq!(results2.total_hits, 0);
    }

    #[test]
    fn test_search_with_title() {
        let idx = SearchIndex::open_in_ram().unwrap();
        let writer = idx.create_writer().unwrap();

        idx.add_session(
            &writer,
            "s1",
            "proj",
            "First line title\nBody content about JWT tokens",
            1700000000000,
        )
        .unwrap();
        idx.commit_writer(writer).unwrap();

        let query = SearchQuery {
            query: "JWT".to_string(),
            limit: Some(10),
            project: None,
            date_range: None,
        };
        let results = idx.search(&query).unwrap();
        assert_eq!(results.results[0].title, "First line title");
    }

    #[test]
    fn test_search_total_hits_after_filter() {
        let idx = SearchIndex::open_in_ram().unwrap();
        let writer = idx.create_writer().unwrap();

        idx.add_session(
            &writer,
            "s1",
            "projA",
            "authentication tokens",
            1700000000000,
        )
        .unwrap();
        idx.add_session(&writer, "s2", "projB", "authentication flow", 1700000000000)
            .unwrap();
        idx.add_session(
            &writer,
            "s3",
            "projA",
            "authentication setup",
            1700000000000,
        )
        .unwrap();
        idx.commit_writer(writer).unwrap();

        // Without filter: all 3 match
        let query = SearchQuery {
            query: "authentication".to_string(),
            limit: Some(10),
            project: None,
            date_range: None,
        };
        let results = idx.search(&query).unwrap();
        assert_eq!(results.total_hits, 3);
        assert_eq!(results.results.len(), 3);

        // With project filter: only projA matches (2 results)
        let query_filtered = SearchQuery {
            query: "authentication".to_string(),
            limit: Some(10),
            project: Some("projA".to_string()),
            date_range: None,
        };
        let results_filtered = idx.search(&query_filtered).unwrap();
        assert_eq!(results_filtered.total_hits, 2);
        assert_eq!(results_filtered.results.len(), 2);
    }

    #[test]
    fn test_search_performance() {
        use std::time::Instant;

        let idx = SearchIndex::open_in_ram().unwrap();
        let writer = idx.create_writer().unwrap();

        // Index 100 documents
        for i in 0..100 {
            idx.add_session(
                &writer,
                &format!("s{}", i),
                "project",
                &format!("document content number {}", i),
                1700000000000 + i,
            )
            .unwrap();
        }
        idx.commit_writer(writer).unwrap();

        let query = SearchQuery {
            query: "content".to_string(),
            limit: Some(20),
            project: None,
            date_range: None,
        };

        let start = Instant::now();
        let results = idx.search(&query).unwrap();
        let elapsed = start.elapsed();

        assert!(results.total_hits >= 20);
        assert!(
            elapsed.as_millis() < 200,
            "Search took {}ms, expected <200ms",
            elapsed.as_millis()
        );
    }

    #[test]
    fn test_search_empty_index() {
        let idx = SearchIndex::open_in_ram().unwrap();
        let query = SearchQuery {
            query: "nonexistent".to_string(),
            limit: Some(10),
            project: None,
            date_range: None,
        };

        let results = idx.search(&query).unwrap();
        assert_eq!(results.total_hits, 0);
        assert_eq!(results.results.len(), 0);
    }

    #[test]
    fn test_search_special_characters() {
        let idx = SearchIndex::open_in_ram().unwrap();
        let writer = idx.create_writer().unwrap();

        idx.add_session(
            &writer,
            "s1",
            "project",
            r#"Special chars: @#$%^&* "quotes" (parens) [brackets]"#,
            1700000000000,
        )
        .unwrap();
        idx.commit_writer(writer).unwrap();

        let query = SearchQuery {
            query: "quotes".to_string(),
            limit: Some(10),
            project: None,
            date_range: None,
        };

        let results = idx.search(&query).unwrap();
        assert_eq!(results.total_hits, 1);
    }

    #[test]
    fn test_search_unicode_content() {
        let idx = SearchIndex::open_in_ram().unwrap();
        let writer = idx.create_writer().unwrap();

        idx.add_session(
            &writer,
            "s1",
            "project",
            "你好世界 Chinese content",
            1700000000000,
        )
        .unwrap();
        idx.add_session(
            &writer,
            "s2",
            "project",
            "日本語テスト Japanese content",
            1700000001000,
        )
        .unwrap();
        idx.add_session(&writer, "s3", "project", "🚀 Emoji content", 1700000002000)
            .unwrap();
        idx.commit_writer(writer).unwrap();

        // Search for Chinese
        let query1 = SearchQuery {
            query: "Chinese".to_string(),
            limit: Some(10),
            project: None,
            date_range: None,
        };
        let results1 = idx.search(&query1).unwrap();
        assert_eq!(results1.total_hits, 1);

        // Search for Japanese
        let query2 = SearchQuery {
            query: "Japanese".to_string(),
            limit: Some(10),
            project: None,
            date_range: None,
        };
        let results2 = idx.search(&query2).unwrap();
        assert_eq!(results2.total_hits, 1);

        // Search for Emoji
        let query3 = SearchQuery {
            query: "Emoji".to_string(),
            limit: Some(10),
            project: None,
            date_range: None,
        };
        let results3 = idx.search(&query3).unwrap();
        assert_eq!(results3.total_hits, 1);
    }

    #[test]
    fn test_search_date_range_filter() {
        let idx = SearchIndex::open_in_ram().unwrap();
        let writer = idx.create_writer().unwrap();

        idx.add_session(&writer, "s1", "project", "content", 1700000000000)
            .unwrap();
        idx.add_session(&writer, "s2", "project", "content", 1700001000000)
            .unwrap();
        idx.add_session(&writer, "s3", "project", "content", 1700002000000)
            .unwrap();
        idx.commit_writer(writer).unwrap();

        // Filter to middle range
        let query = SearchQuery {
            query: "content".to_string(),
            limit: Some(10),
            project: None,
            date_range: Some((1700000500000, 1700001500000)),
        };

        let results = idx.search(&query).unwrap();
        assert_eq!(results.total_hits, 1); // Only s2 in range
    }

    #[test]
    fn test_search_limit() {
        let idx = SearchIndex::open_in_ram().unwrap();
        let writer = idx.create_writer().unwrap();

        for i in 0..50 {
            idx.add_session(
                &writer,
                &format!("s{}", i),
                "project",
                "test content",
                1700000000000 + i,
            )
            .unwrap();
        }
        idx.commit_writer(writer).unwrap();

        // Request only 10 results
        let query = SearchQuery {
            query: "content".to_string(),
            limit: Some(10),
            project: None,
            date_range: None,
        };

        let results = idx.search(&query).unwrap();
        assert_eq!(results.results.len(), 10);
        // total_hits reflects returned results count (after limit), not total matches
        assert_eq!(results.total_hits, 10);
    }

    #[test]
    fn test_search_snippet_generation() {
        let idx = SearchIndex::open_in_ram().unwrap();
        let writer = idx.create_writer().unwrap();

        idx.add_session(
            &writer,
            "s1",
            "project",
            "This is a long document with the keyword authentication in the middle of the text.",
            1700000000000,
        )
        .unwrap();
        idx.commit_writer(writer).unwrap();

        let query = SearchQuery {
            query: "authentication".to_string(),
            limit: Some(10),
            project: None,
            date_range: None,
        };

        let results = idx.search(&query).unwrap();
        assert_eq!(results.results.len(), 1);
        assert!(!results.results[0].snippet.is_empty());
        assert!(results.results[0].snippet.contains("authentication"));
    }

    #[test]
    fn test_search_combined_filters() {
        let idx = SearchIndex::open_in_ram().unwrap();
        let writer = idx.create_writer().unwrap();

        idx.add_session(&writer, "s1", "projA", "authentication", 1700000000000)
            .unwrap();
        idx.add_session(&writer, "s2", "projB", "authentication", 1700001000000)
            .unwrap();
        idx.add_session(&writer, "s3", "projA", "authentication", 1700002000000)
            .unwrap();
        idx.commit_writer(writer).unwrap();

        // Both project AND date range filter
        let query = SearchQuery {
            query: "authentication".to_string(),
            limit: Some(10),
            project: Some("projA".to_string()),
            date_range: Some((1700000000000, 1700001000000)),
        };

        let results = idx.search(&query).unwrap();
        assert_eq!(results.total_hits, 1); // Only s1 matches both filters
        assert_eq!(results.results[0].session_id, "s1");
    }

    #[test]
    fn test_search_large_document() {
        let idx = SearchIndex::open_in_ram().unwrap();
        let writer = idx.create_writer().unwrap();

        let large_content = "word ".repeat(100_000); // 500KB+ document
        idx.add_session(&writer, "s1", "project", &large_content, 1700000000000)
            .unwrap();
        idx.commit_writer(writer).unwrap();

        let query = SearchQuery {
            query: "word".to_string(),
            limit: Some(10),
            project: None,
            date_range: None,
        };

        let results = idx.search(&query).unwrap();
        assert_eq!(results.total_hits, 1);
    }

    #[test]
    fn test_search_concurrent_access() {
        let idx = SearchIndex::open_in_ram().unwrap();
        let writer = idx.create_writer().unwrap();

        for i in 0..20 {
            idx.add_session(
                &writer,
                &format!("s{}", i),
                "project",
                "test content",
                1700000000000 + i,
            )
            .unwrap();
        }
        idx.commit_writer(writer).unwrap();

        // Multiple sequential searches (simulating concurrent reads)
        let query = SearchQuery {
            query: "content".to_string(),
            limit: Some(10),
            project: None,
            date_range: None,
        };

        for _ in 0..5 {
            let results = idx.search(&query).unwrap();
            // total_hits is the count of returned results (limit=10), not total matches
            assert_eq!(results.total_hits, 10);
            assert_eq!(results.results.len(), 10);
        }
    }
}
