## Agent skills

### Issue tracker

GitHub Issues for `edmaputra/nukar`, managed with the `gh` CLI. See `docs/agents/issue-tracker.md`.

### Domain docs

Single-context: `GLOSSARY.md` at the repo root and `docs/adr/` for ADRs. See `docs/agents/domain.md`.

### Development workflow

Before running checks, tests, or changing migrations, read `docs/agents/workflow.md` (cargo env, dev Postgres up/reset, migration rebuild rule, `scripts/check.sh`).

### PR bodies

When writing a PR body that includes Mermaid diagrams, follow `docs/agents/pr-body.md` (no semicolons inside Mermaid blocks) and validate with `scripts/check-pr-body.sh`.
