# Spec: Phase 1 MVP — Core POS Checkout Tracer

## Problem Statement

A solo developer needs to build the minimum sellable slice of the Cloud POS platform. An Indonesian merchant (the primary scenario is a café with a retail shelf) must be able to: be onboarded by the platform operator; set up a single store and a catalog (products with variants, modifier groups such as sugar level and extra shots, barcode-scanned stockable items, one category per product); have a cashier open a shift, build a draft order (modified drinks, stockable snack, ad-hoc item), record a single cash payment, complete the order with a receipt number and stock decrement; void an order in the same shift; and have the owner reconcile shift cash against expected and view a daily report attributed by business day in the store's timezone. All of this must run with organization-level data isolation enforced at the database layer from the first migration, on a single host with docker-compose and PostgreSQL only. The full target stack (Valkey, RabbitMQ, Kubernetes, Woodpecker, Meilisearch, OpenObserve) is adopted only when a concrete need triggers it, not upfront.

## Solution

A Rust Axum modular monolith (hexagonal: pure `domain`, use cases + ports in `application`, adapters in `infrastructure`, Axum presentation in `api`) on PostgreSQL with Row-Level Security organization isolation. Authorization follows the behaviour of the author's `ed-iam` library, ported to Rust behind an application port — no Java runtime — with platform-wide User identity, memberships to multiple organizations, a two-level Organization → Store scope tree, fail-closed scope boundaries, an effective-access snapshot (permissions, accessible scopes, active organization) resolved into short-lived JWT claims at login/refresh/switch, and an organization-context bridge that sets the RLS organization context from the verified active-organization claim. The platform operator creates the organization, its first owner, and the first store. The owner creates cashiers and catalog items. A cashier opens a shift, completes one-cash-payment orders, and voids in-shift; the owner issues refunds (post-sale), records stock adjustments, and closes shifts with cash reconciliation. Draft orders are mutable with no side effects; completed orders are immutable and snapshotted. Payments are modeled as a list from day one (one cash entry in MVP). Checkout is online-first, but every order carries a client-generated UUID and idempotency key from day one so offline sync (Phase 4) is additive.

## User Stories

