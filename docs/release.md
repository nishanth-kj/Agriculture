# Release Lifecycle

> Part of [#50](https://github.com/nishanth-kj/Agriculture/issues/50).

## Versioning

- One version for the platform, `vMAJOR.MINOR.PATCH` (SemVer), tagged on `main`.
- **MAJOR:** removes or changes a public `/api/v1` field or endpoint. That requires
  `/api/v2` running alongside v1, so in practice it is rare.
- **MINOR:** new endpoints, job types, features or migrations.
- **PATCH:** fixes only, with no migrations.
- Crate and package versions (`api/Cargo.toml`, `web/package.json`,
  `ai/pyproject.toml`) are bumped to match in the release PR.
- Android: `versionName` equals the platform version; `versionCode` increases with every
  store upload.

## Environments

| Environment | Source | Data | Purpose |
| --- | --- | --- | --- |
| local | working tree | local PostgreSQL | development |
| CI | every PR | throwaway Postgres container, one database per test | gates in [architecture/07-test-strategy.md](architecture/07-test-strategy.md) |
| staging | latest `main` images | anonymized copy of production, refreshed monthly | acceptance journeys, load test |
| production | tagged images `vX.Y.Z` | real | — |

## Release checklist

1. CI on `main` is green.
2. `CHANGELOG.md`: move `[Unreleased]` to `## [X.Y.Z] - YYYY-MM-DD` and list migrations
   and configuration changes.
3. Bump the versions (see above) in one PR titled `release: vX.Y.Z`.
4. Staging:
   - deploy `main`
   - run `agriculture-api migrate`
   - run the farmer journeys ([09-rollout-and-acceptance.md](architecture/09-rollout-and-acceptance.md))
   - run `node ops/load/load.mjs <staging> 20 60` within budget
   - for releases with migrations, do a backup and restore drill
5. Tag: `git tag vX.Y.Z && git push origin vX.Y.Z`. The
   [release workflow](../.github/workflows/release.yml) builds and pushes
   `ghcr.io/<owner>/agriculture-{api,ai,web}:X.Y.Z` and creates the GitHub release from
   the changelog section.
6. Production: follow [runbooks/deploy.md](runbooks/deploy.md) with the tagged images.
7. Watch the alerts for 30 minutes. Roll back by redeploying the previous tag.

## Hotfixes

Branch `hotfix/X.Y.Z+1` from the release tag, fix it with a test, tag `vX.Y.(Z+1)`, and
merge back to `main`.

## Android release signing

The signing key **never** goes in the repository.

1. Create an upload key once:
   `keytool -genkeypair -v -keystore upload.jks -keyalg RSA -keysize 4096 -validity 10000 -alias upload`
2. Store the keystore (base64) and its passwords as CI secrets:
   `ANDROID_KEYSTORE_B64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`,
   `ANDROID_KEY_PASSWORD`.
3. Enable Play App Signing, so Google holds the app signing key and a lost upload key
   can be reset.
4. Set the release `API_BASE_URL` and `WEB_BASE_URL` in `app/build.gradle` (`release`
   build type) to the production URLs before the first store build.
5. Build: `./gradlew bundleRelease` with a `signingConfig` that reads the variables
   above. Upload to the internal testing track first.
