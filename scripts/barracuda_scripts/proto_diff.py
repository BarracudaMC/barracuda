"""Diff two ``protocol_*.json`` versions: added/removed packets and field deltas."""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path
from typing import Any

_RE_LINE_COMMENT = re.compile(r"//[^\n]*")
_RE_BLOCK_COMMENT = re.compile(r"/\*.*?\n", re.DOTALL)
_RE_HEX = re.compile(r"0x([0-9a-fA-F]+)")


def _load(path: Path) -> dict[str, Any]:
    raw = path.read_text(encoding="utf-8")
    raw = _RE_LINE_COMMENT.sub("", raw)
    raw = _RE_BLOCK_COMMENT.sub("", raw)
    raw = _RE_HEX.sub(lambda m: str(int(m.group(1), 16)), raw)
    data: dict[str, Any] = json.loads(raw)
    return data


def _clientbound(proto: dict[str, Any]) -> dict[str, Any]:
    packets = proto.get("packets", {}).get("clientbound", {})
    return packets if isinstance(packets, dict) else {}


def diff(old: dict[str, Any], new: dict[str, Any]) -> list[str]:
    """Return report lines describing the protocol delta."""
    old_pkts = _clientbound(old)
    new_pkts = _clientbound(new)
    out = [
        f"=== Protocol Diff: {old.get('version')} -> {new.get('version')} ===",
        "Added packets:",
    ]
    out.extend(f"  + {name}" for name in sorted(new_pkts) if name not in old_pkts)
    out.append("Removed packets:")
    out.extend(f"  - {name}" for name in sorted(old_pkts) if name not in new_pkts)
    out.append("Changed fields:")
    for name in sorted(new_pkts):
        if name not in old_pkts:
            continue
        old_fields = old_pkts[name].get("fields", []) if isinstance(old_pkts[name], dict) else []
        new_fields = new_pkts[name].get("fields", []) if isinstance(new_pkts[name], dict) else []
        if len(old_fields) != len(new_fields):
            out.append(f"  ~ {name}: {len(old_fields)} -> {len(new_fields)} fields")
    out.append("Done.")
    return out


def main(argv: list[str] | None = None) -> int:
    """CLI entry point."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("old", type=Path)
    parser.add_argument("new", type=Path)
    args = parser.parse_args(argv)
    for required in (args.old, args.new):
        if not required.is_file():
            print(f"error: cannot open {required}", file=sys.stderr)
            return 2
    print("\n".join(diff(_load(args.old), _load(args.new))))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
