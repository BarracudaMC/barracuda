# Security Policy

## Supported versions

| Version | Supported |
|---------|-----------|
| 0.1.x   | ✅ |

## Reporting a vulnerability

**Do not open a public issue.** Report privately:

- GitHub: use "Report a vulnerability" in the Security tab (private advisory).
- Email: security@barracuda.dev (PGP key on request).

Include: description, affected module, steps to reproduce, impact, suggested fix.
We acknowledge within 48h and aim to fix critical issues within 7 days.

## Hardening in this codebase

- **Memory safety**: C core is valgrind-clean; Rust forbids `unsafe` except the
  `ffi`, `inventory`, and `pool32` modules (each `#![allow(unsafe_code)]` with
  documented invariants).
- **Bounds checks**: every network byte read/write (`VarInt`, packets, buffers)
  checks array bounds — no buffer overflow, no panic on malformed input.
- **Lua sandbox**: per-actor memory limit + instruction quota; no `os`/`io` escape.
- **Anti-cheat**: ring-based checks + dumb-AI learner with penalty tiers.
- **No secrets**: `.gitignore` excludes `.env`, `*.pem`, `*.key`.

## CI security (integrated bots)

- **Gitleaks** — secret scanning on every push/PR (`.github/workflows/security.yml`).
- **Socket.dev** — supply-chain / dependency risk (Socket GitHub App + action).
- **CodeQL** — SAST for C/C++/Java/JS.
- **Renovate** — dependency updates (`renovate.json`) grouped per ecosystem
  (cargo, uv/Python, gradle, mise, npm, GitHub Actions) with a 3-day age gate.
- **CodeRabbit** — automated PR review with path-specific security instructions
  (`.coderabbit.yaml`).
- **GitHub Actions** — `ci.yml` builds + tests on every push/PR; failing builds
  block merge.

See `docs/BOTS.md` for the full bot stack and what each guards.

## Out of scope

- Vanilla protocol encryption/auth (offline mode), third-party plugins, hostings.