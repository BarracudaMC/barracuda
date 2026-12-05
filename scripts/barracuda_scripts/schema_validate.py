"""Offline ``.luamc`` schema validator: check ``on_<event>`` handlers against a schema."""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

_RE_HANDLER = re.compile(r"function\s+on_(\w+)\s*\(")
_SKIP_EVENTS = {"load", "unload", "tick"}


def validate(scripts_dir: Path, known: set[str]) -> tuple[int, int, list[str]]:
    """Return (files_checked, error_count, warnings)."""
    files = 0
    errors = 0
    warnings: list[str] = []
    for path in sorted(scripts_dir.rglob("*.luamc")):
        files += 1
        source = path.read_text(encoding="utf-8", errors="replace")
        for match in _RE_HANDLER.finditer(source):
            event = match.group(1)
            if event in _SKIP_EVENTS:
                continue
            dotted = event.replace("_", ".", 1)
            if event not in known and dotted not in known:
                warnings.append(f"WARN {path}: unknown event on_{event}")
                errors += 1
    return files, errors, warnings


def main(argv: list[str] | None = None) -> int:
    """CLI entry point."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("scripts_dir", type=Path)
    parser.add_argument("schema", type=Path)
    args = parser.parse_args(argv)
    if not args.schema.is_file():
        print(f"error: cannot open {args.schema}", file=sys.stderr)
        return 2
    schema = json.loads(args.schema.read_text(encoding="utf-8"))
    events = schema.get("events", {})
    known = set(events) if isinstance(events, dict) else set()
    files, errors, warnings = validate(args.scripts_dir, known)
    for warning in warnings:
        print(warning)
    print(f"Validated {files} .luamc files, {errors} unknown-event warnings.")
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
