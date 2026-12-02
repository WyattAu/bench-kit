//! Deterministic counter benchmarks (ADR-0022): the builders
//! themselves are the measured surface (fixture cost is part of the
//! bench, by the kit contract).
#![allow(missing_docs)]
#![allow(clippy::cast_possible_truncation)] // fixture bytes truncate deliberately

use bench_kit::{bytes, indices_u64, ramp_bytes, seeded_bytes, sorted_u64};
use iai_callgrind::{black_box, library_benchmark, library_benchmark_group, main};

#[library_benchmark]
fn bench_bytes_4k() -> Vec<u8> {
    bytes(black_box(4096), 7)
}

#[library_benchmark]
fn bench_seeded_bytes_4k() -> Vec<u8> {
    seeded_bytes(black_box(0xDA7A), 4096)
}

#[library_benchmark]
fn bench_sorted_u64_4k() -> Vec<u64> {
    sorted_u64(black_box(4096))
}

#[library_benchmark]
fn bench_ramp_bytes_4k() -> Vec<u8> {
    ramp_bytes(black_box(4096))
}

#[library_benchmark]
fn bench_indices_u64_4k() -> Vec<u64> {
    indices_u64(black_box(4096))
}

library_benchmark_group!(
    name = bench_fixtures;
    benchmarks = bench_bytes_4k, bench_seeded_bytes_4k, bench_sorted_u64_4k, bench_ramp_bytes_4k, bench_indices_u64_4k
);
main!(library_benchmark_groups = bench_fixtures);
