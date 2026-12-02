# bench-kit

Benchmarking-rigor kit for the estate (roadmap R-2): deterministic
fixture builders — the arithmetic-chain and seeded byte buffers estate
benches kept hand-copying — as one shared dev-dependency leaf.

```rust
use bench_kit::fixtures;

let buf = fixtures::bytes(4096, 7);     // (i * 7) % 256 — the classic
let seeded = fixtures::seeded_bytes(0xDA7A, 64); // xorshift64* stream
let sorted = fixtures::sorted_u64(1024); // 1..=1024 — search/sort input
```

Fixtures are deterministic by construction (no RNG on the arithmetic
paths; the seeded generator is xorshift64*), so iai counters are
reproducible run-to-run. L0 leaf, no_std.
