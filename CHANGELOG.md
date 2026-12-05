# Changelog

All notable changes to Barracuda are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and
this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Release entries are generated automatically by Release Please from Conventional Commits.

## [Unreleased]

### Added
- Unified `barracuda-main` monorepo layout: `crates/`, `native/`, `launcher/`,
  `scripts/`, `web/`, `plugins/`, `tests/`, `docs/`.
- `mise.toml` + `justfile` replacing the legacy `Makefile` (`just setup`,
  `build`, `run`, `test`, `bench`, `lint`, `security`, `check-all`).
- Python 3.12 developer helpers in `scripts/` (migrated from Perl), with
  `ruff`, `basedpyright` (strict) and `vulture` gates.
- TypeScript admin/status dashboard in `web/` with Biome lint/format.
- Repository bots: Renovate, CodeRabbit, Release Please, Codecov, Labeler, Stale.
- Supply-chain and anti-tamper gates: `gitleaks`, `zizmor`, `cargo-audit`,
  `cargo-deny`, `pip-audit`, Unicode/anti-tamper scan.

### Changed
- CI rewritten for the monorepo layout and `just` targets.
- `Cargo` workspace lints deny `unwrap_used`/`expect_used`/`panic`/`indexing_slicing`.

### Removed
- Legacy Perl scripts (`tools/perl/`) and `Makefile`.