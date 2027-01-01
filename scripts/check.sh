#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if [ -f "$HOME/.cargo/env" ]; then
  # shellcheck disable=SC1091
  source "$HOME/.cargo/env"
fi

if [ "${1:-}" = "--install-hooks" ]; then
  git config core.hooksPath .githooks
  echo "Configured git hooks from .githooks"
  exit 0
fi

if [ "${1:-}" != "" ]; then
  echo "usage: $0 [--install-hooks]" >&2
  exit 1
fi

if ! cargo fmt --version >/dev/null 2>&1; then
  echo "rustfmt is not installed. Run: rustup component add rustfmt" >&2
  exit 1
fi
if ! cargo clippy --version >/dev/null 2>&1; then
  echo "clippy is not installed. Run: rustup component add clippy" >&2
  exit 1
fi

echo "==> cargo fmt"
cargo fmt --all -- --check

echo "==> cargo clippy"
cargo clippy --workspace --all-targets -- -D warnings

echo "==> dev database"
"$ROOT/scripts/dev-db.sh" up

echo "==> cargo test"
cargo test --workspace
