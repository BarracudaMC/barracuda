"""Decode a serialized ``BCCH`` chunk to readable text (palette + block ids)."""

from __future__ import annotations

import argparse
import struct
import sys
from pathlib import Path

_MAGIC = 0x42434843


def decode(data: bytes) -> tuple[int, int, int, list[int], int, bytes]:
    """Return (magic, size, palette_len, palette, bits, packed)."""
    offset = 0
    (magic,) = struct.unpack_from(">I", data, offset)
    offset += 4
    (size,) = struct.unpack_from(">i", data, offset)
    offset += 4
    (palette_len,) = struct.unpack_from(">H", data, offset)
    offset += 2
    palette = list(struct.unpack_from(f">{palette_len}H", data, offset)) if palette_len else []
    offset += 2 * palette_len
    (bits,) = struct.unpack_from(">B", data, offset)
    offset += 1
    return magic, size, palette_len, palette, bits, data[offset:]


def _block_id(packed: bytes, bitpos: int, bits: int) -> int:
    index = 0
    for k in range(bits):
        byte = bitpos >> 3
        bit = bitpos & 7
        if byte < len(packed) and (packed[byte] >> bit) & 1:
            index |= 1 << k
        bitpos += 1
    return index


def _invalid_report(data: bytes, reason: str) -> str:
    """Build a report for a chunk that cannot be decoded."""
    lines = [
        f"Bytes: {len(data)}",
        f"VERDICT: INVALID ({reason})",
    ]
    return "\n".join(lines)


def render(path: Path) -> str:
    """Build the report for the chunk at ``path``.

    Malformed or truncated chunks are reported as ``INVALID`` instead of
    raising, so a corrupt dump never crashes the helper.
    """
    data = path.read_bytes()
    if len(data) < 11:
        return _invalid_report(data, "truncated header")
    try:
        magic, size, palette_len, palette, bits, packed = decode(data)
    except struct.error as exc:
        return _invalid_report(data, f"decode error: {exc}")
    lines = [
        f"Magic: 0x{magic:08x} ({'BCCH ok' if magic == _MAGIC else 'UNKNOWN'})",
        f"Size: {size}",
        f"Palette length: {palette_len}",
        f"Palette: {', '.join(map(str, palette))}",
        f"Bits per block: {bits}",
        f"Packed data bytes: {len(packed)}",
    ]
    bitpos = 0
    for i in range(64):
        if i >= size * size * size:
            break
        index = _block_id(packed, bitpos, bits)
        bitpos += bits
        block = palette[index] if index < len(palette) else 0
        if i < 16:
            lines.append(f"  block[{i}] = {block}")
    lines.append(f"VERDICT: {'valid BCCH chunk' if magic == _MAGIC else 'INVALID'}")
    return "\n".join(lines)


def main(argv: list[str] | None = None) -> int:
    """CLI entry point."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("chunk", type=Path)
    args = parser.parse_args(argv)
    if not args.chunk.is_file():
        print(f"error: cannot open {args.chunk}", file=sys.stderr)
        return 2
    print(render(args.chunk))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
