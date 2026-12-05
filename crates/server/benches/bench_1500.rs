//! 1500-player workload benchmark (1.25 vCPU / 2 GB target).
//!
//! Models the four hot paths the engine must sustain at 1500 players:
//! chunk serialization (cached vs uncached), chunk fan-out, entity ticking and
//! broadcast fan-out. Run with `just bench`.

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use engine::entity::EntityRegistry;
use engine::server::ChunkCache;
use uuid::Uuid;

fn n() -> usize {
    std::env::var("BC_PLAYERS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1500)
}

fn bench_chunk_cache(c: &mut Criterion) {
    let cache = ChunkCache::new(2048);
    c.bench_function("chunk_cache_9build_then_1500get", |b| {
        b.iter(|| {
            for cz in -1..=1 {
                for cx in -1..=1 {
                    black_box(cache.get_or_build(cx, cz));
                }
            }
            for i in 0..n() {
                let cx = (i % 3) - 1;
                let cz = (i / 3) % 3 - 1;
                black_box(cache.get_or_build(cx as i32, cz as i32));
            }
        })
    });
}

fn bench_uncached_chunks(c: &mut Criterion) {
    c.bench_function("chunks_uncached_1500_players", |b| {
        b.iter(|| {
            for i in 0..n() {
                let cx = (i % 3) - 1;
                let cz = (i / 3) % 3 - 1;
                let sec = engine::worldgen::generate_section(cx as i32, cz as i32, 42);
                black_box(engine::server::serialize_chunk(&sec.blocks, 16));
            }
        })
    });
}

fn bench_entity_tick(c: &mut Criterion) {
    let mut reg = EntityRegistry::new();
    for i in 0..n() {
        let id = Uuid::from_u128(i as u128 + 1);
        reg.spawn_player(id, format!("p{i}"), 0.0, 64.0, 0.0);
    }
    c.bench_function("entity_tick_1500", |b| {
        b.iter(|| reg.tick(black_box(50)));
    });
}

fn bench_broadcast(c: &mut Criterion) {
    // One encoded packet (256 B) written to 1500 per-player buffers.
    let packet = vec![7u8; 256];
    c.bench_function("broadcast_1500", |b| {
        b.iter(|| {
            let mut sinks: Vec<Vec<u8>> = Vec::with_capacity(n());
            for _ in 0..n() {
                let mut buf = Vec::with_capacity(256);
                buf.extend_from_slice(black_box(&packet));
                sinks.push(buf);
            }
            black_box(sinks.len());
        })
    });
}

criterion_group!(
    benches,
    bench_chunk_cache,
    bench_uncached_chunks,
    bench_entity_tick,
    bench_broadcast
);
criterion_main!(benches);
