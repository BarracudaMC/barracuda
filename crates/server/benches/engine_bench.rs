use criterion::{black_box, criterion_group, criterion_main, Criterion};
use std::collections::HashMap;

fn bench_hashmap_insert(c: &mut Criterion) {
    let mut m: HashMap<u64, u64> = HashMap::new();
    c.bench_function("hashmap_insert", |b| {
        b.iter(|| {
            let k = black_box(0u64);
            m.insert(k, k);
        })
    });
}

fn bench_vec3_math(c: &mut Criterion) {
    c.bench_function("vec3_dot", |b| {
        b.iter(|| {
            let ax = black_box(1.0f32);
            let ay = black_box(2.0f32);
            let az = black_box(3.0f32);
            let bx = black_box(4.0f32);
            let by = black_box(5.0f32);
            let bz = black_box(6.0f32);
            ax * bx + ay * by + az * bz
        })
    });
}

criterion_group!(benches, bench_hashmap_insert, bench_vec3_math);
criterion_main!(benches);
