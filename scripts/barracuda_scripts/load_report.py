"""Turn load-test output into a per-tier Markdown report with pass/fail vs targets."""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

_RE = re.compile(r"players=(\d+).*?ram_mb=([\d.]+).*?cpu_ms_per_tick=([\d.]+)")
_TARGETS = {1500: (2048, 50), 2500: (4096, 50), 5000: (8192, 50)}


def parse(path: Path) -> list[tuple[int, float, float]]:
    """Return rows of (players, ram_mb, cpu_ms_per_tick)."""
    rows: list[tuple[int, float, float]] = []
    with path.open(encoding="utf-8", errors="replace") as handle:
        rows.extend(
            (int(m.group(1)), float(m.group(2)), float(m.group(3)))
            for line in handle
            if (m := _RE.search(line))
        )
    return rows


def render(rows: list[tuple[int, float, float]]) -> str:
    """Render the Markdown table for ``rows``."""
    out = [
        "# Barracuda Load Report",
        "",
        "| Players | RAM (MB) | CPU (ms/tick) | RAM target | CPU target | Result |",
        "|---------|----------|---------------|------------|------------|--------|",
    ]
    for players, ram, cpu in rows:
        ram_target, cpu_target = _TARGETS.get(players, (0, 50))
        result = "PASS" if (ram <= ram_target and cpu <= cpu_target) else "FAIL"
        out.append(
            f"| {players} | {ram:.1f} | {cpu:.3f} | {ram_target} MB | {cpu_target} ms | {result} |"
        )
    out.append("")
    out.append("Tiers: 1500/2GB, 2500/4GB, 5000/8GB (1.25-3 vCPU)")
    return "\n".join(out)


def main(argv: list[str] | None = None) -> int:
    """CLI entry point."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("loadtest", type=Path)
    args = parser.parse_args(argv)
    if not args.loadtest.is_file():
        print(f"error: cannot open {args.loadtest}", file=sys.stderr)
        return 2
    print(render(parse(args.loadtest)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
