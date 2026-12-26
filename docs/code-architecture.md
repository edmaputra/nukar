# 🏛️ Cloud POS — Code Architecture & Repository Structure

> High-level engineering guidelines, repository strategy, directory layout, and architectural patterns for the Cloud POS platform, where an Organization operates multiple Stores. Domain language follows [`GLOSSARY.md`](../GLOSSARY.md); hard-to-reverse choices are recorded in [`docs/adr/`](adr/).

---

## 1. Repository Strategy: Monorepo vs. Polyrepo

### **Recommendation: Monorepo**

For this project, placing Backend (Rust) and Frontend/Mobile (React + React Native) into a **single monorepo** is strongly recommended. 

Choosing **React (Web) + React Native (Mobile)** makes the monorepo architecture **even more powerful** because your entire client-side ecosystem shares a unified **TypeScript** foundation.

| Dimension | Monorepo (Recommended) | Polyrepo |
|---|---|---|
| **Code Sharing (Web + Mobile)** | **Maximum.** `pos-terminal`, `admin-dashboard`, and `mobile` share the exact same API client, cart math, tax rules, and validation schemas from `packages/`. | Zero code sharing or painful git submodules / private npm registry overhead. |
| **API Contract Sync** | **Instant & Type-Safe.** Backend OpenAPI / TypeScript bindings update in the same PR as Web and Mobile changes. | Fragile. Requires versioning npm packages, cross-repo coordination, and loose synchronization. |
| **Atomic Feature Releases** | **1 PR = Full Feature.** DB migration + Rust endpoints + Cashier UI + Mobile updates deployed together. | Split across 4+ PRs with coordination bottlenecks. |
| **CI/CD Efficiency** | **Optimized with Woodpecker path filters.** Only builds what changed (`crates/**` vs. `apps/pos-terminal/**` vs. `apps/mobile/**`). | Duplicate pipeline templates and credential configs across multiple repos. |
| **Developer Velocity** | Single language (TypeScript) across all client apps, one git history, one issue tracker, one search scope. | Higher cognitive overhead and context switching across 4 separate repositories. |

---

## 2. System Architecture: Modular Monolith (Clean / Hexagonal Architecture)

The backend is built as a **Modular Monolith** using **Cargo Workspaces**. It follows **Clean / Hexagonal Architecture (Ports and Adapters)** to separate pure business rules from infrastructure details (Axum, SQLx, Valkey, RabbitMQ).

```
                      ┌──────────────────────────────────────────────┐
                      │              Drivers / External              │
                      │  (Axum HTTP, Cashier Terminals, Webhooks)    │
                      └──────────────────────┬───────────────────────┘
                                             │ HTTP / WebSockets
                                             ▼
┌─────────────────────────────────────────────────────────────────────────────────┐
│ crates/api (Presentation Layer)                                                 │
│ • Axum handlers & routing      • Request DTOs & Validation                      │
│ • Organization context middleware • OpenAPI (utoipa) specs                 │
└────────────────────────────────────┬────────────────────────────────────────────┘
                                     │ Calls Use Cases
                                     ▼
┌─────────────────────────────────────────────────────────────────────────────────┐
│ crates/application (Use Cases & Business Workflows)                            │
│ • ProcessCheckoutUseCase       • ReconcileShiftUseCase                          │
│ • SyncOfflineOrdersUseCase     • Ports / Traits (Repository, Publisher, Cache) │
└──────────────────┬─────────────────────────────────────────▲────────────────────┘
                   │ Operates on Domain                      │ Implements Ports
                   ▼                                         │
┌────────────────────────────────────────┐ ┌─────────────────┴────────────────────┐
│ crates/domain (Pure Business Logic)    │ │ crates/infrastructure (Adapters)      │
│ • Entities (Order, Product, Store, ...)│ │ • Postgres + SQLx (RLS repos)        │
│ • Value Objects (Money, SKU, Barcode)  │ │ • Valkey (Cache & Distributed Lock)  │
│ • Invariant rules (Tax, Discounts)     │ │ • RabbitMQ (Event Publisher & Worker)│
│ • Zero external framework dependencies │ │ • OpenObserve (Tracing / Telemetry)  │
└────────────────────────────────────────┘ └──────────────────────────────────────┘
```

