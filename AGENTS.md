# AGENTS.md

The estate's benchmarking-rigor kit (roadmap Part 7 R-2): the
deterministic fixture builders and bench-time assertion helpers estate
benches kept hand-copying.

## The contract
- **Fixtures are deterministic**: no RNG in bench fixtures —
  arithmetic chains and seeded generators only (iai counters must be
  reproducible).
- **Bench-time asserts are allowed**: an assertion inside a bench body
  pins the measured path's invariant (e.g. "accepted on empty"); the
  iai counters include the assert cost, which is fine — it is part of
  the measured contract.
- **Fixture values are small**: byte fixtures truncate deliberately
  (`(i * stride) as u8`); document the truncation at the builder.
- L0 leaf: zero estate dependencies. Tier-A lints, no unsafe.
- No oracle.rs: the builders ARE the reference inputs (this kit is
  itself test-side tooling).
