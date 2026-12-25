use sorndi_core::attendance::{TermWindow, upsert_attendance, validate_session_date};
use sorndi_core::grading::{
    AttendanceGradeBucket, StudentGradeRecord, WeightCategory, lookup_grade_band,
    map_attendance_to_grade_bucket, thai_four_point_scale, validate_weight_categories,
};
use sorndi_core::model::{AttendanceStatus, CoreError, SessionId, StudentId};

#[test]
fn attendance_upsert_and_history_chain() {
    let mut rows = Vec::new();
    let ses = SessionId::from("s1");
    let st = StudentId::from("st1");

    assert!(upsert_attendance(
        &mut rows,
        &ses,
        &st,
        Some(AttendanceStatus::Late),
        Some("arrived 08:40"),
        "ครูบอส",
        "2026-11-10T08:40:00Z",
    ));
    assert_eq!(rows.len(), 1);
    assert!(rows[0].history.is_empty());

    // Re-marking same status is idempotent and adds no duplicate row or history entry
    assert!(!upsert_attendance(
        &mut rows,
        &ses,
        &st,
        Some(AttendanceStatus::Late),
        Some("arrived 08:40"),
        "ครูบอส",
        "2026-11-10T08:41:00Z",
    ));
    assert_eq!(rows.len(), 1);
    assert!(rows[0].history.is_empty());

    // Changing status records who/what/when in history without duplicating the row
    assert!(upsert_attendance(
        &mut rows,
        &ses,
        &st,
        Some(AttendanceStatus::Present),
        None,
        "ครูบอส",
        "2026-11-10T08:45:00Z",
    ));
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].history.len(), 1);
    assert_eq!(rows[0].history[0].from, Some(AttendanceStatus::Late));
    assert_eq!(rows[0].history[0].to, Some(AttendanceStatus::Present));
    assert_eq!(rows[0].history[0].actor, "ครูบอส");
}

#[test]
fn attendance_rejects_holiday_and_out_of_range_date() {
    let term = TermWindow {
        start_iso: "2026-11-01".into(),
        end_iso: "2027-03-31".into(),
        holidays: vec!["2026-12-05".into()],
    };
    assert!(validate_session_date("2026-11-10", Some(&term)).is_ok());
    assert_eq!(
        validate_session_date("2026-12-05", Some(&term)),
        Err(CoreError::HolidayBlocked("2026-12-05".into()))
    );
    assert!(matches!(
        validate_session_date("2026-10-15", Some(&term)),
        Err(CoreError::DateOutOfRange { .. })
    ));
    assert!(matches!(
        validate_session_date("not-a-date", Some(&term)),
        Err(CoreError::InvalidDate(_))
    ));
}

#[test]
fn attendance_untouched_stays_none() {
    let mut rows = Vec::new();
    let ses = SessionId::from("s1");
    let st = StudentId::from("st2");
    upsert_attendance(
        &mut rows,
        &ses,
        &st,
        None,
        None,
        "ครูบอส",
        "2026-11-10T08:30:00Z",
    );
    assert_eq!(rows[0].status, None);
}

#[test]
fn grading_weights_must_sum_to_100() {
    let valid = vec![
        WeightCategory {
            name: "Classwork".into(),
            weight_pct: 60.0,
        },
        WeightCategory {
            name: "Midterm".into(),
            weight_pct: 20.0,
        },
        WeightCategory {
            name: "Final".into(),
            weight_pct: 20.0,
        },
    ];
    assert!(validate_weight_categories(&valid).is_ok());

    let bad_sum = vec![
        WeightCategory {
            name: "Classwork".into(),
            weight_pct: 50.0,
        },
        WeightCategory {
            name: "Final".into(),
            weight_pct: 30.0,
        },
    ];
    assert!(matches!(
        validate_weight_categories(&bad_sum),
        Err(CoreError::InvalidWeightSum { actual: 8000 })
    ));

    let dup = vec![
        WeightCategory {
            name: "Quiz".into(),
            weight_pct: 50.0,
        },
        WeightCategory {
            name: " quiz ".into(),
            weight_pct: 50.0,
        },
    ];
    assert!(matches!(
        validate_weight_categories(&dup),
        Err(CoreError::DuplicateWeightCategory(_))
    ));

    assert_eq!(
        validate_weight_categories(&[]),
        Err(CoreError::EmptyWeightList)
    );
}

#[test]
fn grading_interval_lookup_thai_scale() {
    let scale = thai_four_point_scale();
    assert_eq!(lookup_grade_band(&scale, 85.0), Some("4"));
    assert_eq!(lookup_grade_band(&scale, 75.0), Some("3.5"));
    assert_eq!(lookup_grade_band(&scale, 62.5), Some("2"));
    assert_eq!(lookup_grade_band(&scale, 49.0), Some("0"));
    assert_eq!(lookup_grade_band(&scale, -1.0), None);
}

#[test]
fn grading_attendance_status_map() {
    assert_eq!(
        map_attendance_to_grade_bucket(Some(&AttendanceStatus::Present)),
        AttendanceGradeBucket::Present
    );
    assert_eq!(
        map_attendance_to_grade_bucket(Some(&AttendanceStatus::AbsentUnexcused)),
        AttendanceGradeBucket::Absent
    );
    assert_eq!(
        map_attendance_to_grade_bucket(Some(&AttendanceStatus::Sick)),
        AttendanceGradeBucket::Excused
    );
    assert_eq!(
        map_attendance_to_grade_bucket(None),
        AttendanceGradeBucket::Uncounted
    );
}

#[test]
fn grading_override_requires_note_and_resets_cleanly() {
    let mut rec = StudentGradeRecord::from_computed(72.5);
    assert_eq!(
        rec.apply_override(75.0, "   "),
        Err(CoreError::OverrideNoteRequired)
    );
    assert!(!rec.is_overridden);

    assert!(rec.apply_override(75.0, "Remedial lab completed").is_ok());
    assert!(rec.is_overridden);
    assert_eq!(rec.final_pct, 75.0);
    assert_eq!(rec.computed_pct, 72.5);
    assert_eq!(rec.teacher_note, "Remedial lab completed");

    rec.clear_override();
    assert!(!rec.is_overridden);
    assert_eq!(rec.final_pct, 72.5);
    assert!(rec.teacher_note.is_empty());
}
