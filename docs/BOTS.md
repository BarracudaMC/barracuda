# Barracuda — Bot & Automation Stack

We use **proven third-party bots/services** (no custom bots). Each guards a
different risk; together they block garbage, harmful, and insecure code.

| Bot / Service | Type | What it guards | Config |
|---------------|------|----------------|--------|
| **GitHub Actions** | CI | Builds + tests on every push/PR; failing build blocks merge | `.github/workflows/ci.yml` |
| **Gitleaks** | Security | Secret/credential leaks (API keys, tokens) | `.github/workflows/security.yml` |
| **Socket.dev** | Supply chain | Malicious / risky dependencies (typosquats, install scripts) | Socket GitHub App + `socketdev/socket-action` |
| **CodeQL** | SAST | Deep code analysis (C/C++/Java/JS) for vulnerabilities | `security.yml` |
| **Dependabot** | Dependencies | Bumped deps (cargo, gradle, npm, actions) with security advisories | `.github/dependabot.yml` |
| **CodeRabbit** | Review | Automated PR review with security-focused path instructions | `.coderabbit.yaml` |

## How they block garbage / harmful code

- **CodeRabbit** flags stubs, missing bounds checks, `unsafe` outside FFI, and
  low-value changes in PR review (path-specific instructions for core/engine/lua).
- **Gitleaks** fails the build if a secret is committed.
- **Socket.dev** blocks merging if a dependency is malicious or risky.
- **CodeQL** raises security alerts on vulnerable patterns.
- **Dependabot** opens PRs for outdated/vulnerable deps; security advisories
  surface in the Security tab.
- **GitHub Actions** is the gate: if build/test/security fail, the PR cannot merge
  (branch protection).

## Setup

1. Install the **Socket.dev** GitHub App and add `SOCKET_API_TOKEN` secret.
   (CodeRabbit, Gitleaks, CodeQL, Dependabot need no secrets beyond `GITHUB_TOKEN`.)
2. Enable **Secret scanning** + **Push protection** in repo Settings → Security.
4. Enable **Dependabot alerts** and **security updates** (Settings → Code security).
5. Add branch protection on `main`: require `ci.yml` + `security.yml` checks +
   CodeRabbit review.

## What we deliberately do NOT do

- No custom/self-written bots (we rely on the audited services above).
- No disabling security checks to merge faster.