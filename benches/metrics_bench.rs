use criterion::{black_box, criterion_group, criterion_main, Criterion};
use syspulse::{collector::MetricsCollector, metrics::*};

fn bench_metrics_collection(c: &mut Criterion) {
    let mut collector = MetricsCollector::new();

    c.bench_function("collect_system_metrics", |b| {
        b.iter(|| {
            let metrics = collector.collect();
            black_box(metrics);
        })
    });
}

fn bench_process_collection(c: &mut Criterion) {
    let collector = MetricsCollector::new();

    c.bench_function("collect_processes", |b| {
        b.iter(|| {
            let processes = collector.collect_processes(100);
            black_box(processes);
        })
    });
}

fn bench_json_serialization(c: &mut Criterion) {
    let mut collector = MetricsCollector::new();
    let metrics = collector.collect();

    c.bench_function("json_serialization", |b| {
        b.iter(|| {
            let json = serde_json::to_string(black_box(&metrics));
            black_box(json);
        })
    });
}

criterion_group!(
    benches,
    bench_metrics_collection,
    bench_process_collection,
    bench_json_serialization
);
criterion_main!(benches);
