# Barracuda — unified task runner (just).
# Replaces the legacy Makefile. Every command is idempotent and reproducible via mise.
# Run `just --list` to see all recipes.

set shell := ["bash", "-euo", "pipefail", "-c"]

# ---- configuration -------------------------------------------------------
root := justfile_directory()
cargo_target := root / "target"
server_bin := cargo_target / "release" / "barracuda"
bind := "0.0.0.0:25565"

# ---- setup ---------------------------------------------------------------
# Install toolchains and sync all dependency lockfiles (locked = no drift).
setup:
    mise install
    uv sync --locked
    cargo fetch --locked

# ---- build ---------------------------------------------------------------
# Debug build of Rust workspace and web assets.
build: build-web
    cargo build --workspace

# Optimized build of everything (what release ships).
build-release: build-web
    cargo build --workspace --release

# Web admin/status dashboard assets.
build-web:
    cd web && npm install --no-audit --no-fund && npm run build

# ---- run -----------------------------------------------------------------
# Start the Barracuda Minecraft server locally (release binary).
run: build-release
    "{{server_bin}}" "{{bind}}"

# Build and run the Kotlin launcher (spawns the Rust engine).
launcher: build-release
    gradle -p launcher build
    java -jar launcher/build/libs/server.jar

# ---- test ----------------------------------------------------------------
# Rust, Python and protocol-compliance tests.
test:
    cargo test --workspace
    uv run --locked pytest -q
    uv run --locked python -m barracuda_scripts.schema_validate plugins .barracuda/schema/events.json

# ---- bench ---------------------------------------------------------------
# Tick-loop / chunk / packet benchmarks.
bench:
    cargo bench --workspace

# ---- lint / format -------------------------------------------------------
# Read-only checks used by CI and `check-all`.
lint:
    cargo fmt --all --check
    # Crash-prevention lints are hard-denied: a malformed packet must never panic
    # the server. `pedantic` stays advisory (warn).
    cargo clippy --workspace --all-targets -- \
        -D clippy::unwrap_used -D clippy::expect_used -D clippy::panic -D clippy::indexing_slicing
    uv run --locked ruff check .
    uv run --locked ruff format --check .
    uv run --locked basedpyright
    biome ci web
    taplo check

# Mutating formatters (run locally before committing).
format:
    cargo fmt --all
    uv run --locked ruff check --fix .
    uv run --locked ruff format .
    biome format --write web

# ---- security ------------------------------------------------------------
# Dependency, secret, workflow and Unicode/anti-tamper gates.
security:
    cargo deny check licenses bans sources
    uv run --locked pip-audit
    gitleaks detect --no-banner --redact
    zizmor --min-severity high .
    uv run --locked python -m barracuda_scripts.unicode_check

# ---- aggregate -----------------------------------------------------------
# Everything: format checks, linters, typechecks, tests and security.
check-all: lint test security
    @echo "check-all: OK"
