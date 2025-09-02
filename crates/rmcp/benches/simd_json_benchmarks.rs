use criterion::{criterion_group, criterion_main, Criterion, BenchmarkId};
use std::hint::black_box;
use serde_json::Value;
use std::time::Duration;

extern crate rmcp;

const SIMPLE_JSON: &str = r#"{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call",
    "params": {
        "name": "test_tool",
        "arguments": {
            "input": "Hello, world!"
        }
    }
}"#;

const COMPLEX_JSON: &str = r#"{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call",
    "params": {
        "name": "complex_tool",
        "arguments": {
            "data": [
                {"id": 1, "name": "item1", "values": [1, 2, 3, 4, 5]},
                {"id": 2, "name": "item2", "values": [6, 7, 8, 9, 10]},
                {"id": 3, "name": "item3", "values": [11, 12, 13, 14, 15]}
            ],
            "metadata": {
                "created": "2024-01-01T00:00:00Z",
                "tags": ["important", "processing", "batch"],
                "options": {
                    "timeout": 30000,
                    "retries": 3,
                    "verbose": true
                }
            }
        }
    }
}"#;

fn bench_from_slice(c: &mut Criterion) {
    let mut group = c.benchmark_group("json_from_slice");

    group.bench_function("simd_json_simple", |b| {
        b.iter(|| {
            let mut data = black_box(SIMPLE_JSON.as_bytes().to_vec());
            let _: Value = rmcp::json::from_slice(&mut data).unwrap();
        })
    });

    group.bench_function("serde_json_simple", |b| {
        b.iter( || {
            let data = black_box(SIMPLE_JSON.as_bytes());
            let _: Value = serde_json::from_slice(data).unwrap();
        })
    });

    group.bench_function("simd_json_complex", |b| {
        b.iter( || {
            let mut data = black_box(COMPLEX_JSON.as_bytes().to_vec());
            let _ : Value = rmcp::json::from_slice(&mut data).unwrap();
        })
    });

    group.bench_function("serde_json_complex", |b| {
        b.iter( || {
            let data = black_box(COMPLEX_JSON.as_bytes());
            let _ : Value = serde_json::from_slice(data).unwrap();
        })
    });

    group.finish();
}

fn bench_huge_json(c: &mut Criterion) {
    let mut group = c.benchmark_group("huge_json");
    group.sample_size(100); // Moins d'échantillons pour les gros fichiers
    group.measurement_time(Duration::from_secs(20));

    let sizes = [
        ("huge", 50000),    // 50K éléments (~5MB)
        ("massive", 100000), // 100K éléments (~10MB)
    ];

    for (size_name, item_count) in sizes.iter() {
        let huge_json = generate_large_json(*item_count);
        println!("Generated {} JSON: {} bytes", size_name, huge_json.len());

        // Test from_slice (plus équitable pour simd_json)
        group.bench_with_input(
            BenchmarkId::new("simd_json_from_slice", size_name),
            &huge_json,
            |b, json| {
                b.iter(|| {
                    let mut bytes = json.as_bytes().to_vec();
                    let _: Value = rmcp::json::from_slice(&mut bytes).unwrap();
                })
            }
        );

        group.bench_with_input(
            BenchmarkId::new("serde_json_from_slice", size_name),
            &huge_json,
            |b, json| {
                b.iter(|| {
                    let bytes = json.as_bytes();
                    let _: Value = serde_json::from_slice(bytes).unwrap();
                })
            }
        );
    }

    group.finish();
}

fn generate_large_json(item_count: usize) -> String {
    let items : Vec<serde_json::Value> = (0..item_count)
    .map(|i| serde_json::json!({
        "id": i,
        "name": format!("item_{}", i),
        "values":vec![i*2, i*3, i*5],
        "metadata": {
            "created":"2024-01-01T13:00:00Z",
            "tags":["tag1", "tag2", "tag3"]
        }
    }))
    .collect();

    serde_json::to_string(&serde_json::json!({
            "jsonrpc":"2.0",
            "id": 1,
            "method": "bulk_operation",
            "params":{
                "items": items
            }
        })).unwrap()
}

criterion_group!(
    name = benches;
    config = Criterion::default()
    .measurement_time(Duration::from_secs(10))
    .sample_size(1000);
    targets = bench_from_slice, bench_huge_json
);

criterion_main!(benches);