### Core Architecture Rules:
1. **Dependency Rule**: Dependencies point inward. `domain` has **zero** dependencies on databases, web frameworks, or queues.
2. **Organization Isolation**: Every database interaction sets the PostgreSQL session organization context (`SET LOCAL app.current_organization_id = $1`) to enforce Row-Level Security (RLS) automatically at the DB engine level (see [ADR 0003](adr/0003-postgres-rls-organization-isolation.md)).
3. **Pluggable Adapters**: Interfaces (Rust `traits`) are defined in `crates/application` or `crates/domain`, and implemented in `crates/infrastructure`.

---

## 3. Directory Layout & Code Structure

The repository organizes backend crates, frontend applications, shared packages, and deployment configurations cleanly:

```
nukar/
├── .woodpecker/                         # Woodpecker CI/CD pipeline definitions
│   ├── backend.yaml                     # Runs on crates/** changes (Rust test + build)
│   ├── frontend.yaml                    # Runs on apps/** changes (Vite build)
│   └── deploy.yaml                      # K8s deploy step (Helm upgrade)
├── apps/                                # Client Applications (pnpm workspace)
│   ├── pos-terminal/                    # Cashier POS Web/PWA (React + Vite)
│   │   ├── src/
│   │   │   ├── features/                # Cashier UI (checkout, barcode scan, cart)
│   │   │   └── lib/
│   │   │       ├── offline/             # IndexedDB write-ahead queue & sync
│   │   │       └── printer/             # ESC/POS thermal printer driver (USB/LAN/BT)
│   │   └── package.json
│   ├── admin-dashboard/                 # Store Manager & Owner Portal (React + Vite)
│   │   ├── src/features/                # (inventory, catalog, reports, stores, staff)
│   │   └── package.json
│   └── mobile/                          # Store Owner Mobile App (React Native / Expo)
│       ├── src/screens/                 # Dashboard, real-time alerts, quick sales view
│       ├── app.json                     # Expo configuration
│       └── package.json
├── crates/                              # Backend Micro-Crates (Cargo Workspace)
│   ├── domain/                          # Pure business entities & invariant rules
│   │   ├── src/
│   │   │   ├── catalog/                 # Product, Category, Variant, Modifier
│   │   │   ├── inventory/               # StockLevel, StockTransfer, StockAdjustment
│   │   │   ├── order/                   # Order, OrderItem, SplitPayment, Refund
│   │   │   └── shift/                   # CashRegisterShift, DrawerReconciliation
│   │   └── Cargo.toml
│   ├── application/                     # Application use cases, DTOs & port definitions
│   │   ├── src/
│   │   │   ├── use_cases/               # Orchestrates business transactions
│   │   │   └── ports/                   # Rust traits for DB repos, Valkey, RabbitMQ
│   │   └── Cargo.toml
│   ├── infrastructure/                  # External adapters and implementations
│   │   ├── src/
│   │   │   ├── persistence/postgres/    # SQLx queries with Postgres RLS
│   │   │   ├── cache/valkey/            # Valkey caching & redlock implementation
│   │   │   ├── events/rabbitmq/         # RabbitMQ consumers & publishers
│   │   │   └── telemetry/               # OpenObserve / OTel tracing setup
│   │   └── Cargo.toml
│   ├── api/                             # HTTP Presentation Layer (Axum server)
│   │   ├── src/
│   │   │   ├── routes/                  # Endpoint routing
│   │   │   ├── handlers/                # HTTP request handling & status codes
│   │   │   ├── middleware/              # Auth, Organization Context, Rate Limiting
│   │   │   └── main.rs                  # Server entrypoint
│   │   └── Cargo.toml
│   └── common/                          # Shared types, error handling, organization models
│       └── Cargo.toml
├── packages/                            # Shared Libraries (Consumed by Web & Mobile)
│   ├── api-client/                      # Auto-generated typed API client (from Rust OpenAPI)
│   ├── shared-logic/                    # Reusable TanStack Query hooks, Zustand stores, cart math
│   ├── ui-components/                   # Shared UI primitives / design system (Tailwind / NativeWind)
│   └── utils/                           # Currency formatting (IDR/USD), tax math, date helpers
├── deploy/                              # Infrastructure & Deployment Manifests
│   ├── docker/                          # Dockerfiles (Multi-stage Rust & Node builds)
│   │   ├── Dockerfile.backend
│   │   └── Dockerfile.frontend
│   ├── helm/                            # Helm charts for local & prod Kubernetes
│   │   └── pos-chart/
│   └── compose/                         # Local development dependencies
│       └── docker-compose.dev.yml       # Postgres, Valkey, RabbitMQ, OpenObserve
├── Cargo.toml                           # Cargo workspace definition
├── pnpm-workspace.yaml                  # pnpm workspace definition
└── README.md
```

