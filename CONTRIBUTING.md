# Contributing

## Branches

Name every branch after the GitHub issue it delivers:

```
AGRI-<issue number>-[<section>-]<what it is>
```

- `<issue number>`: the issue the branch closes, e.g. `43`.
- `<section>`: the part of the repo the change is in (`api`, `web`, `ai`, `mobile`, `ci`, `docs`);
  leave it out only when the change spans several parts.
- `<what it is>`: a short kebab-case summary, e.g. `typed-api-contract`.

Examples: `AGRI-43-web-typed-api-contract`, `AGRI-46-ci-docker-backups`, `AGRI-49-farmer-roadmap`.

Issue branches merge into their epic branch (for example `epic/34-platform-modernization`);
the epic branch merges into `main`.

## Pull requests

Start the PR description with the branch's issue key and a closing reference, for example:

```
AGRI-43-web: typed API contract for the web client

Closes #43
```

## Versions

Use the newest LTS release of every runtime and toolchain, or the newest stable release where
there is no LTS: Rust stable, Node.js LTS, Python 3.12 for the AI service (fixed, matches the trained models),
the newest PostgreSQL major, Debian stable base images, and the newest major of each GitHub Action.
