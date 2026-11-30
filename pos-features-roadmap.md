# ☁️ Cloud POS — Features & Roadmap

> A cloud-based, multi-tenant Point-of-Sale application where one person/organization can manage multiple stores from a single account.

---

## 1. Vision & Core Principles

| Principle | Description |
|---|---|
| **Cloud-First** | Fully hosted SaaS — no on-premise installation required |
| **Multi-Tenant** | Shared infrastructure with strict data isolation per organization |
| **Multi-Store** | One org account can create and manage N stores independently |
| **Offline-Resilient** | Cashier terminals continue working during internet outages and sync when back online |
| **Mobile-Ready** | Responsive web + native mobile companion for owners on the go |
| **Extensible** | Plugin/integration-ready architecture (payment gateways, accounting, delivery, etc.) |

---

## 2. User Roles (per Organization)

| Role | Access |
|---|---|
| **Owner / Super Admin** | Full access across all stores, billing, subscription |
| **Store Manager** | Full access scoped to assigned store(s) |
| **Cashier / Staff** | POS terminal, basic product lookup, refund (if permitted) |
| **Inventory Staff** | Stock management, purchase orders, receiving |
| **Accountant** | Reports, tax, financial dashboards (read-only or limited write) |

---

## 3. Feature Breakdown

### 3.1 🏢 Organization & Store Management
- Organization registration & profile
- Create / edit / deactivate stores
- Per-store settings (currency, timezone, tax rules, receipt template)
- Store grouping / tagging (e.g., by region)
- Centralized dashboard with cross-store overview

### 3.2 🛒 Product & Catalog Management
- Product CRUD (name, SKU, barcode, images, description)
- Categories & subcategories
- Product variants (size, color, etc.)
- Composite / bundle products
- Modifier groups (add-ons, toppings — great for F&B)
- Price tiers (per store, per customer group)
- Bulk import / export (CSV, Excel)
- Centralized catalog with per-store overrides (availability, pricing)

### 3.3 📦 Inventory Management
- Real-time stock tracking per store
- Low-stock & out-of-stock alerts
- Stock transfer between stores
- Purchase orders & supplier management
- Goods receiving & stock adjustments
- Stock-take / physical inventory count
- Inventory valuation (FIFO, weighted average)
- Batch / lot tracking & expiry date management

### 3.4 💳 Sales & Checkout (POS Terminal)
- Intuitive cashier UI (grid/list view, quick-search, barcode scan)
- Cart management (add, remove, quantity, notes)
- Discount application (item-level, cart-level, percentage, fixed)
- Coupon / promo code redemption
- Hold & recall transactions
- Split payment (cash + card, etc.)
- Multi-payment method support
- Custom sale / open price items
- Return & refund processing
- Void transactions (with approval workflow)
- Shift open / close with cash drawer reconciliation

### 3.5 💰 Payment Processing
- Cash
- Integrated card terminal (Stripe, Square, Midtrans, Xendit, etc.)
- QR code payments (GoPay, OVO, Dana, ShopeePay, etc.)
- Bank transfer
- Store credit / gift card
- Pay-later / installment (via 3rd-party)
- Multi-currency support
- Automatic change calculation

### 3.6 🧾 Receipts & Invoices
- Digital receipt (email, SMS, WhatsApp)
- Thermal printer receipt (58mm / 80mm)
- Customizable receipt templates (logo, footer, promo message)
- Invoice generation for B2B customers
- Receipt reprint / resend

### 3.7 👥 Customer Management (CRM-lite)
- Customer database (name, phone, email, address)
- Purchase history per customer
- Customer groups / segments
- Loyalty points program
- Store credit / balance management
- Birthday & anniversary reminders
- Customer-facing display (optional)

### 3.8 🎁 Promotions & Loyalty
- Time-based promotions (happy hour, weekend deals)
- Buy-X-Get-Y promotions
- Minimum purchase discounts
- First-time customer discounts
- Loyalty point earn & redeem rules
- Membership tiers (Bronze, Silver, Gold, etc.)
- Referral program
- Coupon code generator

### 3.9 📊 Reporting & Analytics
- **Sales reports** — daily, weekly, monthly, custom range
- **Product performance** — best sellers, slow movers
- **Staff performance** — sales per cashier
- **Inventory reports** — stock levels, valuation, movement
- **Financial summary** — revenue, cost, gross profit
- **Tax reports** — taxable vs non-taxable sales
- **Customer insights** — new vs returning, lifetime value
- **Cross-store comparison** dashboard
- Export to PDF / Excel
- Scheduled email reports

