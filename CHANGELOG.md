# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres
to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-06-06

First publishable release. v0.1.0 did not compile; this release makes the
reference engine build, test, and run end to end.

### Fixed
- **The crate now compiles.** Resolved a use-after-move in the registry insert
  path and the missing re-exports (`RegistryError`, `InMemoryRegistry`, and the
  executor input types) that previously broke `cargo build` and `cargo run`.
- **Registry index consistency / executor idempotency.** Every status transition
  now keeps the secondary `(owner, sequence)` index byte-for-byte consistent with
  the primary index, including `finish_tx_hash` / `cancel_tx_hash`. A repeated
  finish/cancel submission now returns the stored transaction hash instead of
  failing on a stale state read.

### Added
- **`TimeBasedEvaluator`** — the first concrete, deterministic `ConditionEvaluator`
  (release / cancel / hold derived from time thresholds), wired into the engine.
- The event loop now **evaluates each confirmed escrow and drives the EscrowFinish
  / EscrowCancel executors** (previously instantiated but never invoked), and
  reconciles ledger-confirmed finishes/cancels idempotently.
- Test suite expanded from 2 to 18 unit tests covering the evaluator, registry
  transitions, and executor idempotency / invalid-state / not-found paths.
- Continuous integration: `rustfmt --check`, `clippy -D warnings`, tests, and a
  release build on every push and pull request.
- Project scaffolding: `CHANGELOG.md`, `CONTRIBUTING.md`, `SECURITY.md`,
  `rust-toolchain.toml`, `rustfmt.toml`, `.editorconfig`, and GitHub issue / PR
  templates.

### Changed
- `.env.example` now documents every variable the engine reads.
- Startup logs a configuration summary (WebSocket endpoint, settlement pool,
  token issuer, confirmation depth).
- Bumped version to `0.2.0` and enriched `Cargo.toml` metadata; `Cargo.lock` is
  now committed for reproducible builds.

## [0.1.0] - 2026-06-06

### Added
- Initial reference documentation set (architecture, lifecycle, registry,
  listener, evaluator, executors, threat model, compliance, developer guide) and
  the engine skeleton.

[0.2.0]: https://github.com/paxamedia/xrpl-market-orchestrator/releases/tag/v0.2.0
[0.1.0]: https://github.com/paxamedia/xrpl-market-orchestrator/releases/tag/v0.1.0
