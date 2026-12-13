# Requirements: bench-kit

## IO lane

Declared per the io-lanes contract (2026-12-13). Lanes: `native-only`,
`io_uring`, `both` (IO behind a trait), `wasm` (pure logic, stdio, clock, fs).

| Crate | Lane | Reason |
|-------|------|--------|
| bench-kit | wasm | Benchmark harness primitives; stdio and clock only, no OS interfaces. |
