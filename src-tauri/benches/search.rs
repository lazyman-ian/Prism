use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use std::time::Duration;

// Mock search index for benchmarking
struct MockSearchIndex {
    doc_count: usize,
}

impl MockSearchIndex {
    fn new(doc_count: usize) -> Self {
        Self { doc_count }
    }

    fn search(&self, query: &str) -> Vec<String> {
        // Simulate search time based on document count
        let results_count = (self.doc_count / 10).min(50);
        (0..results_count)
            .map(|i| format!("result-{}-{}", query, i))
            .collect()
    }
}

fn bench_search_queries(c: &mut Criterion) {
    let mut group = c.benchmark_group("search_queries");

    // Different index sizes
    let index_sizes = [100, 500, 1000, 2000];

    for &size in &index_sizes {
        let index = MockSearchIndex::new(size);

        group.bench_with_input(
            BenchmarkId::new("keyword_search", size),
            &index,
            |b, idx| {
                b.iter(|| {
                    let results = idx.search(black_box("authentication"));
                    black_box(results);
                });
            }
        );

        group.bench_with_input(
            BenchmarkId::new("phrase_search", size),
            &index,
            |b, idx| {
                b.iter(|| {
                    let results = idx.search(black_box("implement feature"));
                    black_box(results);
                });
            }
        );

        group.bench_with_input(
            BenchmarkId::new("multi_term_search", size),
            &index,
            |b, idx| {
                b.iter(|| {
                    let results = idx.search(black_box("auth login api endpoint"));
                    black_box(results);
                });
            }
        );
    }

    group.finish();
}

fn bench_search_pagination(c: &mut Criterion) {
    let mut group = c.benchmark_group("search_pagination");
    let index = MockSearchIndex::new(1000);

    // Test different page sizes
    for &page_size in &[10, 20, 50, 100] {
        group.bench_with_input(
            BenchmarkId::new("page_size", page_size),
            &page_size,
            |b, &size| {
                b.iter(|| {
                    let mut all_results = index.search("test");
                    let page: Vec<_> = all_results.drain(..size.min(all_results.len())).collect();
                    black_box(page);
                });
            }
        );
    }

    group.finish();
}

fn bench_search_response_time(c: &mut Criterion) {
    let mut group = c.benchmark_group("search_response_time");
    group.measurement_time(Duration::from_secs(5));

    let index = MockSearchIndex::new(500);

    // Target: < 3ms per search (from ADR-002)
    group.bench_function("target_3ms", |b| {
        b.iter(|| {
            let results = index.search(black_box("implement"));
            black_box(results);
        });
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_search_queries,
    bench_search_pagination,
    bench_search_response_time
);
criterion_main!(benches);
