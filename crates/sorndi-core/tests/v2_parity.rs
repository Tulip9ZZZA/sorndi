use sorndi_core::model::{
    Assessment, AssessmentId, AttendanceStatus, ClassId, LessonStage, ScoreValue, StudentId,
};
use sorndi_core::parity::{
    PlanWarning, assessment_stats, attendance_rate, attendance_summary, csv_escape,
    plan_total_minutes, plan_warnings, template_stages, to_csv, today_iso_from_ymd, weekday_index,
    weighted_total,
};
use std::collections::BTreeMap;

fn sample_assessments() -> Vec<Assessment> {
    vec![
        Assessment {
            id: AssessmentId::from("a1"),
            class_id: ClassId::from("c1"),
            name: "Quiz".into(),
            category: "Quiz".into(),
            date: String::new(),
            max_score: 10.0,
            weight: 2.0,
            objective_id: None,
            created_at: 0,
            extra: BTreeMap::new(),
        },
        Assessment {
            id: AssessmentId::from("a2"),
            class_id: ClassId::from("c1"),
            name: "Lab".into(),
            category: "Classwork".into(),
            date: String::new(),
            max_score: 20.0,
            weight: 1.0,
            objective_id: None,
            created_at: 0,
            extra: BTreeMap::new(),
        },
    ]
}

fn score_lookup(
    a1: ScoreValue,
    a2: ScoreValue,
) -> impl FnMut(&AssessmentId, &StudentId) -> ScoreValue {
    move |aid, _sid| {
        if aid.as_str() == "a1" {
            a1.clone()
        } else {
            a2.clone()
        }
    }
}

#[test]
fn weighted_total_normal_case() {
    let a = sample_assessments();
    let r = weighted_total(
        &a,
        &StudentId::from("s1"),
        score_lookup(ScoreValue::Numeric(7.0), ScoreValue::Numeric(18.0)),
    );
    let total = r.total.unwrap_or(0.0);
    assert!((total - 76.666_666_666_666_67).abs() < 1e-9);
    assert_eq!(r.weight_sum, 3.0);
}

#[test]
fn missing_is_excluded_never_zero() {
    let a = sample_assessments();
    let r = weighted_total(
        &a,
        &StudentId::from("s1"),
        score_lookup(ScoreValue::Missing, ScoreValue::Numeric(18.0)),
    );
    assert_eq!(r.total, Some(90.0));
    assert_eq!(r.missing, 1);
    assert_eq!(r.weight_sum, 1.0);
}

#[test]
fn excused_is_excluded_never_zero() {
    let a = sample_assessments();
    let r = weighted_total(
        &a,
        &StudentId::from("s1"),
        score_lookup(ScoreValue::Numeric(10.0), ScoreValue::Excused),
    );
    assert_eq!(r.total, Some(100.0));
    assert_eq!(r.excused, 1);
    assert_eq!(r.weight_sum, 2.0);
}

#[test]
fn all_missing_yields_none_not_zero() {
    let a = sample_assessments();
    let r = weighted_total(
        &a,
        &StudentId::from("s1"),
        score_lookup(ScoreValue::Missing, ScoreValue::Excused),
    );
    assert_eq!(r.total, None);
}

#[test]
fn out_of_range_scores_are_ignored() {
    let a = sample_assessments();
    let r = weighted_total(
        &a,
        &StudentId::from("s1"),
        score_lookup(ScoreValue::Numeric(99.0), ScoreValue::Numeric(18.0)),
    );
    assert_eq!(r.total, Some(90.0));
    assert_eq!(r.included.len(), 1);
}

#[test]
fn unentered_contributes_nothing_not_reported_missing() {
    let a = sample_assessments();
    let r = weighted_total(
        &a,
        &StudentId::from("s1"),
        score_lookup(ScoreValue::Unentered, ScoreValue::Numeric(18.0)),
    );
    assert_eq!(r.total, Some(90.0));
    assert_eq!(r.missing, 0);
}

#[test]
fn assessment_stats_separates_recorded_missing_excused_unentered() {
    let s = assessment_stats(
        &[
            ScoreValue::Numeric(5.0),
            ScoreValue::Missing,
            ScoreValue::Excused,
            ScoreValue::Unentered,
            ScoreValue::Numeric(9.0),
        ],
        10.0,
    );
    assert_eq!(s.recorded, 2);
    assert_eq!(s.missing, 1);
    assert_eq!(s.excused, 1);
    assert_eq!(s.unentered, 1);
    assert_eq!(s.sum, 14.0);
    assert_eq!(s.average, Some(70.0));
}

#[test]
fn weight_sum_of() {
    let a = sample_assessments();
    assert_eq!(sorndi_core::parity::weight_sum_of(&a), 3.0);
}

#[test]
fn attendance_summary_counts_statuses_untouched_stay_not_recorded() {
    let s = attendance_summary(&[
        Some(AttendanceStatus::Present),
        Some(AttendanceStatus::Late),
        None,
        Some(AttendanceStatus::Unknown("weird".into())),
    ]);
    assert_eq!(s.present, 1);
    assert_eq!(s.late, 1);
    assert_eq!(s.not_recorded, 2);
    assert_eq!(s.absent_unexcused, 0);
}

#[test]
fn attendance_rate_counts_present_and_remote_over_recorded_only() {
    let rows = [
        Some(AttendanceStatus::Present),
        Some(AttendanceStatus::Remote),
        Some(AttendanceStatus::Late),
        Some(AttendanceStatus::AbsentUnexcused),
        None,
    ];
    assert_eq!(attendance_rate(&rows), Some(50.0));
    assert_eq!(attendance_rate(&[]), None);
}

#[test]
fn template_stages_returns_editable_copy_unknown_is_none() {
    let mut a = template_stages("worked_example").unwrap_or_default();
    assert!(!a.is_empty());
    a[0].minutes = 999;
    let b = template_stages("worked_example").unwrap_or_default();
    assert!(b[0].minutes < 100);
    assert!(template_stages("nope").is_none());
}

#[test]
fn plan_total_minutes_and_warnings() {
    let stages = vec![
        LessonStage {
            name: "S1".into(),
            minutes: 30,
            note: String::new(),
        },
        LessonStage {
            name: "S2".into(),
            minutes: 15,
            note: String::new(),
        },
    ];
    assert_eq!(plan_total_minutes(&stages), 45);
    assert_eq!(
        plan_warnings(&stages, Some(40), true),
        vec![PlanWarning::OverTime]
    );
    assert_eq!(
        plan_warnings(&stages, Some(45), false),
        vec![PlanWarning::NoObjective]
    );
    assert_eq!(plan_warnings(&[], None, true), vec![PlanWarning::NoStages]);
}

#[test]
fn csv_escaping_and_tocsv_row_format() {
    assert_eq!(csv_escape("plain"), "plain");
    assert_eq!(csv_escape("has \"quotes\""), "\"has \"\"quotes\"\"\"");
    assert_eq!(csv_escape("a,b\nc"), "\"a,b\nc\"");
    let csv = to_csv(&["a", "b"], &[vec!["1", "x,y"], vec!["2", "\"q\""]]);
    assert_eq!(csv, "a,b\r\n1,\"x,y\"\r\n2,\"\"\"q\"\"\"");
}

#[test]
fn today_iso_formats_local_date() {
    assert_eq!(today_iso_from_ymd(2026, 11, 10), "2026-11-10");
}

#[test]
fn weekday_index_maps_iso_to_js_weekday() {
    assert_eq!(weekday_index("2026-11-10"), Some(2)); // Tuesday
    assert_eq!(weekday_index("2026-11-15"), Some(0)); // Sunday
}
