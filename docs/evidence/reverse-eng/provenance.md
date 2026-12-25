# Provenance & Clean-Room Boundary

This file records the licensing boundary between SORNDI (MIT) and all reference repositories inspected during Phase 1.

## License Matrix

| Repo | License | Usage in SORNDI |
|------|---------|-----------------|
| `sorndi` (this repo) | MIT | Original pure-Rust implementation |
| `assets/fonts/NotoSansThai-Regular.ttf` | SIL OFL 1.1 (`assets/fonts/OFL.txt`) | Bundled Thai fallback font |
| `frappe/education` | GPLv3 | Ideas and domain invariants only; zero code copied |
| `learnhouse/learnhouse` | AGPLv3 (react/sdk/vue MIT) | Ideas and domain invariants only; zero code copied |
| `changeweb/Unifiedtransform` | GPLv3 | Ideas, data model lessons, and anti-patterns only; zero code copied |

## Clean-Room Verification List

None of the distinctive GPL/AGPL identifiers below may appear anywhere under `crates/`. Phase 4 runs an automated grep check asserting 0 matches.

- From `frappe/education`: `StudentAttendance`, `StudentBatchName`, `GradeTemplate`, `GradeBook`, `AssessmentPlan`, `AssessmentResult`, `ATTENDANCE_STATUS_MAP`, `validate_duplication`, `validate_is_holiday`, `apply_overrides_and_totals`, `get_grade_details`, `AccountsController`, `docstatus`
- From `learnhouse/learnhouse`: `BlockTypeEnum`, `BLOCK_QUIZ`, `BLOCK_DOCUMENT_PDF`, `resolve_response_type`, `resolve_grading_mode`, `score_question`, `_grade_quiz_task`, `LEARNHOUSE_AI_PROVIDER`, `LEARNHOUSE_AI_API_KEY`, `enCore`, `fallbackLng`
- From `changeweb/Unifiedtransform`: `AttendanceRepository`, `MarkRepository`, `MarkController`, `AttendanceController`, `FinalMark`, `GradeRule`, `GradingSystem`, `saveAttendance`, `prepareInput`, `getSectionAttendance`, `getCourseAttendance`, `storeFinalMarks`, `calculated_marks`, `final_marks`, `gradingSystemRule`
