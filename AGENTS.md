# AGENTS — SigmaOS-wayland-portal

- `#![forbid(unsafe_code)]` on all Rust files.
- Keep PortalBroker::handle() pure — no actual I/O in tests.
- 6+ AAA tests minimum.
- All new PortalRequest variants must be documented in README.md.
