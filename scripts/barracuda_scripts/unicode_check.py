"""Scan source trees for invisible / bidirectional Unicode (anti-tamper).

Defends against "trojan-source" style attacks where hidden format characters
(zero-width, bidi overrides, line/paragraph separators) make code render
differently than it executes. Any finding is reported with file:line:column.
"""

from __future__ import annotations

import argparse
import sys
import unicodedata
from collections import Counter
from pathlib import Path

# Codepoints that are invisible or reorder text and have no legitimate use in
# source code. Keyed by codepoint, valued by a short human name.
SUSPICIOUS: dict[int, str] = {
    0x200B: "zero-width space",
    0x200C: "zero-width non-joiner",
    0x200D: "zero-width joiner",
    0x200E: "left-to-right mark",
    0x200F: "right-to-left mark",
    0x202A: "left-to-right embedding",
    0x202B: "right-to-left embedding",
    0x202C: "pop directional formatting",
    0x202D: "left-to-right override",
    0x202E: "right-to-left override",
    0x2066: "left-to-right isolate",
    0x2067: "right-to-left isolate",
    0x2068: "first strong isolate",
    0x2069: "pop directional isolate",
    0xFEFF: "zero-width no-break space",
}

DEFAULT_ROOTS = ("crates", "native", "launcher", "scripts", "web", "plugins")
SOURCE_SUFFIXES = frozenset(
    {".rs", ".c", ".h", ".py", ".java", ".ts", ".tsx", ".js", ".lua", ".luamc"}
)
# Directories that never contain first-party source (vendors / build output).
EXCLUDE_DIRS = frozenset(
    {".git", "node_modules", "target", "dist", "build", ".venv", "__pycache__", "vendor"}
)


def scan_text(text: str) -> list[tuple[int, int, str]]:
    """Return (line, column, name) for every suspicious codepoint in ``text``."""
    findings: list[tuple[int, int, str]] = []
    line = 1
    column = 1
    for char in text:
        code = ord(char)
        if code in SUSPICIOUS:
            findings.append((line, column, SUSPICIOUS[code]))
        elif unicodedata.category(char) == "Cf":
            findings.append((line, column, f"format char U+{code:04X}"))
        column += 1
        if char == "\n":
            line += 1
            column = 1
    return findings


def scan_file(path: Path) -> list[str]:
    """Return report lines for suspicious characters in ``path``."""
    try:
        text = path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as exc:
        return [f"{path}: error: {exc}"]
    return [f"{path}:{line}:{col}: {name}" for line, col, name in scan_text(text)]


def scan_paths(paths: list[Path]) -> list[str]:
    """Scan every source file under ``paths`` and return all report lines."""
    report: list[str] = []
    for root in paths:
        if root.is_file():
            candidates = [root]
        else:
            candidates = sorted(
                p
                for p in root.rglob("*")
                if p.suffix in SOURCE_SUFFIXES
                and p.is_file()
                and not EXCLUDE_DIRS.intersection(p.parts)
            )
        for candidate in candidates:
            report.extend(scan_file(candidate))
    return report


def main(argv: list[str] | None = None) -> int:
    """CLI entry point. Returns non-zero when suspicious characters are found."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("paths", nargs="*", type=Path, default=[Path(p) for p in DEFAULT_ROOTS])
    args = parser.parse_args(argv)
    report = scan_paths(args.paths)
    if not report:
        print("unicode_check: clean (no invisible/bidi characters)")
        return 0
    counts = Counter(line.split(": ", 1)[1] for line in report)
    for line in report:
        print(line)
    summary = ", ".join(f"{name}={count}" for name, count in sorted(counts.items()))
    print(f"unicode_check: {len(report)} finding(s): {summary}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
