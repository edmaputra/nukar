# Monorepo for backend, web, and mobile

Backend (Rust crates), web apps, mobile app, and shared TypeScript packages live in this single repository, so an API contract change and its web/mobile consumers ship in one pull request. This maximizes code sharing between the POS terminal, admin dashboard, and mobile app, at the cost of one larger repository to navigate and path-filtered CI.

## Considered Options

- **Polyrepo**: rejected — split PRs across repositories for every cross-cutting feature, plus versioned package publishing for the shared API client and cart/tax logic.