### 3.10 🔐 Access Control & Security
- Role-based access control (RBAC) with custom roles
- Per-action permissions (e.g., allow refund, allow discount > 20%)
- Audit trail / activity log (who did what, when)
- Two-factor authentication (2FA)
- Session management & auto-logout
- IP allowlisting (optional)
- Data encryption at rest & in transit

### 3.11 🧮 Tax & Compliance
- Configurable tax rates per store / product category
- Tax-inclusive vs tax-exclusive pricing
- Multi-tax support (e.g., PPN + service charge)
- Tax invoice generation (Faktur Pajak for Indonesia)
- End-of-day Z-report
- Compliance-ready transaction logging

### 3.12 🔌 Integrations & API
- RESTful public API for 3rd-party integrations
- Webhook notifications (new sale, low stock, etc.)
- Accounting software (Jurnal.id, Xero, QuickBooks)
- E-commerce sync (Shopify, WooCommerce, Tokopedia, Shopee)
- Delivery platforms (GoFood, GrabFood, ShopeeFood)
- Kitchen Display System (KDS) for F&B
- Zapier / Make connector

### 3.13 ⚙️ Platform & Subscription
- Subscription plans (Free tier, Pro, Enterprise)
- Usage-based billing (per store, per transaction volume)
- In-app onboarding wizard
- Multi-language support (Bahasa Indonesia, English first)
- White-label option (for resellers / franchises)
- Help center & live chat support
- System status page

---

## 4. Tech Stack Decisions

| Layer | Technology | Rationale / Details |
|---|---|---|
| **Frontend (POS Terminal)** | React / Next.js (PWA) | Offline support, barcode & thermal receipt printer integration |
| **Frontend (Admin Dashboard)** | React / Next.js | Centralized multi-store management portal |
| **Mobile App** | **React Native** (Expo) | Owner companion app for live dashboards, push alerts, and store overview |
| **Backend API** | **Rust** (Axum + Tokio + SQLx) | Zero-GC latency, memory safety, minimal CPU/RAM footprint |
| **Database** | PostgreSQL | Multi-tenant isolation with Row-Level Security (RLS) |
| **Cache & Locks** | **Valkey** | Open-source Redis drop-in fork; session cache, cart state, inventory locks |
| **Search** | Meilisearch / Elasticsearch | Fast fuzzy product & customer lookup |
| **Queue / Events** | **RabbitMQ** | Transactional task queues, DLQ, async receipt & webhook dispatch |
| **Storage** | S3-compatible (MinIO / S3) | Product images, receipts, report exports |
| **Auth** | Custom JWT + OAuth2 / Keycloak | Multi-tenant RBAC & store-level permissions |
| **Payments** | Stripe / Midtrans / Xendit SDK | Cards, QRIS, e-wallets, bank transfers |
| **Infra** | Kubernetes | Local cluster (dev/CI) & cloud deployment |
| **CI/CD** | **Woodpecker CI** | All-in-one CI/CD in local K8s cluster with PVC build caching for fast Rust compilation |
| **Monitoring & Observability** | **OpenObserve** | All-in-one logs, metrics, and traces via OpenTelemetry, S3-backed storage |

> 📖 **Detailed Architecture & Code Structure Guide**: See [docs/code-architecture.md](docs/code-architecture.md) for monorepo layout, Hexagonal/Clean architecture guidelines, Cargo workspace structure, and local K8s development workflows.

---

## 5. Roadmap

### 🏁 Phase 0 — Foundation (Weeks 1–4)
> Project setup, architecture, core infrastructure

- [x] Finalize tech stack & architecture design (see [docs/code-architecture.md](docs/code-architecture.md))
- [x] Define monorepo layout & code architecture
- [ ] Set up monorepo / project structure scaffolding
- [ ] Database schema design (multi-tenant with RLS)
- [ ] Authentication & authorization service
- [ ] CI/CD pipeline
- [ ] Dev / staging / production environments
- [ ] API scaffolding & documentation (OpenAPI)

### 🚀 Phase 1 — MVP / Core POS (Weeks 5–12)
> Enough to run a single store