1. As a Platform Operator, I want to create an Organization with a name and profile, so that a merchant can exist on the platform.
2. As a Platform Operator, I want to create the first Owner User of an Organization during onboarding, so that the merchant has an administrator who can manage their own store.
3. As a Platform Operator, I want to view an Organization's profile metadata (name, store count, created date), so that I can administer tenants without seeing their sales data.
4. As a Platform Operator, I want to suspend an Organization, so that I can disable a merchant that violates terms.
5. As a Platform Operator, I want no routine access to any Organization's Orders, sales, reports, or stock, so that platform operations remain scoped to tenant existence, not tenant data.
6. As a User, I want to sign in with email and password, so that I can establish a platform-wide identity.
7. As a User, I want to hold Memberships in multiple Organizations each with a role (Owner or Cashier), so that one person can own a café and cashier at another shop.
8. As a User, I want to choose the active Organization per session, so that my actions are scoped to the right tenant.
9. As an Owner, I want to create Stores within my Organization, so that I can manage multiple sales locations.
10. As an Owner, I want to edit a Store's settings (currency, timezone, single tax rate), so that pricing and day attribution match local practice.
11. As an Owner, I want the Store's timezone to define the Business Day used for reports, so that a late-night sale is attributed to the correct local day.
12. As an Owner, I want to create Categories, so that products are grouped for menu organization and reporting.
13. As an Owner, I want a Product to belong to at most one Category, so that reporting math stays unambiguous.
14. As an Owner, I want to create Products with a name and description, so that the catalog has named items.
15. As an Owner, I want to create Variants of a Product, each with price (integer minor units), SKU, barcode, and a stockable flag, so that I sell priced, stockable, scannable units.
16. As an Owner, I want a Product with no Variants to implicitly have one default Variant, so that single-item products are simpler to create.
17. As an Owner, I want barcode and SKU uniqueness scoped to my Organization, so that two merchants can sell the same packaged snack with the same barcode.
18. As an Owner, I want to create ModifierGroups attached to a Product with selection rules (required or optional, minimum and maximum picks), so that drinks can require exactly-one sugar level and allow any number of extras.
19. As an Owner, I want to create Modifiers within a ModifierGroup, each with a name and price delta, so that an extra shot can cost more.
20. As an Owner, I want to deactivate (not delete) a Product or Variant after it has been sold, so that past Order snapshots and reports stay joinable.
21. As an Owner, I want to truly delete a Product or Variant only if it has never been sold, so that I can clean up mistakes without corrupting history.
22. As an Owner, I want to create Cashier Users with Memberships to my Organization and assigned Store scope(s), so that a cashier can operate at assigned stores.
23. As an Owner, I want to view a daily report showing Gross (completions today), Refunds today, Voids today, and Net, attributed by Business Day, so that I can see the store's day performance.
24. As an Owner, I want past days' report totals to never be rewritten, so that closed days are frozen facts.
25. As an Owner, I want to record a Stock Adjustment with a reason and actor for a stockable Variant, so that recounts, damage, and expiry are auditable.
26. As an Owner, I want to issue a Refund (full or per line) for a Completed Order after a real sale, with restocking decided per line, so that returns are corrected without editing the original Order.
27. As a Cashier, I want to open a Shift at my Store with a counted opening float, so that selling can begin and cash is accountable.
28. As a Cashier, I want no sale to be possible before a Shift is open, so that every transaction is tied to an accountable period.
29. As a Cashier, I want to look up Products and Variants (by name or barcode scan), so that I can build an order quickly.
30. As a Cashier, I want to add Variants to a Draft Order with quantity, choosing Modifiers within their groups' selection rules, so that I sell configured items correctly.
31. As a Cashier, I want the price of each line to come from the catalog (no manual price override or discount), so that pricing stays consistent and auditable.
32. As a Cashier, I want to add an Ad-hoc Item (free-text name and price, untracked stock) to a Draft Order, so that I can sell one-off items not in the catalog.
33. As a Cashier, I want barcode scanners to work as keyboard input into the focused field, so that scanning requires no special driver in MVP.
34. As a Cashier, I want to record a single cash Payment against the Draft Order, so that I complete the sale with cash.
35. As a Cashier, I want the Order to complete when its Payments sum to its total, so that payment and completion are coupled.
36. As a Cashier, I want a Completed Order to receive a Receipt Number unique per Store over the Store's lifetime, so that the customer and I can reference the sale.
37. As a Cashier, I want stockable Variants to decrement stock on completion, and to allow sale into negative stock with a warning, so that I never lose a sale to a stock block.
38. As a Cashier, I want to view an on-screen receipt and print it via the browser (PDF), so that the customer gets a receipt without a thermal driver in MVP.
39. As a Cashier, I want to Void a Completed Order I rang in the same open Shift, with stockable lines restocked automatically, so that same-shift mistakes are corrected.
40. As a Cashier, I want to close my Shift with a counted cash amount reconciled against expected (float + cash payments − cash refunds), so that cash accountability is closed at end of period.
41. As a Cashier, I want only one open Shift per Store at a time, so that cash responsibility is unambiguous.
42. As a Customer, I want to buy items anonymously without a Customer record being required, so that walk-in sales are fast.
43. As a Customer, I want the option to be linked to the Order as a Customer reference, so that purchase history can be built later (CRM deferred).
44. As a Customer, I want to receive a receipt showing my items, modifiers, total, and Receipt Number, so that I have proof of purchase.
45. As a developer on a solo team, I want infrastructure (Valkey, RabbitMQ, Kubernetes, Woodpecker, Meilisearch, OpenObserve) added only when a concrete need appears, so that I don't operate unused platform surface before the first checkout works.

## Implementation Decisions

