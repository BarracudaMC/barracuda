"""Docs generator: build the static Barracuda docs site from an event schema.

Usage: ``docs_gen.py <events.json> <icon.png|svg> <out_dir>``

Produces ``index.html``, ``how.html``, ``examples.html``, ``api.html`` and
``events.html`` in ``<out_dir>``.
"""

from __future__ import annotations

import argparse
import base64
import json
import sys
from collections import defaultdict
from pathlib import Path
from typing import Any

_SVG_LOGO = (
    '<svg viewBox="0 0 24 24" fill="none" stroke="#c0392b" stroke-width="2">'
    '<path d="M3 12h4l3-8 4 16 3-8h4"/></svg>'
)

_CSS = """
body{margin:0;background:#0a1929;color:#e6f1ff;font-family:ui-sans-serif,system-ui,sans-serif;line-height:1.7}
.wrap{max-width:1000px;margin:0 auto;padding:24px}
.header{background:#0d2137;border-bottom:1px solid #1f3a52;padding:16px 0}
.brand{display:flex;align-items:center;gap:12px;font-weight:800;font-size:20px}
.brand img{width:40px;height:40px}
nav{display:flex;gap:16px;margin-top:10px}
nav a{color:#7d93a8;text-decoration:none;padding:6px 10px;border-radius:6px;font-size:14px}
nav a:hover{background:#273456;color:#fff}
h1{font-size:34px;margin:0 0 4px}
.sub{color:#7d93a8;font-size:17px}
.badges{margin:14px 0}
.badge{display:inline-block;background:#3C5487;color:#fff;padding:4px 12px;border-radius:6px;font-size:12px;font-weight:700;margin:2px}
section{padding:30px 0;border-top:1px solid #1f3a52}
h2{font-size:26px;margin:0 0 8px}
h3{font-size:18px;color:#7fdbff;margin:22px 0 10px}
.lead{color:#7d93a8;margin:0 0 20px;max-width:720px}
.evgrid{display:grid;grid-template-columns:repeat(auto-fill,minmax(280px,1fr));gap:12px;margin-top:16px}
.evcard{border:1px solid #1f3a52;background:#0a1929;padding:16px;border-radius:8px}
.evname{font-weight:bold;color:#7fdbff;font-size:15px}
table{width:100%;border-collapse:collapse;margin-top:12px;font-size:14px}
th,td{text-align:left;padding:10px 12px;border-bottom:1px solid #1f3a52;vertical-align:top}
th{background:#273456;color:#fff;font-size:12px;text-transform:uppercase}
code{font-family:ui-monospace,monospace;font-size:13px;background:#0a1929;padding:2px 6px;border-radius:6px}
pre{background:#0a1929;border:1px solid #1f3a52;border-radius:8px;padding:16px;overflow:auto;margin:12px 0}
pre code{background:none;padding:0;font-size:13px;line-height:1.6}
footer{text-align:center;color:#7d93a8;margin-top:40px;padding:20px 0}
"""

_NAV = (
    '<nav><a href="index.html">Overview</a><a href="how.html">How it works</a>'
    '<a href="examples.html">Examples</a><a href="api.html">API</a>'
    '<a href="events.html">Events</a></nav>'
)


def _logo_html(icon_file: str) -> str:
    if icon_file == "svg":
        return _SVG_LOGO
    path = Path(icon_file)
    if path.is_file():
        encoded = base64.b64encode(path.read_bytes()).decode("ascii")
        return f'<img src="data:image/png;base64,{encoded}" alt="Barracuda">'
    return _SVG_LOGO


def _page(title: str, logo: str, body: str) -> str:
    return (
        '<!doctype html><html lang="en"><head><meta charset="utf-8">'
        '<meta name="viewport" content="width=device-width, initial-scale=1">'
        f"<title>{title} - Barracuda</title><style>{_CSS}</style></head><body>"
        f'<div class="header"><div class="wrap"><div class="brand"><span class="logo">{logo}</span>'
        f"Barracuda</div>{_NAV}</div></div>"
        f'<div class="wrap">{body}</div>'
        "<footer>Barracuda - AGPL-3.0</footer></body></html>"
    )


