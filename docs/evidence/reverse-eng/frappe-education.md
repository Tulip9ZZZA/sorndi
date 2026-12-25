# Reverse Engineering Catalog: frappe/education

- Source: `https://github.com/frappe/education` (branch snapshot `education-develop.zip`)
- License: GPLv3 (ideas and data models only; zero copied code; zero distinctive identifiers in `crates/`)
- Tooling note: `rea` binary not installed and no built frontend bundle in `education-develop/frontend/dist`. Inspected raw Python/JSON doctype files directly via `find`/`grep` with exact `file:line` citations.

## Patterns Adopted (Reimplemented Independently in Rust)

| Area | Source Evidence (`file:line`) | Core Idea | SORNDI Target |
|------|-------------------------------|-----------|---------------|
| Attendance validation | `education/education/doctype/student_attendance/student_attendance.py:15-106`, `education/education/api.py:125-138` | `validate()` checks mandatory scope (`student_batch` or `subject_schedule`), rejects future dates unless excused leave, validates enrollment, blocks duplicate `(student, scope, date)`, and blocks attendance on holidays. `validate_attendance_date` enforces `start_date <= date <= end_date`. | Slice 2 (`sorndi-core::attendance`): date-range, holiday-list, and composite-key uniqueness validation. |
| Attendance status domain | `education/education/doctype/student_attendance/student_attendance.json:70-79` | Explicit status enum (`Present`, `Absent`, `Leave`), never conflating unrecorded rows with absent. | Slice 1 & 2 (`AttendanceStatus` + `Option<AttendanceStatus>`). |
| Batch/class capacity & bounds | `education/education/doctype/student_batch_name/student_batch_name.py:14-90`, `education/education/api.py:183-189` | Enforces `end_date >= start_date`, non-negative capacity, and roster lookup with `include_inactive` filter. Note: `student_group` does not exist in `education-develop`; replaced by `student_batch_name`. | Slice 1 & 2 (class term date bounds + active/archived student filtering). |
| Grade weight sum = 100 | `education/education/doctype/grade_template/grade_template.py:10-90` | Requires at least 1 weight row, rejects duplicate category keys, enforces rounded total `== 100`. | Slice 3 (`sorndi-core::grading`): weight validation guard. |
| Attendance-to-grade map | `education/education/doctype/grade_book/grade_book.py:15-19` | Explicit map `Present -> Present`, `Absent -> Absent`, `Leave -> Absent Excused` so attendance policies stay auditable. | Slice 3 (`sorndi-core::grading`): explicit `AttendanceGradeBucket` mapping. |
| Grade override audit | `education/education/doctype/grade_book/grade_book.py:246-267` | Separates computed grade from overridden grade; requires non-empty `override_comment` when overridden, resets to computed values when cleared. | Slice 3 (`sorndi-core::grading`): `FinalMark` with mandatory note on override. |
| Assessment bounds & lock | `education/education/doctype/assessment_plan/assessment_plan.py:13-113`, `assessment_result/assessment_result.py:14-110` | Enforces `max_score > 0`, `0 <= score <= max_score`, unique `(student, assessment)`, and prevents mutating locked results. | Slice 1 & 3 (score range + duplicate checks). |
| Grading scale intervals | `education/education/api.py:338-363` | Queries scale intervals ordered descending by minimum threshold to map percentage to letter/numeric grade (fits Thai 0-4 scale). | Slice 3 (`sorndi-core::grading`): interval lookup table. |

## Ignored (Out of Scope)

- `education/education/doctype/fees/fees.py:23-43`: ERPNext `AccountsController` billing/invoicing. Excluded by North Star (no payments/accounting ERP).
- Multi-campus ERP workflows, student portals, and Frappe ORM/DocType framework internals.

## Do-Not-Copy Identifiers

`StudentAttendance`, `StudentBatchName`, `GradeTemplate`, `GradeBook`, `AssessmentPlan`, `AssessmentResult`, `ATTENDANCE_STATUS_MAP`, `validate_duplication`, `validate_is_holiday`, `apply_overrides_and_totals`, `get_grade_details`, `AccountsController`, `docstatus`.
