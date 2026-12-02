//! Deterministic bench fixture builders: the inputs estate benches
//! kept hand-copying (arithmetic-chain buffers, xorshift64* seeded
//! streams, sorted sequences), as one shared leaf.
//!
//! Determinism contract: every builder is a pure function of its
//! arguments — no RNG on the arithmetic paths (the seeded generator
//! IS xorshift64*, itself deterministic), so iai counters reproduce
//! run-to-run. Fixture values deliberately truncate to the element
//! width (documented at each builder).
//!
//! Hot path contract: no panics, no syscalls, `no_std`; construction
//! allocates only the returned buffer.

#![no_std]

extern crate alloc;

use alloc::vec::Vec;

/// An arithmetic-chain byte buffer: byte `i` is `(i * stride) % 256`.
///
/// The classic bench fixture (enc-kit, hash-kit, ds-kit benches all
/// hand-copy this): deterministic, no RNG, every byte value covered
/// when stride is odd and coprime with 256.
#[must_use]
pub fn bytes(len: usize, stride: u32) -> Vec<u8> {
    #[allow(clippy::cast_possible_truncation)] // fixture bytes truncate deliberately
    (0..len as u32)
        .map(|i| (i.wrapping_mul(stride)) as u8)
        .collect()
}

/// A xorshift64*-seeded byte stream: deterministic pseudo-random
/// bytes for fixtures that need irregularity without an RNG dep.
/// `seed | 1` guards the all-zero fixed point.
#[must_use]
pub fn seeded_bytes(seed: u64, len: usize) -> Vec<u8> {
    let mut s = seed | 1;
    #[allow(
        clippy::cast_possible_truncation,  // fixture bytes truncate deliberately
        clippy::cast_sign_loss             // the high word is non-negative
    )]
    (0..len)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 32) as u8
        })
        .collect()
}

/// A sorted ascending `u64` sequence `1..=n`: the canonical input for
/// search/rank/percentile benches (the sorted precondition, built by
/// iterator chain — no sort, no RNG).
#[must_use]
pub fn sorted_u64(n: usize) -> Vec<u64> {
    (1..=n as u64).collect()
}

/// A monotonically increasing `u32` byte buffer: byte `i` is
/// `(i % 256) as u8` — a strictly repeating ramp, useful when a hash
/// or codec must see every byte value in order.
#[must_use]
// fixture bytes truncate deliberately: i % 256 IS the fixture
#[allow(clippy::cast_possible_truncation)]
pub fn ramp_bytes(len: usize) -> Vec<u8> {
    (0..len).map(|i| i as u8).collect()
}

/// A `u64` sequence `0..n` (the "indices" fixture: identity mapping).
#[must_use]
pub fn indices_u64(n: usize) -> Vec<u64> {
    (0..n as u64).collect()
}
