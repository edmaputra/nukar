# Development workflow

How to run checks, tests, and the dev database in this repo.

## Toolchain

Scripts add `$HOME/.cargo/bin` through `$HOME/.cargo/env` when present. In an interactive shell run:

```bash
source $HOME/.cargo/env
```

The check command needs `rustfmt` and `clippy`:

```bash
rustup component add rustfmt clippy
```

## Dev Postgres

The dev database runs from `deploy/compose/docker-compose.dev.yml` on `127.0.0.1:5432` (`nukar` / `nukar_dev_password`, database `nukar`). Integration tests use the hardcoded URL in `crates/server/tests/common/mod.rs`, so the database must be up before running them.

```bash
scripts/dev-db.sh up      # start if needed and wait until ready
scripts/dev-db.sh status  # container status and port check
scripts/dev-db.sh reset   # down -v, then up: destroys dev data
```

`scripts/dev-db-reset.sh` is a shortcut for `scripts/dev-db.sh reset`.

If `cargo test` fails with `PoolTimedOut` or a connection error, run `scripts/dev-db.sh up`.

## Migrations

`sqlx::migrate!` embeds `crates/infrastructure/migrations` at compile time. `crates/infrastructure/build.rs` prints `cargo:rerun-if-changed=migrations`, so Cargo rebuilds when migration files are added or edited. Do not work around stale migrations with a manual `touch`.

Editing a migration that has already been applied changes its checksum and migrations will fail on the next run. Reset the dev database after editing or squashing an applied migration:

```bash
scripts/dev-db-reset.sh
```

## Checks and tests

Run everything in one command:

```bash
scripts/check.sh
```

It runs, in order:

1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `scripts/dev-db.sh up`
4. `cargo test --workspace`

For faster inner loops, run single targets directly (with the dev database up):

```bash
cargo test -p nukar-domain
cargo test -p nukar-server --test shift
```

The same steps run in CI (`.github/workflows/ci.yml`) on pushes to `main` and on pull requests.

### Pre-commit hook

Install the tracked hook once per clone:

```bash
scripts/check.sh --install-hooks
```

This sets `core.hooksPath` to `.githooks`, whose `pre-commit` hook runs `scripts/check.sh`.

## Test data cleanup

Integration tests share one dev database and clean up after themselves. `crates/server/tests/common/mod.rs::cleanup` deletes Organization-owned tables in reverse foreign-key order. When you add an Organization-owned table, add a `DELETE` for it there before any table it references.
