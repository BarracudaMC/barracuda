"""Generate the Barracuda event-catalog page from the engine schema.

Reads ``.barracuda/schema/events.json`` and writes ``docs/site/events.html``
with a searchable, filterable table. The surrounding chrome matches the
hand-written pages so the whole site stays visually consistent.
"""

from __future__ import annotations

import argparse
import html
import json
from pathlib import Path

HEADER = """<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <meta name="theme-color" content="#0a6cb0" />
  <title>Events — Barracuda</title>
  <meta name="description" content="Every Barracuda packet and engine event, searchable." />
  <link rel="icon" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'%3E%3Cpath d='M4 32c10-8 22-10 34-8l10 4 8-6-2 10 2 10-8-6-10 4c-12 2-24 0-34-8z' fill='%230b6e6e'/%3E%3C/svg%3E" />
  <link rel="stylesheet" href="./assets/style.css" />
  <script>document.documentElement.classList.add("js");</script>
</head>
<body>
  <a class="skip-link" href="#main">Skip to content</a>
  <header class="nav">
    <div class="nav__inner">
      <a class="brand" href="./index.html"><img src="./assets/logo.png" alt="" width="26" height="26" />Barracuda</a>
      <button class="nav__toggle" aria-expanded="false" aria-label="Menu"><span></span><span></span><span></span></button>
      <nav class="nav__links" aria-label="Primary">
        <a href="./how.html">How it works</a>
        <a href="./api.html">API</a>
        <a href="./events.html" aria-current="page">Events</a>
        <a href="./examples.html">Examples</a>
      </nav>
    </div>
  </header>
  <main id="main" class="wrap">
    <section class="hero">
      <h1>Events</h1>
      <p class="lead">Packets and engine events from the protocol schema. Filter by name, direction or field.</p>
    </section>
    <section class="section">
      <div class="filter">
        <input type="search" data-filter placeholder="Filter events…" aria-label="Filter events" />
        <span class="count" data-count-label>—</span>
      </div>
      <div class="table-wrap">
        <table>
          <thead><tr><th>Event</th><th>Direction</th><th>Fields</th></tr></thead>
          <tbody>
"""

FOOTER = """          </tbody>
        </table>
      </div>
    </section>
  </main>
  <footer class="footer">
    <div class="footer__grid">
      <div><strong>Barracuda</strong><p>A Minecraft server engine in Rust and C, scripted in Lua.</p></div>
      <div><h4>Docs</h4><a href="./how.html">How it works</a><a href="./api.html">API</a><a href="./events.html">Events</a><a href="./examples.html">Examples</a></div>
      <div><h4>Project</h4><a href="https://github.com/barracuda/barracuda" rel="noopener">GitHub</a><a href="./how.html">How it works</a><a href="./api.html">API</a></div>
    </div>
    <div class="footer__base"><span>AGPL-3.0</span><span>Rust · C · Java · Lua · TypeScript</span></div>
  </footer>
  <script src="./assets/app.js" defer></script>
</body>
</html>
"""


def _direction(name: str) -> tuple[str, str]:
    if ".clientbound." in name:
        return "clientbound", "badge badge--out"
    if ".serverbound." in name:
        return "serverbound", "badge badge--in"
    return "engine", "badge"


def _fields_cell(fields: object) -> str:
    if not isinstance(fields, dict) or not fields:
        return "<span class='badge'>—</span>"
    items = list(fields.items())
    shown = items[:8]
    parts = [f"<code>{html.escape(str(k))}</code>: {html.escape(str(v))}" for k, v in shown]
    extra = len(items) - len(shown)
    if extra > 0:
        parts.append(f"<em>+{extra} more</em>")
    return ", ".join(parts)


def render(schema: dict[str, object]) -> str:
    """Render the full events page for ``schema``."""
    events = schema.get("events", {})
    rows: list[str] = []
    if isinstance(events, dict):
        for name in sorted(events):
            direction, cls = _direction(name)
            fields = _fields_cell(events[name])
            safe = html.escape(name)
            rows.append(
                f'              <tr data-event-row data-event="{safe}">'
                f"<td><code>{safe}</code></td>"
                f'<td><span class="{cls}">{direction}</span></td>'
                f"<td>{fields}</td></tr>"
            )
    return HEADER + "\n".join(rows) + FOOTER


def main(argv: list[str] | None = None) -> int:
    """CLI entry point."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("schema", type=Path)
    parser.add_argument("out", type=Path)
    args = parser.parse_args(argv)
    schema = json.loads(args.schema.read_text(encoding="utf-8"))
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(render(schema), encoding="utf-8")
    count = len(schema.get("events", {})) if isinstance(schema.get("events"), dict) else 0
    print(f"site_gen: {count} events -> {args.out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
