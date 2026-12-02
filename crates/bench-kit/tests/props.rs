//! Determinism and coverage properties for the fixture builders.

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use bench_kit::{bytes, indices_u64, ramp_bytes, seeded_bytes, sorted_u64};

/// Determinism: same arguments, identical bytes (the iai-counter
/// contract depends on this).
#[test]
fn builders_are_deterministic() {
    assert_eq!(bytes(64, 7), bytes(64, 7));
    assert_eq!(seeded_bytes(0xDA7A, 64), seeded_bytes(0xDA7A, 64));
    assert_eq!(sorted_u64(64), sorted_u64(64));
    assert_eq!(ramp_bytes(64), ramp_bytes(64));
    assert_eq!(indices_u64(64), indices_u64(64));
}

/// The sorted sequence is strictly ascending 1..=n (the search bench
/// precondition).
#[test]
fn sorted_u64_is_strictly_ascending() {
    let v = sorted_u64(1024);
    assert_eq!(v.len(), 1024);
    assert_eq!(v.first(), Some(&1));
    for w in v.windows(2) {
        assert!(w[0] < w[1], "strictly ascending");
    }
}

/// The seeded stream differs from the arithmetic chain (irregularity
/// is the point) while remaining deterministic for a fixed seed.
#[test]
fn seeded_differs_from_arithmetic() {
    let seeded = seeded_bytes(0xDA7A, 64);
    let arithmetic = bytes(64, 1);
    assert_ne!(seeded, arithmetic, "irregularity is the point");
    assert_ne!(
        seeded_bytes(1, 64),
        seeded_bytes(2, 64),
        "seed is load-bearing"
    );
}

/// Coverage: odd strides touch every byte value across the buffer
/// (stride coprime with 256 covers all 256 values per 256 bytes).
#[test]
fn odd_stride_covers_all_byte_values() {
    let buf = bytes(256, 1);
    let mut seen = [false; 256];
    for &b in &buf {
        seen[b as usize] = true;
    }
    assert!(seen.iter().all(|&s| s), "stride 1 covers all values");
    let buf = bytes(256, 7);
    let mut seen = [false; 256];
    for &b in &buf {
        seen[b as usize] = true;
    }
    assert!(
        seen.iter().all(|&s| s),
        "stride 7 (coprime 256) covers all values"
    );
}

/// The ramp covers every byte value in order.
#[test]
fn ramp_covers_all_values_in_order() {
    let buf = ramp_bytes(256);
    // the ramp IS (0..256) truncated to u8 — which is (0..256) itself
    let expected: Vec<u8> = (0..=255u8).collect();
    assert_eq!(buf, expected, "ramp covers every value in order");
}

/// Indices are the identity mapping 0..n.
#[test]
fn indices_are_identity() {
    let v = indices_u64(128);
    assert_eq!(v, (0..128).collect::<Vec<_>>());
}
