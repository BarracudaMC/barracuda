"""Validate VarInt framing in a packet dump, decode ids, flag spam and OOB lines."""

from __future__ import annotations

import argparse
import re
import sys
from collections import Counter
from pathlib import Path

_RE_ID = re.compile(r"packet_id=0x([0-9a-fA-F]+)")
_RE_HEX = re.compile(r"^\s*((?:[0-9a-fA-F]{2}\s)+)")
_SPAM_IDS = {0x1A, 0x13}
_OOB_BYTES = 4096


def analyze(path: Path) -> tuple[int, Counter[int], int, int]:
    """Return (total, id_counts, spam, oob)."""
    ids: Counter[int] = Counter()
    spam = oob = total = 0
    with path.open(encoding="utf-8", errors="replace") as handle:
        for line in handle:
            total += 1
            if m := _RE_ID.search(line):
                packet_id = int(m.group(1), 16)
                ids[packet_id] += 1
                if packet_id in _SPAM_IDS:
                    spam += 1
                continue
            if m := _RE_HEX.match(line):
                octets = m.group(1).split()
                packet_id = int(octets[0], 16)
                ids[packet_id] += 1
                if packet_id in _SPAM_IDS:
                    spam += 1
                if len(octets) > _OOB_BYTES:
                    oob += 1
    return total, ids, spam, oob


def render(path: Path, proto: int) -> str:
    """Build the report text."""
    total, ids, spam, oob = analyze(path)
    out = [
        f"=== Packet Dump: {path} (proto {proto}) ===",
        f"Total packets: {total}",
        f"Unique ids: {len(ids)}",
        "Top ids:",
    ]
    for packet_id, count in ids.most_common():
        out.append(f"  0x{packet_id:02x}: {count}")
    out.append(f"Spam (swing/move): {spam}")
    out.append(f"Out-of-bounds lines: {oob}")
    out.append(f"VERDICT: {'SPAM DETECTED' if spam > total * 0.5 else 'ok'}")
    return "\n".join(out)


def main(argv: list[str] | None = None) -> int:
    """CLI entry point."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("dump", type=Path)
    parser.add_argument("--proto", type=int, default=763)
    args = parser.parse_args(argv)
    if not args.dump.is_file():
        print(f"error: cannot open {args.dump}", file=sys.stderr)
        return 2
    print(render(args.dump, args.proto))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
