# ADR-0002: Authentication and farm-scoped authorization

- Status: Accepted
- Date: 2026-11-30 (reviewed & accepted 2026-12-03)
- Issues: #37

## Context

Today Next.js issues a 7-day HS256 JWT in a cookie. Roles FARMER/WORKER/ADMIN are global, stored in
`user_role`. Role checks are written per route and are missing on some (`/api/admin/workers`), and
some deletes are not scoped to the owner (`StockService.delete`). Django has no authentication at all.

## Decision

- Rust issues **short-lived access tokens** (JWT, EdDSA, 15 min) and **rotating opaque refresh tokens**
  stored hashed in PostgreSQL (revocable, one per device). The web client uses httpOnly `Secure`
  `SameSite=Lax` cookies plus a CSRF token. Android sends `Authorization: Bearer` and keeps the refresh
  token in Android Keystore-backed storage.
- Passwords use Argon2id. Existing bcrypt hashes are verified once and re-hashed on the next login.
- Authorization model: `organization` → `farm` → `plot`. A `membership(user, scope_type, scope_id, role)`
  row grants a role on a scope. Roles: `org_admin`, `farm_owner`, `farm_manager`, `field_worker`,
  `agronomist`; global `platform_support` (audited, purpose-tagged). Machine `service` identities use
  separate credentials and are never human accounts.
- Permissions are a static role→permission table in code (for example `farm.finance.read`), checked by
  one `authorize(actor, permission, resource)` function. Repositories always filter by the actor's scopes.
- Role grants and revocations, data exports and privileged access write `audit_log` rows.
- Default deny: being authenticated grants nothing beyond `/api/v1/me`.

## Alternatives considered

- **External identity provider** (Keycloak, Auth0, Cognito): more features, but adds an operated
  dependency and cost. Revisit if SSO or phone-OTP at scale is needed.
- **Keep global roles**: cannot express "manager on farm A, worker on farm B".

## Consequences

- Existing users are migrated: FARMER → `farm_owner` of an auto-created default organization and farm;
  WORKER → `field_worker` on the farm of the recruiting user (`user.parent_user_id`); ADMIN → `org_admin`.
- All existing sessions are invalidated at cutover, so users must log in again.

## Implementation notes (2026-11-30)

What shipped on `epic/34-platform-modernization`, and where it deliberately differs from the
decision above. The deviations are tracked in [06-threat-model.md](../06-threat-model.md).

| Decision | Shipped | Why / follow-up |
| --- | --- | --- |
| Short-lived EdDSA access token + rotating refresh tokens | HS256 token (7-day default, `JWT_TTL_SECONDS`) revocable through `user.token_version`, checked on every request | Must stay readable by the legacy Next.js routes during the strangler phase. Switch to short-lived + refresh tokens at P10 |
| Cookie `SameSite=Lax` + CSRF token | Cookie `SameSite=Strict`, HttpOnly, Secure (`Cache-Control: no-store` on auth responses); JSON-only bodies | Strict needs no CSRF token. Revisit only if cross-site navigation must stay logged in |
| Argon2id, bcrypt upgraded on login | As decided, behind `PASSWORD_HASH_ALGORITHM` (`bcrypt` while legacy login is live) | — |
| organization → farm → plot scopes | farm scope only (`farms`, `farm_memberships`); global `ADMIN` = platform admin | Organizations and plots wait for real multi-farm customers ([roadmap](../../roadmap.md)) |
| Roles `farm_owner`, `farm_manager`, `field_worker`, `agronomist` | As decided; matrix in `api/src/constants/role_enum.rs` (`FarmAction::allowed`) with unit tests | — |
| Default deny, repositories filter by scope | `authorize()` then `farm_id` filter in every query; non-members get 404 | — |
| Audit log | `audit_logs` written in the same transaction as the change | — |
| Existing sessions invalidated at cutover | Not needed: legacy tokens verify (missing `ver` counts as 0) | — |
| Migration of existing users | Backfill in migration `V0002_farms_auth_audit`: FARMER or data owner → `farm_owner` of a default farm; legacy workers → `field_worker` on the recruiter's farm | — |
