# Rust modular monolith with hexagonal architecture

The backend is a Cargo workspace of `domain` (pure business rules, zero framework dependencies), `application` (use cases and ports), `infrastructure` (Postgres/Valkey/RabbitMQ adapters), and `api` (Axum presentation), with dependencies pointing inward. A modular monolith — not microservices — because the system is built and operated by one developer, and a single deployable keeps operations, transactions, and debugging proportionate to that reality while the crate boundaries preserve the option to extract a service later.

## Considered Options

- **Microservices from day one**: rejected — distributed transactions and per-service operational overhead for a solo-built product with no scaling pressure yet.
- **Single-crate Axum app**: rejected — framework and infrastructure types would leak into business rules, making the domain untestable in isolation.
