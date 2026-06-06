# xrpl-market-orchestrator

> Reference Rust implementation of an off-chain engine that coordinates XRPL escrows. Settles via native EscrowFinish and EscrowCancel. Designed to be auditable, non-custodial, and extensible.

[![CI](https://github.com/paxamedia/xrpl-market-orchestrator/actions/workflows/ci.yml/badge.svg)](https://github.com/paxamedia/xrpl-market-orchestrator/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-stable-orange.svg)](https://www.rust-lang.org)

---

## Overview

The **xrpl-market-orchestrator** coordinates participants who lock value in XRP Ledger (XRPL) conditional escrows. The off-chain engine tracks state, evaluates conditions deterministically, and submits EscrowFinish or EscrowCancel. The ledger enforces custody; the engine never holds locked funds.

| Principle | Description |
|-----------|-------------|
| **Escrow-first** | Funds locked in XRPL native escrow; release requires Condition fulfillment |
| **Non-custodial** | Participants sign EscrowCreate; funds remain ledger-held until resolution |
| **Deterministic** | ConditionEvaluator output (release / cancel / hold) is reproducible from inputs |
| **Extensible** | Policies, registry storage, and executor behavior are pluggable |

---

## Core components

| Component | Specification |
|-----------|---------------|
| Escrow creation flow | [escrow-lifecycle.md](docs/escrow-lifecycle.md), [escrow-creation-example.md](docs/escrow-creation-example.md) — Step 1–6 + code |
| Off-chain escrow registry | [escrow-registry.md](docs/escrow-registry.md) — schema, status enum, state machine |
| Ledger listener | [ledger-listener.md](docs/ledger-listener.md) — events, WebSocket, reorg handling |
| ConditionEvaluator | [condition-evaluator.md](docs/condition-evaluator.md) — generic, deterministic policy engine |
| EscrowFinish executor | [executors.md](docs/executors.md) — input, idempotency, failure handling |
| EscrowCancel executor | [executors.md](docs/executors.md) — input, idempotency, failure handling |
| Architecture diagram | [architecture.md](docs/architecture.md) — component diagram and flow |
| Threat model | [threat-model.md](docs/threat-model.md) — assets, threats, mitigations |
| Compliance-neutral | [compliance.md](docs/compliance.md) — informative design description |

---

## Documentation

| Document | Description |
|----------|-------------|
| [Architecture](docs/architecture.md) | Component diagram, responsibilities, data flow |
| [Escrow Lifecycle](docs/escrow-lifecycle.md) | End-to-end flow (Step 1–6), EscrowCreate/Finish/Cancel |
| [Escrow Creation Example](docs/escrow-creation-example.md) | Pseudocode + Rust/TypeScript examples |
| [Escrow Registry](docs/escrow-registry.md) | Schema, status enum, state machine |
| [Ledger Listener](docs/ledger-listener.md) | WebSocket, events, confirmations, reorg |
| [ConditionEvaluator](docs/condition-evaluator.md) | Deterministic release/cancel/hold policy |
| [Executors](docs/executors.md) | EscrowFinish and EscrowCancel executors |
| [Threat Model](docs/threat-model.md) | Assets, threats, mitigations |
| [Compliance](docs/compliance.md) | Compliance-neutral design description |
| [Developer Guide](docs/developer-guide.md) | Setup, extension points, testing |

---

## Project structure

```
xrpl-market-orchestrator/
├── README.md
├── LICENSE
├── docs/
│   ├── architecture.md
│   ├── escrow-lifecycle.md
│   ├── escrow-creation-example.md
│   ├── escrow-registry.md
│   ├── ledger-listener.md
│   ├── condition-evaluator.md
│   ├── executors.md
│   ├── threat-model.md
│   ├── compliance.md
│   ├── offchain-engine.md
│   └── developer-guide.md
├── backend/
├── frontend/
│   └── walletconnect/
└── scripts/
```

---

## Quick start

```bash
cp .env.example .env     # set XRPL_RELAYER_SEED and XRPL_PLATFORM_POOL_ADDRESS
cd backend
cargo build
cargo test
cargo run
```

Generate development credentials with the [XRPL testnet faucet](https://faucet.altnet.rippletest.net/).

The engine ships with a default deterministic [time-based policy](docs/condition-evaluator.md) and drives the EscrowFinish / EscrowCancel executors end to end. Plug in your own `ConditionEvaluator` for oracle- or manual-based release/cancel. The ledger WebSocket transport and on-chain submission are placeholders in this reference build — see the [developer guide](docs/developer-guide.md).

---

## License

See [LICENSE](LICENSE) for details.

---

**Paxa Media** — Reference implementation for XRPL escrow coordination.
