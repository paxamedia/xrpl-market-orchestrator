# Contributing

Thanks for your interest in the xrpl-market-orchestrator. This is a reference
implementation of an off-chain engine that coordinates XRPL escrows; contributions
that improve correctness, clarity, test coverage, and the documented contracts are
very welcome.

## Development setup

```bash
# Rust (stable) is pinned via rust-toolchain.toml
cd backend
cargo build
cargo test
```

## Before you open a pull request

CI runs the following on every push and PR. Please run them locally first; they
must all pass:

```bash
cd backend
cargo fmt --all --check          # formatting
cargo clippy --all-targets -- -D warnings   # lints (warnings are errors)
cargo test                       # unit tests
cargo build --release            # release build
```

## Project layout

```
backend/src/
  config.rs                  # environment configuration
  policy/
    condition_evaluator.rs   # ConditionEvaluator trait (the contract)
    time_based.rs            # default deterministic policy
  storage/
    registry.rs              # escrow registry + state machine
  xrpl/
    escrow_create.rs         # EscrowCreate parameter prep
    ledger_listener.rs       # WebSocket subscription (placeholder transport)
    escrow_finish_executor.rs
    escrow_cancel_executor.rs
docs/                        # specifications (the source of truth for behavior)
```

## Extension points

- **New evaluation policy** — implement `ConditionEvaluator`
  (see `policy/time_based.rs` for the reference). Policies must be deterministic:
  given the same inputs they must return the same decision. Do not read the system
  clock; consume the supplied `external_data_value`.
- **New registry backend** — implement the `Registry` trait. Preserve idempotency
  and keep all indexes consistent on every transition (see
  `docs/escrow-registry.md`).
- **Executors** — retry/backoff behavior is configurable; the idempotency key and
  input contracts in `docs/executors.md` are fixed.

## Conventions

- Keep changes consistent with the specs in `docs/`. If behavior changes, update
  the relevant spec in the same PR.
- Add or update tests for any behavioral change.
- Update `CHANGELOG.md` under an `Unreleased` or the next version heading.
- Write commit messages in the imperative mood ("Fix...", "Add...").

## Security

Please do not file security issues as public GitHub issues. See
[SECURITY.md](SECURITY.md) for responsible disclosure.
