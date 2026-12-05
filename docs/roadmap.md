# Farmer-First Roadmap

> Part of [#49](https://github.com/nishanth-kj/Agriculture/issues/49). The rule from the
> issue: **validate the workflow with farmers before building the feature.** This page
> is the plan for doing that, not a list of features already decided.

## Who we are building for

- **Smallholder owner-operators**, typically farming 1–5 ha. They usually have one
  smartphone, which is often shared. Connectivity is intermittent, and many prefer to
  use the app in their regional language.
- **Farm workers:** see their tasks, record what they did.
- **Agronomists and extension officers:** review soil tests and give advice across
  several farms.

## Discovery (before each feature)

1. Run five interviews or field visits per persona, asking: *"Walk me through the last
   time you …"* (bought fertilizer, saw a pest, decided what to plant).
2. Write down the job to be done, the current workaround, and how often it happens.
3. Test a paper or clickable prototype with three farmers. Build only if at least two of
   the three complete the task unaided.
4. Define the success metric before building (see below).

## Candidate themes (ordered by expected value; each needs discovery first)

| # | Theme | Why it might matter | Platform pieces already in place | Success metric |
| --- | --- | --- | --- | --- |
| 1 | **Offline-first Android screens** for inventory and soil tests | Field connectivity is poor | Android API client and offline outbox with idempotent replay | % of entries made offline that sync without duplicates; weekly active farms on Android |
| 2 | **Regional language UI** (Kannada, Hindi, Tamil, Telugu) | Literacy and comfort | Text comes from the API and UI, not models | Task completion rate in usability tests |
| 3 | **Seasonal task calendar and reminders** (sowing, irrigation, spraying) | Timing drives yield | Scheduler, reminder jobs, notifications | Reminders acted on (marked done) |
| 4 | **Soil test history and trend** with plain-language advice | Turns one-off tests into decisions | Soil tests stored per farm | Repeat soil tests per farm per season |
| 5 | **Mandi price alerts** for crops the farmer grows | Selling decisions | Server-side data.gov.in proxy | Alerts opened; farmer-reported price gain |
| 6 | **Expense and harvest ledger** (season profit) | Few farmers know their real margin | Inventory cost and selling price, farm dashboard | Seasons with complete records |
| 7 | **Pest diagnosis from photos** | Text descriptions are hard | Job queue and internal AI service (add an image task) | Agronomist-confirmed accuracy on a labelled set |
| 8 | **Worker task assignment** | Larger farms coordinate labour | Farm roles (`field_worker`), audit log | Tasks completed and verified |

## Guardrails for every feature

- Show advice with its model, date and limitations ([ai-models.md](ai-models.md)). Never
  present an estimate as a fact.
- Works on low-end Android (2 GB RAM) and on 2G/3G connections. Keep payloads small and
  make writes retry-safe.
- Collect only the data needed. Every new personal-data field needs a reason in the PR.
- Any feature that writes farm data respects farm roles and gets cross-farm tests
  ([architecture/07-test-strategy.md](architecture/07-test-strategy.md)).

## Next step

Run discovery for themes 1 and 3 (offline entry and the task calendar): they reuse
infrastructure that already exists and are the cheapest to validate.
