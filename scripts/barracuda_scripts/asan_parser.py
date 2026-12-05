"""Parse ASAN/Valgrind logs: extract leaks and invalid accesses, group by frame."""

from __future__ import annotations

import argparse
import re
import sys
from collections import Counter
from pathlib import Path

_RE_DEFINITELY = re.compile(r"definitely lost:\s*([\d,]+)")
_RE_INDIRECTLY = re.compile(r"indirectly lost:\s*([\d,]+)")
_RE_INVALID = re.compile(r"Invalid (free|read|write)")
_RE_FRAME = re.compile(r"at 0x[0-9a-f]+:\s*(\S+)")


def _to_int(raw: str) -> int:
    return int(raw.replace(",", ""))


def parse(path: Path) -> tuple[int, int, int, Counter[str], Counter[str]]:
    """Return (total_bytes, definitely, indirectly, invalid_counts, frame_counts)."""
    total = definitely = indirectly = 0
    invalid: Counter[str] = Counter()
    frames: Counter[str] = Counter()
    with path.open(encoding="utf-8", errors="replace") as handle:
        for line in handle:
            if m := _RE_DEFINITELY.search(line):
                value = _to_int(m.group(1))
                definitely += value
                total += value
            elif m := _RE_INDIRECTLY.search(line):
                value = _to_int(m.group(1))
                indirectly += value
                total += value
            elif m := _RE_INVALID.search(line):
                invalid[m.group(1)] += 1
            elif m := _RE_FRAME.search(line):
                frames[m.group(1)] += 1
    return total, definitely, indirectly, invalid, frames


def render(path: Path) -> str:
    """Build the human-readable report for ``path``."""
    total, definitely, indirectly, invalid, frames = parse(path)
    lines = [
        f"=== ASAN/Valgrind Report: {path} ===",
        f"Total leaked bytes: {total}",
        f"Definitely lost: {definitely} bytes",
        f"Indirectly lost: {indirectly} bytes",
        "Invalid accesses: " + (", ".join(f"{k}={v}" for k, v in invalid.items()) or "none"),
        "Top frames:",
    ]
    for frame, count in frames.most_common():
        lines.append(f"  {frame}: {count}")
    verdict = "LEAK/ERRORS FOUND" if (total > 0 or invalid) else "clean"
    lines.append(f"VERDICT: {verdict}")
    return "\n".join(lines)


def main(argv: list[str] | None = None) -> int:
    """CLI entry point."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("logfile", type=Path)
    args = parser.parse_args(argv)
    if not args.logfile.is_file():
        print(f"error: cannot open {args.logfile}", file=sys.stderr)
        return 2
    print(render(args.logfile))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
