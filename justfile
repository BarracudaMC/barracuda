# Barracuda — unified task runner (just).
# Replaces the legacy Makefile. Every command is idempotent and reproducible via mise.
# Run `just --list` to see all recipes.

set shell := ["bash", "-euo", "pipefail", "-c"]

# ---- configuration -------------------------------------------------------
root := justfile_directory()
cargo_target := root / "target"
cmake_build := root / "build" / "core"
cmake_src := root / "native" / "core"
server_bin := cargo_target / "release" / "barracuda"
bind := "0.0.0.0:25565"

# ---- setup ---------------------------------------------------------------
# Install toolchains and sync all dependency lockfiles (locked = no drift).
setup:
    mise install
    uv sync --locked
    cargo fetch --locked

# ---- build ---------------------------------------------------------------
# Debug build of C core, Rust workspace, web assets and Java launcher.
build: native build-web
    cargo build --workspace

# Optimized build of everything (what release ships).
build-release: native-release build-web
    cargo build --workspace --release

# C/C++ native static library (debug).
native:
    cmake -S "{{cmake_src}}" -B "{{cmake_build}}" -G Ninja -DCMAKE_EXPORT_COMPILE_COMMANDS=ON
    cmake --build "{{cmake_build}}"

# C/C++ native static library (release, sanitizer-free).
native-release:
    cmake -S "{{cmake_src}}" -B "{{cmake_build}}" -G Ninja \
        -DCMAKE_BUILD_TYPE=Release -DCMAKE_EXPORT_COMPILE_COMMANDS=ON
    cmake --build "{{cmake_build}}"

# Web admin/status dashboard assets.
build-web:
    cd web && npm install --no-audit --no-fund && npm run build

# ---- run -----------------------------------------------------------------
# Start the Barracuda Minecraft server locally (release binary).
run: build-release
    "{{server_bin}}" "{{bind}}"

# Build and run the Java launcher (spawns the native engine).
launcher: build-release
    gradle -p launcher build
    java -jar launcher/build/libs/server.jar

# ---- test ----------------------------------------------------------------
# Rust, C, Python and protocol-compliance tests.
test: native
    cargo test --workspace
    ctest --test-dir "{{cmake_build}}" --output-on-failure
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
    find native -name '*.c' -o -name '*.h' | xargs clang-format --dry-run --Werror
    uv run --locked ruff check .
    uv run --locked ruff format --check .
    uv run --locked basedpyright
    biome ci web
    taplo check

# Mutating formatters (run locally before committing).
format:
    cargo fmt --all
    find native -name '*.c' -o -name '*.h' | xargs clang-format -i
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