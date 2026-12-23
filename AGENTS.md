# AGENTS.md — SigmaOS-pkgfile-speedup

Machine-readable rules for AI agents working in this repository.

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Rules

- Single `main` branch; feature branches only for work needing tests,
  merged after tests pass.
- No `unsafe` code (crate has `#![forbid(unsafe_code)]`).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Docs live in the GitHub Wiki; keep `docs/` minimal staging content.
- Follow SOLID, DRY, KISS, YAGNI; fail-fast errors; secure defaults.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.

## Current Working & Connection Status

**Status**: Stable and operational
**Purpose**: Pacman package file lookup speedup service for fast file-to-package mapping
**Interconnects with**:
- SigmaOS-pacman (package metadata queries)
- SigmaOS-pacsearch (reverse dependency lookup)
- SigmaOS-reflector (mirror database integration)
- SigmaOS-pkgfile (primary pkgfile interface)

## AI Agent Rules for Future Development

1. **Architecture**: Maintain file-to-package index with pattern search support
2. **Testing**: Add integration tests with real Arch package file databases
3. **Performance**: Optimize for large file databases (1M+ files)
4. **Security**: Validate file paths to prevent directory traversal attacks
5. **Interconnectivity**: Integrate with SigmaOS-pacman for automatic cache updates

## Inspiration from Open Source Components

Architecture inspired by:
- Arch Linux pkgfile (file-to-package mapping)
- Debian dlocate (fast file lookups)
- Fedora rpm -qf (file package queries)

## Repository Skill

- Read `.agents/skills/sigmaos-pkgfile-speedup-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