- **Modules built/modified**: `crates/domain` (entities: Organization, Store, User, Membership, Scope, Category, Product, Variant, ModifierGroup, Modifier, Order, OrderLine, Payment, Shift, StockLevel, StockAdjustment, Refund, Void; value objects: Money, ReceiptNumber, BusinessDay; invariants: immutable completed order, snapshot lines, shift one-per-cashier-per-store, receipt sequence per store), `crates/application` (use cases: onboard organization, create store/user/membership, manage catalog, open/close shift, draft order, complete order, void, refund, stock adjustment, daily report; ports: repository, authorization, clock), `crates/infrastructure` (Postgres repositories with RLS organization context, auth port implementation reimplementing ed-iam behaviour: JWT effective-access claims, membership/scope resolution, switch-active-organization), `crates/api` (Axum handlers/routes: auth/login, auth/switch-organization, catalog CRUD, orders, shifts, payments, voids/refunds, stock adjustments, reports; organization-context middleware setting `SET LOCAL app.current_organization_id`).
- **Authorization**: Rust port of ed-iam behaviour (ADR 0004) behind an application port; no Java runtime. Two-level scope (Organization root, Store children). EffectiveAccess snapshot (permissions, accessible scopes, active organization) encoded in short-lived JWT claims at login/refresh/switch. Middleware enforces from claims; RLS derives organization context from the verified active-organization claim, never a client-sent id. Groups/role inheritance, OIDC/MFA/magic-link, and the generic relation-tuple store deferred (ADR 0004).
- **Schema**: every business table carries `organization_id`; store-scoped tables additionally carry `store_id`; RLS enabled from the first migration (ADR 0003). `organization_id`/`store_id` columns present even when MVP UX is one store per organization, so the schema is multi-store-ready (ADR 0005).
- **Money**: IDR, integer minor units, never float. Shelf prices tax-inclusive; one configurable tax rate per Store; included-tax portion recorded on each Order line for later reports.
- **Order lifecycle**: Draft (mutable, no stock, no payment) → Completed (immutable, snapshotted lines/prices/modifiers/tax, receipt number assigned, stock decremented, payments summed to total). Completed Orders never edited; corrections are linked Refund/Void records with reasons. Order lines snapshot name, unit price, chosen modifiers with price deltas, and tax portion at sale time.
- **Payments**: list on the Order (method, amount) from day one; one cash entry in MVP. Order completes when payments sum to total. Tendered/change is terminal arithmetic, not stored.
- **Void vs Refund**: Void = same-Shift full cancellation by the ringing Cashier; stockable lines restock automatically. Refund = post-sale, Owner-only in MVP; restocking decided per line.
- **Shift**: one Cashier × one Store period; opened with counted float before any sale; closed with counted cash reconciled against expected; one open Shift per Cashier per Store.
- **Receipt Number**: per-Store lifetime sequence, assigned at completion; Drafts have none; Voids/Refunds keep the original number; never reused.
- **Business Day**: calendar day in Store's configured timezone (default Asia/Jakarta, Owner-editable); Orders store UTC instants; day derived, never from terminal clock.
- **Stock**: only stockable Variants tracked; stock may go negative (warn, surface to Owner); three movement sources (sale decrement, refund increment, Owner adjustment with reason).
- **Ad-hoc Item**: first-class Order line, free-text name/price, never stock-tracked, distinguishable in reports from catalog Variants.
- **Catalog identity**: barcode/SKU unique within Organization only; scan lookup never crosses Organizations.
- **Onboarding**: closed — Platform Operator creates Organization + first Owner + first Store; no public signup in MVP (ADR 0005 sequencing, roadmap closed-beta shape).
- **MVP roles**: Owner and Cashier only. Manager/Inventory/Accountant and per-action permission builder deferred.
- **Infrastructure**: Postgres + docker-compose on one host for the first milestone; Valkey, RabbitMQ, Kubernetes/Woodpecker, Meilisearch, OpenObserve adopted by concrete trigger only (ADR 0005).
- **Client resilience**: every Order carries a client-generated UUID and idempotency key from day one; no IndexedDB write-ahead queue or `/orders/sync` in MVP (offline sync is Phase 4, additive).
- **Printer**: ESC/POS thermal driver deferred to a post-MVP prototype; MVP receipt = on-screen + browser print/PDF.
- **Discounts/price overrides**: none in MVP; Ad-hoc Item is the pressure valve for negotiated sales.

