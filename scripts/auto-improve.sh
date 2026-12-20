#!/usr/bin/env bash
set -euo pipefail

export TMPDIR="$HOME/.cache/barracuda-tmp"

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$REPO_ROOT"

# Step 1: Sync with main and create a new branch
git checkout main
git pull origin main
BRANCH_NAME="auto/iter-$(date +%Y%m%d-%H%M%S)"
git checkout -b "$BRANCH_NAME"

# Step 2: Run planning mode (nemotron-3-ultra High) to identify gaps and write plan
if command -v kilo &>/dev/null; then
    echo "Running planning mode with nemotron-3-ultra (high reasoning effort)..."
    kilo run --auto --model "kilo/nemotron-3-ultra:free:high" \
        "Inspect the Barracuda repository at $(pwd). Identify exactly one high-impact bug, edge case, or missing feature. Write a concise, actionable specification to .kilo-plan.md following the format: goal, constraints, decisions, validation steps, open questions. Focus on areas that would impact stability, performance, or correctness of the Minecraft engine. Be specific and concrete."
else
    echo "Kilo CLI not found - performing manual gap analysis"
    # Fallback: run cargo clippy to check for issues
    cargo clippy --workspace --all-targets 2>&1 | head -100 > /dev/null || true
    # Create a placeholder plan prompting the user
    cat > .kilo-plan.md << 'PLAN_EOF'
# Plan: Manual Review Required

This repository requires manual gap analysis. Please install Kilo CLI and configure model profiles, or manually review the codebase for high-impact improvements.

## Guidelines
- Inspect the codebase at $(pwd)
- Identify one high-impact bug, edge case, or missing feature
- Define clear constraints and validation steps
PLAN_EOF
fi

# Step 3: Run coding mode (muse-ember-1.1 Max) to implement the plan
if [ -f .kilo-plan.md ]; then
    echo "Running coding mode with muse-ember-1.1 to implement the plan..."

    if command -v kilo &>/dev/null; then
        kilo run --auto --model "meta/meta-muse-ember-1.1:free:max" \
            "Implement the entire plan documented in .kilo-plan.md for the Barracuda engine. Follow all AGENTS.md hard rules: no unwrap/expect/panic/indexing in packet parsing or tick loop, all IO must be bounds-checked, no TODO/FIXME/unimplemented! stubs. Engine is a pure-Rust Minecraft server (tokio + azalea-protocol 0.16), protocols 767..775. Engine ships all blocks/physics/recipes/combat/inventory/mobs-lite; gamemode logic lives only in .luamc. Make all changes atomic and bounds-checked. After implementation, delete .kilo-plan.md and run full verification."
    else
        echo "Kilo CLI not found - running cargo build/test as fallback"
        # Run the full test/lint suite
        cargo build --workspace 2>&1 | tail -20
        cargo test --workspace 2>&1 | tail -30
    fi

    # Delete the plan file after implementation
    rm -f .kilo-plan.md
fi

# Step 4: Run verification (just check-all)
echo "Running verification suite..."
if just check-all; then
    echo "Verification passed - committing changes..."
    git add .
    git commit -m "autonomous improvement: iter-$(date +%Y%m%d-%H%M%S)"
    git push origin "$BRANCH_NAME"
    echo "PR ready: auto/iter-$(date +%Y%m%d-%H%M%S) branch pushed. Open a Pull Request from this branch."
else
    echo "VERIFICATION FAILED - auto-reverting to prevent broken code from being pushed"
    git checkout main
    git branch -D "$BRANCH_NAME"
    git pull origin main
    exit 1
fi