def _group_events(events: dict[str, Any]) -> dict[str, list[str]]:
    groups: dict[str, list[str]] = defaultdict(list)
    for name in sorted(events):
        category = name.split(".", 1)[0] or "custom"
        groups[category].append(name)
    return dict(groups)


def _events_body(events: dict[str, Any]) -> str:
    groups = _group_events(events)
    parts = [
        (
            f'<h1>Events</h1><p class="lead">{len(events)} events auto-generated from the '
            "engine schema.</p>"
        )
    ]
    for category in sorted(groups):
        parts.append(f'<section><h2>{category}</h2><div class="evgrid">')
        for name in groups[category]:
            fields = events[name]
            rows = ""
            if isinstance(fields, dict):
                rows = "".join(
                    f"<tr><td><code>{key}</code></td><td>{value}</td></tr>"
                    for key, value in fields.items()
                )
            table = f"<table>{rows}</table>" if rows else ""
            parts.append(f'<div class="evcard"><div class="evname">{name}</div>{table}</div>')
        parts.append("</div></section>")
    return "".join(parts)


def build_site(events: dict[str, Any], logo: str) -> dict[str, str]:
    """Return a mapping of filename to HTML for the whole site."""
    overview = (
        '<h1>Barracuda</h1><p class="sub">A friendlier way to build Minecraft servers.</p>'
        "<p>Build complete Minecraft servers in Lua. C core + Rust engine + Java launcher "
        "+ LuaJIT. Beginner-friendly, high-performance.</p>"
        f'<div class="badges"><span class="badge">C core</span>'
        f'<span class="badge">Rust engine</span><span class="badge">Java launcher</span>'
        f'<span class="badge">{len(events)} events</span></div>'
    )
    how = (
        '<h1>How it works</h1><p class="lead">Packets arrive, the C core parses them, the '
        "Rust engine ticks the world at 20 TPS, and Lua scripts react to events.</p>"
        "<pre><code>client -&gt; network -&gt; protocol -&gt; engine tick -&gt; lua on_&lt;event&gt;</code></pre>"
    )
    examples = (
        '<h1>Examples</h1><p class="lead">Drop a <code>.luamc</code> file into '
        "<code>plugins/</code>.</p>"
        "<pre><code>function on_player_join(player)\n"
        '    player:send_message("Welcome to Barracuda!")\n'
        "end</code></pre>"
    )
    api = (
        '<h1>API</h1><p class="lead">Globals available to scripts: '
        "<code>Server</code>, <code>Player</code>, <code>Util</code>, <code>UI</code>.</p>"
        "<table><tr><th>Global</th><th>Purpose</th></tr>"
        "<tr><td><code>Server</code></td><td>Server lifecycle and world access</td></tr>"
        "<tr><td><code>Player</code></td><td>Player state and messaging</td></tr>"
        "<tr><td><code>Util</code></td><td>Math and helpers</td></tr>"
        "<tr><td><code>UI</code></td><td>Scoreboard / bossbar</td></tr></table>"
    )
    return {
        "index.html": _page("Overview", logo, overview),
        "how.html": _page("How it works", logo, how),
        "examples.html": _page("Examples", logo, examples),
        "api.html": _page("API", logo, api),
        "events.html": _page("Events", logo, _events_body(events)),
    }


def main(argv: list[str] | None = None) -> int:
    """CLI entry point."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("schema", type=Path)
    parser.add_argument("icon")
    parser.add_argument("out_dir", type=Path)
    args = parser.parse_args(argv)
    if not args.schema.is_file():
        print(f"error: cannot open {args.schema}", file=sys.stderr)
        return 2
    schema = json.loads(args.schema.read_text(encoding="utf-8"))
    events = schema.get("events", {})
    if not isinstance(events, dict):
        events = {}
    logo = _logo_html(args.icon)
    args.out_dir.mkdir(parents=True, exist_ok=True)
    pages = build_site(events, logo)
    for name, html in pages.items():
        (args.out_dir / name).write_text(html, encoding="utf-8")
    categories = len(_group_events(events))
    print(
        f"docs_gen: {len(events)} events, {categories} categories -> "
        f"{args.out_dir}/{{index,how,examples,api,events}}.html"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
