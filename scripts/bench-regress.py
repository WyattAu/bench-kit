#!/usr/bin/env python3
"""bench-regress: compare two criterion output dirs and flag regressions.

Usage:
    python3 bench-regress.py <old-criterion-dir> <new-criterion-dir> [--threshold PCT]

Reads `<dir>/<bench>/new/estimates.json` (criterion's layout) from each dir,
matches benchmarks by name, and prints a delta% table. A positive delta is a
regression (new mean > old mean). Exits 1 when any benchmark regressed more
than the threshold (default 10%).

stdlib only: json, argparse, pathlib.
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path


def load_means(criterion_dir: Path) -> dict[str, float]:
    """Return {bench_name: mean_point_estimate} for a criterion output dir."""
    means: dict[str, float] = {}
    if not criterion_dir.is_dir():
        return means
    for est_path in sorted(criterion_dir.glob("*/new/estimates.json")):
        bench = est_path.relative_to(criterion_dir).parts[0]
        try:
            est = json.loads(est_path.read_text(encoding="utf-8"))
            mean = est["mean"]["point_estimate"]
        except (OSError, ValueError, KeyError) as exc:
            print(f"warn: skipping {est_path}: {exc}", file=sys.stderr)
            continue
        means[bench] = float(mean)
    return means


def fmt_ns(v: float) -> str:
    for unit, scale in (("s", 1e9), ("ms", 1e6), ("us", 1e3), ("ns", 1.0)):
        if abs(v) >= scale:
            return f"{v / scale:.2f} {unit}"
    return f"{v:.2f} ns"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("old_dir", type=Path)
    ap.add_argument("new_dir", type=Path)
    ap.add_argument("--threshold", type=float, default=10.0,
                    help="regression threshold in percent (default 10)")
    args = ap.parse_args()

    old = load_means(args.old_dir)
    new = load_means(args.new_dir)
    if not old or not new:
        print(f"error: no estimates.json found under "
              f"{args.old_dir} ({len(old)} benches) or "
              f"{args.new_dir} ({len(new)} benches)", file=sys.stderr)
        return 2

    common = sorted(set(old) & set(new))
    only_old = sorted(set(old) - set(new))
    only_new = sorted(set(new) - set(old))
    if only_old:
        print(f"note: {len(only_old)} bench(es) missing in new: "
              f"{', '.join(only_old[:5])}")
    if only_new:
        print(f"note: {len(only_new)} bench(es) missing in old: "
              f"{', '.join(only_new[:5])}")
    if not common:
        print("error: no common benchmarks between old and new", file=sys.stderr)
        return 2

    width = max(len(b) for b in common)
    hdr = f"{'benchmark'.ljust(width)}  {'old mean':>12}  {'new mean':>12}  {'delta %':>9}  flag"
    print(hdr)
    print("-" * len(hdr))
    regressions = 0
    for bench in common:
        delta_pct = (new[bench] - old[bench]) / old[bench] * 100.0
        flag = ""
        if delta_pct > args.threshold:
            flag = "REGRESSION"
            regressions += 1
        elif delta_pct < -args.threshold:
            flag = "improved"
        print(f"{bench.ljust(width)}  {fmt_ns(old[bench]):>12}  "
              f"{fmt_ns(new[bench]):>12}  {delta_pct:>+8.2f}%  {flag}")

    print(f"\n{len(common)} benches compared, {regressions} regression(s) "
          f"> {args.threshold:.0f}%")
    return 1 if regressions else 0


if __name__ == "__main__":
    sys.exit(main())
