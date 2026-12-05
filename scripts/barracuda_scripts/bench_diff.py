"""Compare two Criterion/micro-benchmark outputs and flag regressions over 5%."""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

_RE = re.compile(r"(\S+):\s*([\d.]+)\s*(ns|us|ms)/iter")
_MULT = {"ns": 1.0, "us": 1e3, "ms": 1e6}
_THRESHOLD = 5.0


def load(path: Path) -> dict[str, float]:
    """Parse ``path`` into a mapping of benchmark name to nanoseconds."""
    result: dict[str, float] = {}
    with path.open(encoding="utf-8", errors="replace") as handle:
        for line in handle:
            if m := _RE.search(line):
                name, value, unit = m.group(1), float(m.group(2)), m.group(3)
                result[name] = value * _MULT[unit]
    return result


def diff(
    base: dict[str, float], head: dict[str, float]
) -> tuple[list[tuple[str, float, float, float]], int]:
    """Return rows of (name, base_ns, head_ns, delta_pct) and the regression count."""
    rows: list[tuple[str, float, float, float]] = []
    regressions = 0
    for name in sorted(head):
        if name not in base:
            continue
        delta = (head[name] - base[name]) / base[name] * 100.0
        rows.append((name, base[name], head[name], delta))
        if delta > _THRESHOLD:
            regressions += 1
    return rows, regressions


def render(base_path: Path, head_path: Path) -> tuple[str, int]:
    """Build the report text and return it with the regression count."""
    rows, regressions = diff(load(base_path), load(head_path))
    out = [
        "=== Benchmark Diff (base vs head) ===",
        f"{'bench':<30} {'base(ns)':>12} {'head(ns)':>12} {'delta':>8}",
    ]
    for name, base_ns, head_ns, delta in rows:
        flag = "  <-- REGRESSION" if delta > _THRESHOLD else ""
        out.append(f"{name:<30} {base_ns:>12.1f} {head_ns:>12.1f} {delta:>+7.1f}%{flag}")
    out.append(f"\nRegressions (>5%): {regressions}")
    return "\n".join(out), regressions


def main(argv: list[str] | None = None) -> int:
    """CLI entry point."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    parser.add_argument("head", type=Path)
    args = parser.parse_args(argv)
    for required in (args.base, args.head):
        if not required.is_file():
            print(f"error: cannot open {required}", file=sys.stderr)
            return 2
    text, regressions = render(args.base, args.head)
    print(text)
    return 1 if regressions else 0


if __name__ == "__main__":
    raise SystemExit(main())
