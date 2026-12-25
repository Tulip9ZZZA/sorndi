# SORNDI v0.3.0 Slice Plan

Each slice is small, independently testable, and leaves `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo check --target x86_64-pc-windows-msvc -p sorndi-app` green.

## Slice 1: Core Domain, 15 v2 Parity Tests, and Zero-Loss v2 Migration
- `crates/sorndi-core/src/model.rs`: Newtypes (`ClassId`, `StudentId`, `ObjectiveId`, `LessonId`, `SessionId`, `AssessmentId`, `RecordTemplateId`, `QuizId`), enums (`AttendanceStatus`, `ScoreValue`, `LessonStatus`), `Settings` (with `behaviour_points_enabled: bool` defaulting to `false`), and `Store` covering all v2 collections (`settings`, `classes`, `students`, `objectives`, `lessons`, `sessions`, `attendance`, `assessments`, `scores`, `recordTemplates`, `recordEntries`, `quizzes`, `quizRuns`) plus `#[serde(flatten)]` unknown-key preservation.
- `crates/sorndi-core/src/parity.rs`: Pure Rust functions preserving the legacy-v2 behavior (`weighted_total`, `assessment_stats`, `weight_sum_of`, `attendance_summary`, `attendance_rate`, `template_stages`, `plan_total_minutes`, `plan_warnings`, `csv_escape`, `to_csv`, `today_iso`, `weekday_index`).
- `crates/sorndi-core/src/migration.rs`: Read-only v2 JSON loader with zero-loss preservation of unknown top-level keys, unknown attendance statuses, `"missing"`/`"excused"`/null scores, archived students, and empty strings.
- Tests: 15 exact v2 parity tests (`crates/sorndi-core/tests/v2_parity.rs`) + full v2 backup fixture (`crates/sorndi-core/tests/fixtures/v2_backup_full.json`) + zero-loss count-and-key-field migration test (`crates/sorndi-core/tests/v2_migration.rs`).

## Slice 2: Attendance Engine (RE: frappe/education + Unifiedtransform)
- `crates/sorndi-core/src/attendance.rs`: Date-range bounds check, holiday block check, untouched-is-not-absent (`Option<AttendanceStatus>`), who/what/when correction history chain, and idempotent composite-key upsert `(session_id, student_id)`.
- Tests: `attendance_upsert_and_history_chain`, `attendance_rejects_holiday_and_out_of_range_date`, `attendance_untouched_stays_none`.

## Slice 3: Grading Engine (RE: frappe/education + Unifiedtransform)
- `crates/sorndi-core/src/grading.rs`: Weight-sum-to-100 validation guard, inclusive grading scale interval lookup (with Thai 0-4 default scale), explicit attendance-to-grade status map, and calculated-vs-final mark override requiring a non-empty teacher note.
- Tests: `grading_weights_must_sum_to_100`, `grading_interval_lookup_thai_scale`, `grading_attendance_status_map`, `grading_override_requires_note_and_resets_cleanly`.

## Slice 4: Typed Records and Aggregate Quiz Scorer (RE: learnhouse)
- `crates/sorndi-core/src/records.rs`: Typed `RecordBlock` enum (Text, Checkbox, Number, Select, Checklist) + absence N/A prefill helper.
- `crates/sorndi-core/src/quiz.rs`: `ResponseMode` (Single/Multiple inference), `ScoringMode` (AllOrNothing / clamped PartialCredit), and `score_quiz_aggregate` scaled to max points with aggregate class tallies only (zero per-student answer logs).
- Tests: `record_blocks_roundtrip_and_absence_prefill`, `quiz_scoring_all_or_nothing_and_partial_credit_clamped`, `quiz_aggregate_scaling_and_zero_correct_guard`.

## Slice 5: Offline AI Lesson-Plan Prompt Builder (RE: learnhouse + merged.md)
- `crates/sorndi-core/src/ai_prompt.rs`: Config-only `PromptProfile` seam (zero network calls, zero API keys) generating copyable Thai BE 2551 6-step lesson-plan prompts (level/subject/unit/hours, curriculum indicators, K-P-A, Active Learning/GPAS pedagogy, 5 competencies + 8 desirable characteristics, classroom context).
- Tests: `ai_prompt_builder_renders_thai_6_step_prompt_offline`.

## Slice 6: Bilingual i18n, Local Persistence, and Thin egui Shell
- `crates/sorndi-app/src/i18n.rs`: Compile-time EN/TH string table with key-parity test and headless Thai glyph-coverage test over all Thai UI strings.
- `crates/sorndi-core/src/storage.rs`: Atomic local JSON load/save via `directories::ProjectDirs` + explicit backup/restore helpers.
- `crates/sorndi-app/src/app.rs`: Thin egui UI shell with Today, Classrooms/Attendance, Scorebook, Records/Quiz, AI Prompt, Tools, Exports, and Settings (including `behaviour_points_enabled` toggle defaulting to `false`).
- Tests: `i18n_en_th_key_parity`, `all_thai_ui_strings_have_glyphs`, `settings_behaviour_points_default_false`, `storage_roundtrip_tempdir`.

## Slice 7: Local HTML Exports, Classroom Tools, Behaviour Points (Off by Default), and Class Money Tracker
- `crates/sorndi-core/src/exports.rs`: Local HTML exports for scoreboard and classroom link-hub (static offline HTML, escaped, zero external CDN), plus printable attendance/score HTML report with signature blocks and CSV exports.
- `crates/sorndi-core/src/tools.rs`: Pure-Rust classroom timer state machine, fair non-repeating student randomizer, balanced team splitter, and keyword randomizer.
- `crates/sorndi-core/src/extras.rs`: Behaviour points and 20-star tracker (strictly gated by `Settings.behaviour_points_enabled`, default `false`) and class money-collection tracker (paid/unpaid balances and receipt text).
- Tests: `html_exports_escape_and_render_offline`, `classroom_tools_timer_randomizer_teams`, `behaviour_points_gated_off_by_default`, `money_tracker_balances_and_receipt`.
