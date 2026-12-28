# Changelog

All notable changes to this project are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and versions follow
[Semantic Versioning](https://semver.org/) as described in [docs/release.md](docs/release.md).
The release workflow publishes the section matching the pushed tag.

## [Unreleased]

### Added

- Website in 31 languages (English, 16 Indian languages and 14 others) with per-language URLs
  (`/hi`, `/kn`, ...), a language switcher and right-to-left layout for Arabic, Urdu and Sindhi.
- SEO: per-page titles and descriptions, canonical URLs, hreflang alternates, Open Graph and
  Twitter cards, JSON-LD, robots.txt, sitemap.xml (every page in every language), web manifest
  and app icon; account pages are noindex.
- Web: translated not-found and error pages.

### Changed

- Android release builds take their URLs from `-PagriApiBaseUrl` and `-PagriWebBaseUrl` and stop
  without them.
- Toolchains and images on the latest LTS: Rust 1.100, Node.js 26, PostgreSQL 19, Debian 13,
  Java 25, Django 5.2 LTS. The AI service stays on Python 3.12.
- Web on Next.js 16 and React 19; `middleware.ts` is now `proxy.ts`. zod 4, sharp 0.35.
- The dependency audit in CI is now blocking.

### Removed

- `ops/` (backup/restore scripts, load test, alert rules) and the CI backup round-trip step.
- Unused web dependencies (LangChain, NextUI, MUI Next.js, axios, js-cookie, `@google/genai`)
  and the unused in-browser LLM engine (`@xenova/transformers`).

### Security

- Rust: cookie 0.18 and no HTTP/2 (RUSTSEC-2026-0594, RUSTSEC-2026-0258).
- Web and AI dependencies upgraded past all known advisories.
- Rust: jsonwebtoken 10 (CVE-2026-25537) and serde_json 1.0.157 (RUSTSEC-2026-0649, -0650, -0659).
- Web pages send security headers and cannot be framed.
- Android: no plain http in release builds, no backup of the session token, and links to other
  sites open in the browser.

### Fixed

- Backup restore verification reads `schema_migrations`.
- Web: an expired session keeps the page language, and an unreachable API no longer logs people out.

## [0.2.0] - 2026-11-30

Platform modernization ([#34](https://github.com/nishanth-kj/Agriculture/issues/34)).

### Added

- Rust public API in `api/` (Actix Web, Diesel, PostgreSQL) under `/api/v1`, with a
  generated OpenAPI 3.1 document and RFC 9457 problem+json errors.
- Authentication: register, login and logout with token revocation, Argon2id passwords
  (legacy bcrypt hashes upgrade on login), and login rate limiting.
- Farm-scoped roles (`farm_owner`, `farm_manager`, `agronomist`, `field_worker`) and an
  audit log.
- Farms, members, inventory, soil tests, crop predictions, dashboards and admin endpoints.
- A durable job queue on PostgreSQL (no Redis):
  - idempotent submission
  - bounded inline `?wait=true` execution
  - leases, retries with backoff and a dead-letter state
- A cron scheduler with no double firing, and reminder notifications.
- Django internal inference API (`/internal/v1/*`) behind a service token, with model
  metadata and strict contracts.
- Typed web client generated from OpenAPI; legacy Next.js routes proxy to Rust when
  `RUST_API_URL` is set.
- Android native API client with an offline outbox.
- Observability: structured JSON logs with request ids, Prometheus `/metrics`, and alert
  rules.
- Operations: backup and restore scripts, a load test, CI covering all codebases, and a
  tag-driven release workflow.

### Changed

- Django moved from `api/` to `ai/`. The Render root directory must change to `ai/`.
- `npm install` no longer migrates or seeds the database.
- Django requires `SECRET_KEY` and `AI_SERVICE_TOKEN` in production.
- The data.gov.in key is server-side only (`DATA_GOV_API_KEY`).

### Removed

- GPT-2 and the torch, transformers, flask, fastapi, uvicorn, seaborn and matplotlib
  dependencies.
- The `/debug-env` page.

### Security

- Fixed:
  - workers could be managed without the admin role (SEC-01)
  - an inventory IDOR (SEC-02)
  - the client-side API key (SEC-04)
  - the insecure Django secret fallback (SEC-05)
  - wildcard CORS sent with credentials (SEC-06)
  - prompt logging (SEC-07)
  - non-revocable tokens (SEC-08)
  - the exposed debug page (SEC-09)
- Model artifacts are verified against SHA-256 checksums before they are loaded (SEC-10).

## [0.1.0]

- Initial Next.js + Django application.