- [ ] Organization & store setup (single store)
- [ ] Product management (CRUD, categories, variants)
- [ ] Basic inventory (stock tracking, adjustments)
- [ ] **POS checkout screen** (the heart of the app)
- [ ] Cash payment
- [ ] Receipt printing (thermal) & digital receipt
- [ ] Shift management (open/close, cash reconciliation)
- [ ] Basic sales reports (daily summary, product breakdown)
- [ ] User management (owner, cashier roles)
- [ ] **Internal alpha testing**

### 📈 Phase 2 — Multi-Store & Payments (Weeks 13–20)
> Scale to multiple stores, add real payment integrations

- [ ] Multi-store support (store switcher, per-store settings)
- [ ] Cross-store dashboard & reporting
- [ ] Integrated payment gateway (card, QR, e-wallet)
- [ ] Split payment
- [ ] Discount & coupon system
- [ ] Return & refund workflow
- [ ] Barcode scanning support
- [ ] Stock transfer between stores
- [ ] Purchase orders & supplier management
- [ ] Tax configuration & reports
- [ ] **Closed beta with select merchants**

### 🧲 Phase 3 — Customers & Loyalty (Weeks 21–26)
> Drive repeat business for merchants

- [ ] Customer database & profiles
- [ ] Purchase history & insights
- [ ] Loyalty points (earn & redeem)
- [ ] Membership tiers
- [ ] Promotions engine (time-based, BOGO, etc.)
- [ ] Gift cards & store credit
- [ ] Customer-facing display mode
- [ ] Email / WhatsApp marketing integration

### 📱 Phase 4 — Mobile & Offline (Weeks 27–32)
> Reach merchants everywhere

- [ ] PWA offline mode for POS terminal
- [ ] Background sync & conflict resolution
- [ ] Mobile app for store owners (dashboard, alerts)
- [ ] Push notifications (low stock, daily summary, big sales)
- [ ] Mobile-optimized POS for tablet

### 🔌 Phase 5 — Integrations & Ecosystem (Weeks 33–40)
> Connect to the merchant's existing tools

- [ ] Public REST API & API key management
- [ ] Webhooks
- [ ] Accounting integration (Jurnal.id, Xero)
- [ ] E-commerce sync (Shopify, Tokopedia)
- [ ] Food delivery platform integration (GoFood, GrabFood)
- [ ] Kitchen Display System (KDS)
- [ ] Zapier / Make connector

### 🏢 Phase 6 — Enterprise & Scale (Weeks 41–52)
> Features for larger businesses & franchise operations

- [ ] White-label / franchise mode
- [ ] Advanced analytics & AI insights (demand forecasting, etc.)
- [ ] Multi-currency support
- [ ] Advanced RBAC with custom role builder
- [ ] SSO (SAML / OIDC)
- [ ] Subscription & billing engine
- [ ] SLA-backed enterprise support tier
- [ ] SOC 2 / ISO 27001 compliance preparation

---

## 6. Success Metrics (KPIs)

| Metric | Target (Year 1) |
|---|---|
| Registered Organizations | 500+ |
| Active Stores | 1,000+ |
| Monthly Transactions Processed | 1M+ |
| Uptime | 99.9% |
| Avg Checkout Time | < 8 seconds |
| Merchant Churn Rate | < 5% / month |
| NPS (Net Promoter Score) | > 50 |

---

## 7. Open Questions & Decisions Needed

> [!IMPORTANT]
> These items need your input before we begin Phase 0.

1. **Target Market** — Are we focusing on a specific vertical first (F&B / retail / services), or building general-purpose from day one?
2. **Geography** — Indonesia-first, or multi-country from the start? (Affects payment gateways, tax rules, language)
3. **Pricing Model** — Freemium with limits? Per-store monthly fee? Transaction-based fee? Hybrid?
4. **Tech Stack Preference** — Do you have a preference for backend language (Go / Node / Rust)? Frontend framework?
5. **Team Size** — How many developers will work on this? (Affects timeline estimates)
6. **Offline Requirement** — Is offline POS a must-have for MVP, or can it wait until Phase 4?
7. **Hosting Region** — Specific cloud provider or region preference? (GCP Jakarta, AWS Singapore, etc.)
8. **Existing Assets** — Any existing codebase, designs, or brand guidelines to incorporate?

---

*Document created: November 18, 2026 · Last updated: November 18, 2026*
