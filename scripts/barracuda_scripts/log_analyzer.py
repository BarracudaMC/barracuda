"""Log analyzer: bucket by level, flag anomalies, report top noisy players."""

from __future__ import annotations

import argparse
import re
import sys
from collections import Counter
from pathlib import Path

_RE_LINE = re.compile(r"\[(\w+)\]\s+player=(\S+)\s+(.*)")
_RE_ANOMALY = re.compile(r"timeout|spike|flood|error|exception|lag", re.IGNORECASE)
_LEVELS = {"debug": 0, "info": 1, "warn": 2, "error": 3}
_MAX_ANOMALIES = 50


def analyze(path: Path, min_level: str) -> tuple[int, Counter[str], Counter[str], list[str]]:
    """Return (total, level_counts, player_counts, anomalies)."""
    min_rank = _LEVELS.get(min_level, 1)
    levels: Counter[str] = Counter()
    players: Counter[str] = Counter()
    anomalies: list[str] = []
    total = 0
    with path.open(encoding="utf-8", errors="replace") as handle:
        for line in handle:
            total += 1
            if m := _RE_LINE.search(line):
                level, player, message = m.group(1), m.group(2), m.group(3)
                levels[level.lower()] += 1
                players[player] += 1
                if (
                    _LEVELS.get(level.lower(), 0) >= min_rank
                    and _RE_ANOMALY.search(message)
                    and len(anomalies) < _MAX_ANOMALIES
                ):
                    anomalies.append(f"ANOMALY: [{level}] {player}: {message}")
    return total, levels, players, anomalies


def render(path: Path, min_level: str) -> str:
    """Build the report text."""
    total, levels, players, anomalies = analyze(path, min_level)
    out = [f"\n=== Log Analysis: {path} ===", f"Total lines: {total}"]
    out.append("Levels: " + (", ".join(f"{k}={v}" for k, v in sorted(levels.items())) or "none"))
    out.append(f"Anomalies (>= {min_level}): {len(anomalies)}")
    out.extend(anomalies)
    out.append("Top noisy players:")
    for player, count in players.most_common(5):
        out.append(f"  {player}: {count} lines")
    return "\n".join(out)


def main(argv: list[str] | None = None) -> int:
    """CLI entry point."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("logfile", type=Path)
    parser.add_argument("--level", default="info", choices=sorted(_LEVELS))
    args = parser.parse_args(argv)
    if not args.logfile.is_file():
        print(f"error: cannot open {args.logfile}", file=sys.stderr)
        return 2
    print(render(args.logfile, args.level))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