---

## 4. Engineering Best Practices

### 4.1 Schema-Driven Types & API Generation
* **Single Source of Truth**: The Rust `api` crate generates an OpenAPI v3 spec using [`utoipa`](https://github.com/juhaku/utoipa) or TypeScript definitions via [`ts-rs`](https://github.com/Aleph-Alpha/ts-rs) on build.
* **Frontend Generation**: An npm script runs `openapi-typescript` to update `packages/api-client`. The frontend gets compile-time verification when backend endpoints or types change.

### 4.2 Rust Performance & Fast CI Caching
* **Cargo Workspace**: Split into logical crates (`domain`, `application`, `infrastructure`, `api`) so changing a route in `api` does not trigger re-compilation of `domain` or `infrastructure`.
* **Woodpecker Build Cache**: Mount a Kubernetes PersistentVolumeClaim (PVC) into Woodpecker build pods targeting `/root/.cargo` and `/app/target`. This cuts Rust CI build times from ~10 minutes down to ~30 seconds.
* **Database Queries**: Use `sqlx::query!` for compile-time verified SQL queries against a live or offline schema (`sqlx-data.json`).

### 4.3 Organization Isolation Pattern (PostgreSQL RLS)
* Never rely solely on application-level `WHERE organization_id = ...` filters.
* All tables include `organization_id UUID NOT NULL`.
* Axum organization-context middleware extracts `organization_id` from the validated JWT claims. Claims carry the effective-access snapshot (permissions, accessible scopes, active Organization) resolved server-side at login/refresh/switch from the User's Memberships — never a client-sent Organization id (see [ADR 0004](adr/0004-ed-iam-behaviour-port-in-rust.md)).
* Each database connection in the transaction runs:
  ```sql
  SET LOCAL app.current_organization_id = '123e4567-e89b-12d3-a456-426614174000';
  ```
* PostgreSQL Row-Level Security automatically blocks cross-Organization data leaks even in the event of an application logic bug.

### 4.4 Offline-Resilient Cashier Architecture (PWA)
* **Timing**: this is the target design (roadmap Phase 4). MVP checkout is online-first, but every Order carries a client-generated UUID and idempotency key from day one, so offline sync later is additive rather than a re-architecture.
* The `pos-terminal` app utilizes **IndexedDB** as an offline write-ahead log.
* When online: Orders post directly to the Rust backend API.
* When offline: Orders save to IndexedDB with a local UUID, print receipts immediately, and enter a retry queue.
* On reconnection: The background sync worker posts queued orders to `/api/v1/orders/sync` with idempotency keys. RabbitMQ processes asynchronous post-sale tasks (inventory sync across other stores, loyalty point calculation).

---

## 5. Development Workflow (Local Cluster)

> **Sequencing** ([ADR 0005](adr/0005-trigger-sequenced-infrastructure.md)): the workflow below is the target once infrastructure triggers fire. The first milestone runs on a single host with `docker-compose.dev.yml` (Postgres only); Valkey, RabbitMQ, Kubernetes/Woodpecker, and OpenObserve are adopted when a concrete need appears, not before.

```
[ Developer Branch ]
       │
       │ (pnpm dev & cargo run -- with docker-compose.dev.yml)
       ▼
[ Git Push to Local Git / Gitea / GitHub ]
       │
       ▼
[ Woodpecker CI (in Local K8s Cluster) ]
       ├── [Path Filter: crates/**] ──> Run `cargo test` & `kaniko` build backend image
       ├── [Path Filter: apps/**]   ──> Run `pnpm test` & `kaniko` build frontend image
       └── [Branch: main]           ──> Run `helm upgrade --install` to local K8s
```
