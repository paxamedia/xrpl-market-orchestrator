# Security Policy

## Scope and status

The xrpl-market-orchestrator is a **reference implementation**. Some components
(the ledger WebSocket transport and on-chain transaction submission) are
intentionally placeholders, and the bundled registry is in-memory. Do not deploy
it as-is to handle real value without completing those integrations and an
independent review. See [docs/threat-model.md](docs/threat-model.md) for assets,
threats, and mitigations.

## Reporting a vulnerability

Please report suspected vulnerabilities **privately**. Do not open a public issue
with exploit details.

- Preferred: GitHub's private vulnerability reporting ("Report a vulnerability"
  under the repository's **Security** tab).
- If that is unavailable, open a minimal public issue asking a maintainer to make
  private contact, without including any exploit details.

Please include a description, reproduction steps, affected version/commit, and any
suggested remediation. We aim to acknowledge reports within a few business days.

## Operator responsibilities

If you build on this engine, you are responsible for:

- **Key management** — settlement account keys and fulfillment secrets must be
  isolated (HSM or a dedicated secret manager). Never commit secrets; `.env` is
  git-ignored.
- **External data trust** — validate and constrain any data fed to a
  `ConditionEvaluator`; document the trust boundary for oracles and time sources.
- **Confirmation depth and reorg handling** — tune confirmation depth for your
  risk tolerance and reconcile the registry against the ledger.
- **Compliance** — see [docs/compliance.md](docs/compliance.md); this project takes
  no position on regulatory classification.
