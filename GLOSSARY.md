# Cloud POS

A cloud-based point-of-sale platform where an **Organization** sells to **Customers** through its **Stores**.

## Language

**Organization**:
A merchant business that owns one or more **Stores**.
_Avoid_: Tenant, account, customer

**Store**:
A sales location owned by an **Organization**, at which **Customers** buy and stock is held.
_Avoid_: Outlet, branch

**Customer**:
A person who buys from a **Store**. Never the **Organization** that operates the store.
_Avoid_: Client, buyer, account

**User**:
A person with a platform-wide identity who signs in. A User may hold **Memberships** in several **Organizations**, each with its own role, and chooses the active Organization per session.
_Avoid_: Account

**Membership**:
The link between a **User** and an **Organization**, carrying that User's role in that Organization (Owner or Cashier).
_Avoid_: User scope

**Scope**:
A boundary of access: an **Organization** root scope with **Store** scopes beneath it. An Owner holds the Organization scope; a Cashier holds assigned Store scope(s); a Platform Operator holds no Organization or Store scope.
_Avoid_: Tenant boundary

**Platform Operator**:
A **User** acting on the platform itself, for every **Organization**. Holds platform permissions and no Organization or **Store** scope, so scope boundaries give no access to an **Organization**'s sales data.
_Avoid_: Super Admin, admin

**Owner**:
A **User** whose **Membership** role gives full access within their **Organization** (its Organization **Scope**, including settings and other **Users**).
_Avoid_: Super Admin

**Cashier**:
A **User** who operates a **Store**'s point of sale: product lookup and checkout, within their assigned Store **Scope**(s).
_Avoid_: Staff

**Product**:
A named item sold by a **Store**, in one or more **Variants**.
_Avoid_: Item

**Variant**:
A priced, sellable form of a **Product**. Price, SKU, barcode, and stock belong to the Variant; a Product with no variants has one default Variant.
_Avoid_: SKU (for the Variant itself)

**ModifierGroup**:
A set of choices attached to a **Product**, with selection rules (required or optional, minimum and maximum picks).
_Avoid_: Option group, add-on group

**Modifier**:
A single choice within a **ModifierGroup**, with a name and a price delta. The Modifiers chosen on a sale are snapshotted onto the Order.
_Avoid_: Add-on, option, topping (topping is only an example)

**Stock Adjustment**:
A manual correction to a **Store**'s stock of a stockable **Variant**, recorded with a reason and an actor.
_Avoid_: Stock edit

**Ad-hoc Item**:
A sale line created at checkout with a free-text name and price, not from the catalog, and never stock-tracked.
_Avoid_: Open-price item, custom sale

**Order**:
A **Customer**'s purchase at a **Store**, starting as a mutable **Draft** and becoming an immutable **Completed** Order when paid. Completed Orders are snapshotted and never edited; corrections are linked **Refund** or **Void** records.
_Avoid_: Transaction, Sale, Purchase

**Draft** (Draft Order):
An **Order** still being built at the terminal. Mutable, with no stock moved and no payment taken.
_Avoid_: Cart (interface language, not domain language)

**Completed** (Completed Order):
A paid **Order**. Immutable, with its lines, prices, Modifiers, and tax snapshotted at sale time.
_Avoid_: Closed (that is a **Shift**)

**Payment**:
Money recorded against an **Order**, with a method and amount. An Order may carry several Payments; it completes when they sum to its total.
_Avoid_: Tender

**Void**:
A full cancellation of a **Completed** Order in the same open **Shift** by the **Cashier** who rang it. Stockable lines restock automatically.
_Avoid_: Cancel (the resulting record is a Void)

**Refund**:
A reversal, in full or per line, of a **Completed** Order after a real sale. Restricted to the **Owner** in MVP; restocking is decided per line.
_Avoid_: Return (the physical goods; the record is a Refund)

**Shift**:
One **Cashier**'s opened period at one **Store**, from a counted opening float to a counted close reconciled against the cash moved.
_Avoid_: CashRegisterShift

**Category**:
A grouping of **Products** for menu organization and reporting. A Product is in at most one Category.
_Avoid_: Department, shelf

**Receipt Number**:
The human-facing sequential number of a **Completed** Order, unique per **Store** over the Store's lifetime and assigned at completion. Drafts have none; Voids and Refunds keep the original number.
_Avoid_: Order ID (the internal identifier), invoice number

**Business Day**:
A calendar day in a **Store**'s configured timezone, used for reporting and day attribution. Orders store UTC instants; the **Business Day** is derived, never taken from the terminal clock.
_Avoid_: Today (ambiguous without a timezone)
