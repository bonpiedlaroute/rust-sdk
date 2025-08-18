use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
#[cfg(feature = "zero-copy")]
use rmcp::zero_copy::ZeroCopyJsonRpcProcessor;
use simd_json::prelude::{ValueAsObject, ValueAsScalar};

// Payload Test - Focus on size where simd-json is best
const MEDIUM_PAYLOAD: &str = r#"{"jsonrpc":"2.0","method":"tools/call","params":{"name":"calculator","arguments":{"expression":"2+2","precision":2,"variables":{"x":10,"y":20},"options":{"format":"decimal","precision":4}}},"id":42}"#;

const LARGE_PAYLOAD: &str = r#"{"jsonrpc":"2.0","method":"tools/call","params":{"name":"file_processor","arguments":{"files":["/path/to/file1.txt","/path/to/file2.txt","/path/to/file3.txt"],"options":{"encoding":"utf-8","max_size":1048576,"preserve_newlines":true,"trim_whitespace":false,"filters":["*.txt","*.md","*.json"],"exclude_patterns":["temp","cache","node_modules"]},"metadata":{"created_by":"user","timestamp":"2024-01-15T10:30:00Z","version":"1.0"}}},"id":123}"#;

const XLARGE_PAYLOAD: &str = r#"{"jsonrpc":"2.0","method":"tools/call","params":{"name":"data_analyzer","arguments":{"dataset":{"users":[{"id":1,"name":"Alice","email":"alice@example.com","preferences":{"theme":"dark","language":"en","notifications":true}},{"id":2,"name":"Bob","email":"bob@example.com","preferences":{"theme":"light","language":"fr","notifications":false}}],"metadata":{"total_users":1000,"active_users":750,"regions":["US","EU","ASIA"],"features":["analytics","reporting","export"]}},"analysis_options":{"include_demographics":true,"generate_report":true,"export_format":"json","filters":{"date_range":{"start":"2024-01-01","end":"2024-12-31"},"user_types":["premium","standard"]}}}},"id":456}"#;

/// Fair Benchmark : same processing serde vs simd-json
fn benchmark_fair_parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("fair_json_parsing");

    let payloads = [
        ("medium", MEDIUM_PAYLOAD),
        ("large", LARGE_PAYLOAD),
        ("xlarge", XLARGE_PAYLOAD),
    ];

    for (size_name, payload) in payloads.iter() {
        let payload_bytes = payload.as_bytes();

        // SIMD-JSON: Parse + extract method field
        group.bench_with_input(
            BenchmarkId::new("simd_json", size_name),
            payload_bytes,
            |b, data| {
                let mut processor = ZeroCopyJsonRpcProcessor::new();
                b.iter(|| {
                    let mut data_copy = data.to_vec();
                    match processor.process_bytes(black_box(&mut data_copy)) {
                        Ok(res) => black_box(res.result.method().len()),
                        Err(_) => black_box(0),
                    }
                });
            },
        );

        // Standard serde_json: Parse + extract method field
        group.bench_with_input(
            BenchmarkId::new("serde_json", size_name),
            payload,
            |b, data| {
                b.iter(
                    || match serde_json::from_str::<serde_json::Value>(black_box(data)) {
                        Ok(parsed) => {
                            if let Some(method) = parsed.get("method").and_then(|v| v.as_str()) {
                                black_box(method.len())
                            } else {
                                black_box(0)
                            }
                        }
                        Err(_) => black_box(0),
                    },
                );
            },
        );
    }

    group.finish();
}

/// Parsing only benchmark (without extraction)
fn benchmark_pure_parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("pure_json_parsing");

    let payloads = [
        ("medium", MEDIUM_PAYLOAD),
        ("large", LARGE_PAYLOAD),
        ("xlarge", XLARGE_PAYLOAD),
    ];

    for (size_name, payload) in payloads.iter() {
        let payload_bytes = payload.as_bytes();

        // SIMD-JSON parsing only
        group.bench_with_input(
            BenchmarkId::new("simd_json_parse_only", size_name),
            payload_bytes,
            |b, data| {
                b.iter(|| {
                    let mut data_copy = data.to_vec();
                    match simd_json::to_borrowed_value(black_box(&mut data_copy)) {
                        Ok(parsed) => black_box(parsed.as_object().map_or(0, |o| o.len())),
                        Err(_) => black_box(0),
                    }
                });
            },
        );

        // Standard serde_json parsing only
        group.bench_with_input(
            BenchmarkId::new("serde_json_parse_only", size_name),
            payload,
            |b, data| {
                b.iter(
                    || match serde_json::from_str::<serde_json::Value>(black_box(data)) {
                        Ok(parsed) => black_box(parsed.as_object().map_or(0, |o| o.len())),
                        Err(_) => black_box(0),
                    },
                );
            },
        );
    }

    group.finish();
}

/// Benchmark on realistic MCP payloads
fn benchmark_mcp_realistic(c: &mut Criterion) {
    let mut group = c.benchmark_group("mcp_realistic");

    // Typical MCP Payloads
    let tool_call = r#"{"jsonrpc":"2.0","method":"tools/call","params":{"name":"filesystem","arguments":{"operation":"read","path":"/home/user/documents/project/src/main.rs","options":{"encoding":"utf-8","include_metadata":true}}},"id":1}"#;

    let tool_list = r#"{"jsonrpc":"2.0","method":"tools/list","params":{"category":"filesystem","filter":{"supported_operations":["read","write","delete","create"],"file_types":[".rs",".py",".js",".ts"]}},"id":2}"#;

    let payloads = [("tool_call", tool_call), ("tool_list", tool_list)];

    for (name, payload) in payloads.iter() {
        let payload_bytes = payload.as_bytes();

        group.bench_with_input(
            BenchmarkId::new("zero_copy_mcp", name),
            payload_bytes,
            |b, data| {
                let mut processor = ZeroCopyJsonRpcProcessor::new();
                b.iter(|| {
                    let mut data_copy = data.to_vec();
                    match processor.process_bytes(black_box(&mut data_copy)) {
                        Ok(res) => black_box((res.result.method().to_string(), res.used_zero_copy)),
                        Err(_) => black_box(("".to_string(), false)),
                    }
                });
            },
        );

        group.bench_with_input(BenchmarkId::new("serde_mcp", name), payload, |b, data| {
            b.iter(
                || match serde_json::from_str::<serde_json::Value>(black_box(data)) {
                    Ok(parsed) => {
                        let method = parsed
                            .get("method")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        black_box((method, false))
                    }
                    Err(_) => black_box(("".to_string(), false)),
                },
            );
        });
    }

    group.finish();
}

criterion_group!(
    benches,
    benchmark_fair_parsing,
    benchmark_pure_parsing,
    benchmark_mcp_realistic
);
criterion_main!(benches);
