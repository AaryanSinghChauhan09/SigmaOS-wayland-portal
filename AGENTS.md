# AGENTS — SigmaOS-wayland-portal

- `#![forbid(unsafe_code)]` on all Rust files.
- Keep PortalBroker::handle() pure — no actual I/O in tests.
- 6+ AAA tests minimum.
- All new PortalRequest variants must be documented in README.md.

## Repository Skill

- Read `.agents/skills/sigmaos-wayland-portal-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
