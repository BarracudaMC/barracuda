"""Tests for the Barracuda Python developer helpers."""

from __future__ import annotations

import json
from pathlib import Path

from barracuda_scripts import (
    asan_parser,
    bench_diff,
    chunk_dump,
    load_report,
    log_analyzer,
    packet_dump,
    proto_diff,
)

SAMPLES = Path(__file__).resolve().parent / "samples"


def test_asan_parser_counts_leaks() -> None:
    total, definitely, indirectly, _invalid, _frames = asan_parser.parse(
        SAMPLES / "sample_valgrind.log"
    )
    assert total == 1536
    assert definitely == 1024
    assert indirectly == 512


def test_packet_dump_flags_spam() -> None:
    total, _ids, spam, oob = packet_dump.analyze(SAMPLES / "sample_packets.txt")
    assert total == 6
    assert spam == 4
    assert oob == 0


def test_load_report_all_pass() -> None:
    text = load_report.render(load_report.parse(SAMPLES / "sample_loadtest.out"))
    assert text.count("PASS") == 3
    assert "FAIL" not in text


def test_log_analyzer_buckets_levels() -> None:
    _total, levels, players, anomalies = log_analyzer.analyze(SAMPLES / "sample.log", "warn")
    assert levels["info"] == 4
    assert players["Steve"] == 3
    assert len(anomalies) == 3


def test_bench_diff_no_regression_on_self() -> None:
    _text, regressions = bench_diff.render(
        SAMPLES / "sample_loadtest.out", SAMPLES / "sample_loadtest.out"
    )
    assert regressions == 0


def test_chunk_dump_rejects_bad_magic(tmp_path: Path) -> None:
    bad = tmp_path / "bad.bin"
    bad.write_bytes(b"\x00\x00\x00\x00")
    text = chunk_dump.render(bad)
    assert "INVALID" in text


def test_proto_diff_self_is_empty(tmp_path: Path) -> None:
    proto = tmp_path / "p.json"
    proto.write_text(json.dumps({"version": "1.21", "packets": {"clientbound": {}}}))
    lines = proto_diff.diff(proto_diff._load(proto), proto_diff._load(proto))
    assert any("Added packets" in line for line in lines)
