use std::time::Instant;

#[path = "../src/indexer/mod.rs"]
mod indexer;
#[path = "../src/models/mod.rs"]
mod models;
#[path = "../src/utils/mod.rs"]
mod utils;

use indexer::Indexer;
use models::{SearchQuery, SessionQuery};

#[test]
fn test_full_index_real_data() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().to_path_buf();

    let start = Instant::now();
    let indexer = Indexer::with_data_dir(&data_dir).unwrap();
    let stats = indexer.index_all_sessions(None).unwrap();
    let duration = start.elapsed();

    println!("=== Indexing Performance ===");
    println!("Total sessions found: {}", stats.total_sessions);
    println!("Sessions indexed: {}", stats.indexed_sessions);
    println!("Failed sessions: {}", stats.failed_sessions);
    println!("Duration: {:.2}s", duration.as_secs_f64());
    println!("Duration (ms): {}", stats.duration_ms);
    if !stats.errors.is_empty() {
        println!("Errors: {:?}", &stats.errors[..stats.errors.len().min(5)]);
    }

    assert!(stats.total_sessions > 0, "Should find at least one session");

    // Verify analytics query
    let analytics = indexer.store.get_analytics(None).unwrap();
    println!("\n=== Analytics ===");
    println!("Total sessions: {}", analytics.total_sessions);
    println!("Total messages: {}", analytics.total_messages);
    println!("Total tool uses: {}", analytics.total_tool_uses);
    println!(
        "Avg session duration: {}ms",
        analytics.avg_session_duration_ms
    );
    println!("Projects: {}", analytics.by_project.len());
    println!("Tool types: {}", analytics.by_tool.len());

    // Verify session list query with cursor pagination
    let query = SessionQuery {
        limit: 5,
        cursor: None,
        project: None,
        branch: None,
        date_range: None,
        sort_by: None,
        sort_order: None,
    };
    let session_list = indexer.store.get_sessions(&query).unwrap();
    println!("\n=== Session List (page 1) ===");
    println!("Sessions: {}", session_list.sessions.len());
    println!("Total: {}", session_list.total_count);
    println!("Has more: {}", session_list.has_more);
    println!("Next cursor: {:?}", session_list.next_cursor);
    assert!(session_list.sessions.len() <= 5);
    if session_list.total_count > 5 {
        assert!(session_list.has_more);
        assert!(session_list.next_cursor.is_some());
    }

    // Verify search performance
    let search_start = Instant::now();
    let search_query = SearchQuery {
        query: "implement".to_string(),
        limit: Some(10),
        project: None,
        date_range: None,
    };
    let results = indexer.search.search(&search_query).unwrap();
    let search_duration = search_start.elapsed();
    println!("\n=== Search Performance ===");
    println!("Query: 'implement'");
    println!("Results: {}", results.total_hits);
    println!("Search time: {}ms", search_duration.as_millis());
    println!("Reported query time: {}ms", results.search_time_ms);
    if let Some(first) = results.results.first() {
        println!(
            "First result: session={}, title={}",
            first.session_id, first.title
        );
        println!("Match positions: {:?}", first.match_positions);
    }

    assert!(
        search_duration.as_millis() < 200,
        "Search should complete in < 200ms, got {}ms",
        search_duration.as_millis()
    );

    // Verify incremental indexing
    let reindex_start = Instant::now();
    let stats2 = indexer.index_all_sessions(None).unwrap();
    let reindex_duration = reindex_start.elapsed();
    println!("\n=== Incremental Re-index ===");
    println!("Re-indexed: {}", stats2.indexed_sessions);
    println!("Duration: {:.2}s", reindex_duration.as_secs_f64());
    assert!(
        stats2.indexed_sessions <= 5,
        "Incremental should skip most unchanged files, got {} re-indexed",
        stats2.indexed_sessions
    );
}

#[test]
fn test_index_status() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().to_path_buf();

    let indexer = Indexer::with_data_dir(&data_dir).unwrap();

    // Index first so we have data
    let _ = indexer.index_all_sessions(None).unwrap();

    let total_sessions = indexer.store.get_session_count().unwrap();
    let index_size = indexer.store.get_index_size_bytes().unwrap();
    println!(
        "Index status: sessions={}, size={}B",
        total_sessions, index_size
    );
}
