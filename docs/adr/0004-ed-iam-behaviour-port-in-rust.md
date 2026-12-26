# Port ed-iam's authorization behaviour to Rust; no Java runtime

Authorization follows the behaviour of the author's `ed-iam` library (Java/Spring): platform-wide User identity, memberships to multiple Organizations, a two-level Organization → Store scope tree, fail-closed scope boundaries, an effective-access snapshot (permissions, scopes, active Organization) resolved into JWT claims at login/refresh/switch, and an organization-context bridge into the host. The behaviour is reimplemented in Rust behind an application port — the project runs no Java runtime — because running ed-iam as a separate Java service would add a second stack to operate solo, break transactional Organization+Owner+Store creation into a cross-service saga, require reimplementing its resource-server checks in Rust anyway, and leak the library's tenant vocabulary into a project whose canonical term is Organization. Groups/role inheritance, OIDC/MFA/magic-link, and the generic relation-tuple store are deliberately deferred until a concrete need (e.g. an external Accountant scoped to one Store) appears.

## Considered Options

- **Run ed-iam as a separate Java auth service**: rejected for the reasons above; revisit only if turnkey IAM administration becomes worth a second runtime.
- **Plain membership-table RBAC with hard-coded role checks**: rejected as the end state — access rules here are relational (Store-scoped managers, per-action permissions, cross-Organization Users), which the ported model expresses natively.
