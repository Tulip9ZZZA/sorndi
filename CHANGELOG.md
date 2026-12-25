# Changelog

## 0.3.0 (2026-12-24)

### Added
- Pure-Rust workspace (`sorndi-core` + `sorndi-app` on `eframe`/`egui` 0.38.1 glow renderer).
- Bundled `NotoSansThai-Regular.ttf` + `OFL.txt` with headless glyph-coverage tests for both Proportional and Monospace families.
- All 15 v2 parity tests ported verbatim to Rust (`crates/sorndi-core/tests/v2_parity.rs`).
- Zero-loss v2-to-v3 JSON backup migration across all 11 collections + unknown top-level keys (`crates/sorndi-core/tests/v2_migration.rs`).
- Attendance engine: holiday and term date-range validation, untouched-is-not-absent, composite-key idempotent upsert, and who/what/when history chain.
- Grading engine: weights-sum-to-100 guard, Thai 0-4 interval scale lookup, explicit attendance-to-grade status map, and calculated-vs-final mark override with mandatory teacher note.
- Typed `RecordBlock` enum with absence N/A prefill, and aggregate-only quiz scorer (single/multiple response inference, all-or-nothing, clamped partial credit).
- Offline Thai BE 2551 6-step AI lesson-plan prompt builder (copyable text only, zero cloud calls or API keys).
- Bilingual EN/TH UI string table with key-parity and full Thai glyph-coverage tests.
- Local offline HTML exports (scoreboard with signature blocks, classroom link hub), classroom timer, fair non-repeating student picker, balanced team splitter, class money-collection tracker, and opt-in behaviour points/20-star tracker (`Settings.behaviour_points_enabled = false` by default).
- Reconstructed 158-row `docs/FEATURES.md`, `docs/SLICE-PLAN.md`, and clean-room reverse-engineering catalogs in `docs/evidence/reverse-eng/`.
