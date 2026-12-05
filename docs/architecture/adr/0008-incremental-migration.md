# ADR-0008: Incremental (strangler) migration

- Status: Proposed
- Date: 2026-11-30
- Issues: #48

## Context

The application is live, so a big-bang rewrite would risk losing features and data.

## Decision

- Migrate one capability at a time behind the Rust API. The old path stays until parity tests pass.
- No dual writes: each table has exactly one writer at any time. A table moves to Rust in the same
  release that switches the matching Next.js route handler to proxy to Rust.
- Next.js route handlers first become thin proxies to `/api/v1` (no client change). Then the client calls
  `/api/v1` directly and the handler is deleted.
- Each phase has an explicit rollback: re-point the proxy or flip a feature flag. Schema changes follow
  expand/contract, so the previous release keeps working.
- Phase order and gates are in [../03-migration-plan.md](../03-migration-plan.md).

## Consequences

- The migration takes longer than a rewrite, but every step can ship and be rolled back on its own.
