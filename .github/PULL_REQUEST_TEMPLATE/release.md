# AGRI-v{X.Y.Z}: release v{X.Y.Z}

Version branch `AGRI-v{X.Y.Z}` → `main`. After merging, tag `v{X.Y.Z}` on `main`
([docs/release.md](../../docs/release.md)).

## Included

<!-- Issue PRs merged into this version branch. -->

- #{pr}

## Release checklist

- [ ] Every issue PR for this version is merged into `AGRI-v{X.Y.Z}`
- [ ] CI is green on this PR
- [ ] CHANGELOG has a `[X.Y.Z]` section
- [ ] Migrations reviewed (expand-only) and a database backup is planned
- [ ] Staging deploy and smoke test done (`/health/ready`, login, `/api/v1/me`)
- [ ] Rollback plan noted
