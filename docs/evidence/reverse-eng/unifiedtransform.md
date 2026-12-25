# Reverse Engineering Catalog: changeweb/Unifiedtransform

- Source: `https://github.com/changeweb/Unifiedtransform` (snapshot `Unifiedtransform-master.zip`)
- License: GPLv3 (ideas and data models only; zero copied code; zero distinctive identifiers in `crates/`)
- Tooling note: `rea` binary not installed; Laravel PHP source inspected directly via `find`/`grep` with exact `file:line` citations.

## Patterns Adopted (Reimplemented Independently in Rust)

| Area | Source Evidence (`file:line`) | Core Idea | SORNDI Target |
|------|-------------------------------|-----------|---------------|
| Composite-key mark upsert | `app/Repositories/MarkRepository.php:14-21` | Upserting marks by composite key `(exam, student, session, class, section, course)` makes re-entry idempotent instead of inserting duplicates. | Slice 2 & 3: idempotent composite-key upsert for both attendance `(session_id, student_id)` and scores `(assessment_id, student_id)`. |
| Calculated vs final marks + note | `app/Repositories/MarkRepository.php:80-91`, `database/migrations/2021_10_16_123559_create_final_marks_table.php:16-28` | Separates `calculated_marks` from `final_marks` with a `note` field so manual teacher adjustments remain transparent. | Slice 3 (`sorndi-core::grading`): `GradeOverride` keeping computed value alongside final value and mandatory teacher note. |
| Inclusive grading intervals | `app/Http/Controllers/MarkController.php:93-100`, `app/Models/GradeRule.php:13-20`, `app/Models/GradingSystem.php:14-19` | Maps numeric mark into grade rules using inclusive `[start, end]` bounds. | Slice 3 (`sorndi-core::grading`): inclusive interval lookup validated for monotonicity. |

## Anti-Patterns Identified (Explicitly Rejected in SORNDI)

| Anti-Pattern | Source Evidence (`file:line`) | Why SORNDI Rejects It |
|--------------|-------------------------------|-----------------------|
| No `date` column on attendance | `database/migrations/2021_08_29_083934_create_attendances_table.php:16-25`, `app/Repositories/AttendanceRepository.php:44, 57` | Filtering attendance by `whereDate('created_at', today())` breaks backdated entry and prevents DB-level uniqueness. SORNDI stores explicit ISO `date` and `session_id`. |
| Untouched rows stored as `'off'` | `app/Repositories/AttendanceRepository.php:25` | Defaulting missing input to `'off'` conflates unrecorded attendance with absent. SORNDI uses `Option<AttendanceStatus>` where `None` stays unrecorded. |
| Client-side-only re-mark guard | `app/Http/Controllers/AttendanceController.php:73-103` | Relying on UI row counts to block re-marking fails under retries or imports. SORNDI enforces uniqueness and idempotent upsert in `sorndi-core`. |
| School-wide admin dashboard | `app/Http/Controllers/HomeController.php:38-64` | Generic school counters (total students, male/female ratio, admin notices) do not help a teacher run today's lessons. SORNDI uses a teacher-first Today view. |

## Do-Not-Copy Identifiers

`AttendanceRepository`, `MarkRepository`, `MarkController`, `AttendanceController`, `FinalMark`, `GradeRule`, `GradingSystem`, `saveAttendance`, `prepareInput`, `getSectionAttendance`, `getCourseAttendance`, `storeFinalMarks`, `calculated_marks`, `final_marks`, `gradingSystemRule`.
