# Contributing

## Branches

Name every branch after the GitHub issue it delivers:

```
AGRI-<issue number>-[<section>-]<what it is>
```

- `<issue number>`: the issue the branch closes, e.g. `43`.
- `<section>`: the part of the repo the change is in (`api`, `web`, `ai`, `android`, `ios`, `ci`, `docs`);
  leave it out only when the change spans several parts.
- `<what it is>`: a short kebab-case summary, e.g. `typed-api-contract`.

Examples: `AGRI-43-web-typed-api-contract`, `AGRI-46-ci-docker-backups`, `AGRI-49-farmer-roadmap`.

Merge flow:

```
AGRI-<issue>-<section>-<what>  ->  AGRI-v<X.Y.Z>  ->  main
```

- Issue branches merge into the version branch of the release they ship in (for example
  `AGRI-v0.2.0`). There are no epic branches; an epic is tracked by its GitHub issue.
- When the release is ready, the version branch merges into `main` and `vX.Y.Z` is tagged there
  ([docs/release.md](docs/release.md)).

## Pull requests

Templates live in [.github/PULL_REQUEST_TEMPLATE](.github/PULL_REQUEST_TEMPLATE):
`feature.md`, `bugfix.md` and `release.md` (version branch → `main`). Pick one from the
template menu when opening a PR, or add `?template=feature.md` (or `bugfix.md`,
`release.md`) to the compare URL.

Start the PR description with the branch's issue key and a closing reference, for example:

```
AGRI-43-web: typed API contract for the web client

Closes #43
```

## Versions

Use the newest LTS release of every runtime and toolchain, or the newest stable release where
there is no LTS: Rust stable, Node.js LTS, Python 3.12 for the AI service (fixed, matches the trained models),
the newest PostgreSQL major, Debian stable base images, and the newest major of each GitHub Action.
