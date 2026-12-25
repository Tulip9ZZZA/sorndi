use sorndi_core::migration::{export_store_json, import_v2_or_v3_json};
use sorndi_core::model::{AttendanceStatus, ScoreValue};

const V2_FIXTURE: &str = include_str!("fixtures/v2_backup_full.json");

#[test]
fn v2_backup_restores_all_11_collections_with_zero_loss() {
    let store = match import_v2_or_v3_json(V2_FIXTURE) {
        Ok(s) => s,
        Err(e) => panic!("expected v2 fixture to migrate cleanly: {e}"),
    };

    assert_eq!(store.version, 3);
    assert_eq!(store.settings.lang, "th");
    assert_eq!(store.settings.teacher_name, "ครูสมชาย ใจดี");
    assert!(!store.settings.behaviour_points_enabled);

    // Count + key-field checks on all collections
    assert_eq!(store.classes.len(), 1);
    assert_eq!(store.classes[0].id.as_str(), "cls_m2_sci");
    assert_eq!(store.classes[0].timetable.len(), 2);

    assert_eq!(store.students.len(), 3);
    assert!(store.students[0].active);
    assert_eq!(store.students[1].notes, "");
    assert!(!store.students[2].active); // archived student preserved

    assert_eq!(store.objectives.len(), 1);
    assert_eq!(store.objectives[0].id.as_str(), "obj_1");

    assert_eq!(store.lessons.len(), 1);
    assert_eq!(store.lessons[0].stages.len(), 2);

    assert_eq!(store.sessions.len(), 1);
    assert_eq!(store.sessions[0].date, "2026-11-10");

    assert_eq!(store.attendance.len(), 3);
    assert_eq!(store.attendance[0].status, Some(AttendanceStatus::Present));
    assert_eq!(store.attendance[0].history.len(), 1);
    assert_eq!(
        store.attendance[1].status,
        Some(AttendanceStatus::Unknown("legacy_custom_status".into()))
    );
    assert_eq!(store.attendance[2].status, None);

    assert_eq!(store.assessments.len(), 2);
    assert_eq!(store.assessments[0].max_score, 10.0);

    assert_eq!(store.scores.len(), 4);
    assert_eq!(store.scores[0].value, ScoreValue::Numeric(8.5));
    assert_eq!(store.scores[1].value, ScoreValue::Missing);
    assert_eq!(store.scores[2].value, ScoreValue::Excused);
    assert_eq!(store.scores[3].value, ScoreValue::Unentered);

    assert_eq!(store.record_templates.len(), 1);
    assert_eq!(store.record_templates[0].fields.len(), 1);

    assert_eq!(store.record_entries.len(), 1);
    assert_eq!(store.record_entries[0].value, "✓");

    assert_eq!(store.quizzes.len(), 1);
    assert_eq!(store.quizzes[0].questions.len(), 1);

    assert_eq!(store.quiz_runs.len(), 1);
    assert_eq!(store.quiz_runs[0].mode, "projector");

    // Unknown top-level key preserved across round-trip
    assert!(store.extra.contains_key("customExtraKeyFromV2Plugin"));
    let re_serialized = match export_store_json(&store) {
        Ok(s) => s,
        Err(e) => panic!("re-serialization failed: {e}"),
    };
    let roundtripped = match import_v2_or_v3_json(&re_serialized) {
        Ok(s) => s,
        Err(e) => panic!("roundtrip import failed: {e}"),
    };
    assert_eq!(roundtripped, store);
}