## Testing Decisions

- **Good test**: tests external behaviour only (HTTP status, response body, database-visible side effects, RLS isolation), never implementation details (private functions, internal struct fields, SQL query text). A test that passes because the right rows exist in the right tables with the right `organization_id` is a good test; a test that passes because a specific repository method was called is not.
- **Primary seam**: HTTP API acceptance against real Postgres (docker-compose), exercising login/switch-organization, catalog CRUD, shift open/sell/close, void/refund, daily report. This single seam verifies use cases, effective-access scope checks, and RLS organization isolation together.
- **Domain unit seam**: pure `crates/domain` rules without infrastructure — Money integer math, ModifierGroup selection validation, Order totals, Shift expected-cash reconciliation, Business Day derivation in Store timezone. Fast, no database.
- **Browser smoke seam**: minimal Playwright journeys (Cashier checkout; Owner daily report) against the real API — deferred until the UI exists, not part of the first milestone.
- **Prior art**: none yet in this greenfield repo; the first tests establish the pattern (TDD per `/tdd`, one red-green slice at a time).
- **RLS isolation tests**: create two Organizations, attempt a cross-organization read as a user scoped to one, assert 404/empty (fail-closed); assert the middleware sets `app.current_organization_id` from the verified JWT claim.

## Out of Scope

- Discounts, coupons, promo codes, and promotion engine (Phase 2–3 roadmap).
- Split payment UI (data model supports a payment list; UI deferred).
- Offline POS sync: no IndexedDB write-ahead queue, no `/orders/sync` endpoint, no conflict resolution in MVP (client UUIDs + idempotency keys exist for later).
- Thermal ESC/POS printer driver (USB/LAN/BT): deferred to a post-MVP prototype.
- Public self-signup / email verification / password reset / billing surfaces (closed operator onboarding in MVP).
- CRM UI: customer search, loyalty points, purchase history per customer (Customer reference is nullable-modeled on Order only).
- Multi-store UX: store switcher, cross-store dashboard (Phase 2; schema is ready, UX is not).
- Generic relation-tuple store, groups, role inheritance, OIDC, MFA, magic-link (deferred per ADR 0004).
- Kubernetes, Woodpecker CI, Valkey, RabbitMQ, Meilisearch, OpenObserve in the first milestone (trigger-sequenced per ADR 0005).

## Further Notes

- The Phase 1 exit criteria is the tracer demo: operator onboards café → owner creates cashier + catalog (modifier drink, barcode stockable snack, category) → cashier opens shift → sells modified drink + snack + ad-hoc item for cash → completed order with receipt number, stock decremented → browser-printed receipt → same-shift void works → owner refund after close works → shift close reconciles cash → owner daily report by business day. Anything not listed above is deferred by definition.
- Terminology follows `GLOSSARY.md` (Organization, Store, Customer, User, Membership, Scope, Platform Operator, Owner, Cashier, Product, Variant, ModifierGroup, Modifier, Order, Draft, Completed, Payment, Void, Refund, Shift, Category, Receipt Number, Business Day, Stock Adjustment, Ad-hoc Item). The word "tenant" is banned from project language (see ADR 0003 and the glossary `_Avoid_ lists).
- Hard-to-reverse decisions recorded as ADRs 0001–0005: monorepo, Rust modular monolith/hexagonal, Postgres RLS organization isolation, ed-iam behaviour port in Rust (no Java), trigger-sequenced infrastructure.
