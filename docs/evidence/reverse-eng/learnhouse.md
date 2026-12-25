# Reverse Engineering Catalog: learnhouse/learnhouse

- Source: `https://github.com/learnhouse/learnhouse` (shallow clone at commit HEAD during Phase 1)
- License: AGPLv3 (react/sdk/vue packages MIT). Ideas and data models only; zero copied code; zero distinctive identifiers in `crates/`.
- Tooling note: `rea` binary not installed and `apps/web/.next` is absent in raw source. Inspected Python/TypeScript source files directly with exact `file:line` citations.

## Patterns Adopted (Reimplemented Independently in Rust)

| Area | Source Evidence (`file:line`) | Core Idea | SORNDI Target |
|------|-------------------------------|-----------|---------------|
| Typed content blocks | `apps/api/src/db/courses/blocks.py:7-47` | Discriminated block enum (quiz, media, document, custom) paired with structured payload so lesson/record items stay extensible without loose untyped maps. | Slice 4 (`sorndi-core::records`): typed Rust enum `RecordBlock` with `serde` tagging. |
| Quiz response & grading modes | `apps/api/src/services/courses/activities/quiz_modes.py:24-118` | Supports `single` vs `multiple` response inference (`>= 2` correct options -> multiple) and `all_or_nothing` vs `partial_credit` grading. Partial credit computes `(correct_selected - incorrect_selected) / total_correct` clamped to `[0.0, 1.0]`. Returns `0.0` if `total_correct == 0`. | Slice 4 (`sorndi-core::quiz`): `ResponseMode`, `ScoringMode`, and clamped partial-credit scorer. |
| Scaled quiz task scoring | `apps/api/src/services/courses/activities/assignments.py:637-662` | Averages per-question scores `[0.0, 1.0]` and scales to `[0, max_points]`. In SORNDI, stored as aggregate class tallies only (never per-student quiz answers, preserving privacy rule). | Slice 4 (`sorndi-core::quiz`): `score_quiz_aggregate`. |
| Config-only AI provider seam | `apps/api/src/services/ai/llm/provider.py:1-100`, `apps/api/config/config.py:62-100, 569-585` | Business logic never couples to vendor SDKs; provider selection is pure config. SORNDI adapts this to an offline-only prompt template builder that outputs copyable prompt text with zero network calls or API keys. | Slice 5 (`sorndi-core::ai_prompt`): `PromptProfile` config + Thai 6-step prompt renderer. |
| i18n fallback & locale table | `apps/web/lib/i18n.ts:14-49, 172-192` | Explicit locale list including Thai (`th`) with English fallback (`en`) so missing keys never crash UI. | Slice 6 (`sorndi-app::i18n`): compile-time EN/TH string table with parity test. |
| Course/chapter metadata | `apps/api/src/db/courses/courses.py:14-33`, `apps/api/src/db/courses/chapters.py:16-36` | Hierarchical lesson/unit grouping with optional lock/metadata fields. | Slice 1 & 4 (lesson stages and unit records). |

## Ignored (Out of Scope)

- `apps/api/src/routers/plans.py`, `migrations/payments_to_offers_migration.py`: SaaS billing/paid plans (excluded by locked decision).
- `apps/api/src/routers/orgs.py`, `routers/webhooks.py`, `routers/stream.py`: multi-tenant orgs, webhooks, live video streaming (excluded by North Star).
- `apps/api/src/services/courses/transfer/scorm_packages.py:23-34`, `services/analytics/analytics.py`: SCORM enterprise transfer and telemetry analytics (excluded by no-telemetry rule).

## Do-Not-Copy Identifiers

`BlockTypeEnum`, `BLOCK_QUIZ`, `BLOCK_DOCUMENT_PDF`, `resolve_response_type`, `resolve_grading_mode`, `score_question`, `_grade_quiz_task`, `LEARNHOUSE_AI_PROVIDER`, `LEARNHOUSE_AI_API_KEY`, `enCore`, `fallbackLng`.
