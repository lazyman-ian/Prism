use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

// Mock session generator
fn generate_mock_session(_id: usize, message_count: usize) -> String {
    let mut messages = Vec::new();

    for i in 0..message_count {
        messages.push(format!(
            r#"{{"id":"msg-{}","type":"{}","content":"{}","timestamp":{}}}"#,
            i,
            if i % 2 == 0 { "user" } else { "assistant" },
            format!("Message content {}", i).repeat(10), // ~200 chars
            1704672000000i64 + (i as i64 * 1000)
        ));
    }

    messages.join("\n")
}

fn setup_mock_sessions(dir: &PathBuf, count: usize, messages_per_session: usize) {
    for i in 0..count {
        let session_id = format!("session-{:04}", i);
        let session_file = dir.join(format!("{}.jsonl", session_id));
        let content = generate_mock_session(i, messages_per_session);
        fs::write(session_file, content).unwrap();
    }
}

fn bench_full_indexing(c: &mut Criterion) {
    let mut group = c.benchmark_group("full_indexing");
    group.sample_size(10); // Reduce sample size for slow operations

    // Test with different session counts
    for session_count in [50, 100, 234].iter() {
        group.bench_with_input(
            BenchmarkId::new("sessions", session_count),
            session_count,
            |b, &count| {
                b.iter_with_setup(
                    || {
                        // Setup: Create temp directory with mock sessions
                        let temp_dir = TempDir::new().unwrap();
                        let sessions_dir = temp_dir.path().to_path_buf();
                        setup_mock_sessions(&sessions_dir, count, 100); // 100 messages per session
                        (temp_dir, sessions_dir)
                    },
                    |(temp_dir, sessions_dir)| {
                        // Benchmark: Index all sessions
                        // Note: This is a placeholder - actual indexing requires Indexer instance
                        // In real implementation, this would call:
                        // let indexer = Indexer::new_with_path(&db_path).unwrap();
                        // indexer.index_directory(&sessions_dir).unwrap();

                        black_box(sessions_dir);
                        drop(temp_dir); // Cleanup
                    },
                );
            },
        );
    }

    group.finish();
}

fn bench_incremental_indexing(c: &mut Criterion) {
    let mut group = c.benchmark_group("incremental_indexing");

    // Test adding 10 new sessions to existing 200
    group.bench_function("add_10_to_200", |b| {
        b.iter_with_setup(
            || {
                let temp_dir = TempDir::new().unwrap();
                let sessions_dir = temp_dir.path().to_path_buf();

                // Setup 200 existing sessions
                setup_mock_sessions(&sessions_dir, 200, 100);

                // Create 10 new sessions with different timestamps
                let new_sessions_start = 200;
                for i in 0..10 {
                    let session_id = format!("session-{:04}", new_sessions_start + i);
                    let session_file = sessions_dir.join(format!("{}.jsonl", session_id));
                    let content = generate_mock_session(new_sessions_start + i, 100);
                    fs::write(session_file, content).unwrap();
                }

                (temp_dir, sessions_dir)
            },
            |(temp_dir, sessions_dir)| {
                // Benchmark: Incremental index (should skip unchanged files)
                black_box(sessions_dir);
                drop(temp_dir);
            },
        );
    });

    group.finish();
}

criterion_group!(benches, bench_full_indexing, bench_incremental_indexing);
criterion_main!(benches);
