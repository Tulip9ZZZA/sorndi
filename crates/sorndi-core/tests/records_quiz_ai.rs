use sorndi_core::ai_prompt::{
    PromptProfile, PromptStyle, ThaiLessonPromptInput, build_thai_lesson_prompt,
};
use sorndi_core::model::AttendanceStatus;
use sorndi_core::quiz::{
    QuizScoringRule, ResponseKind, aggregate_quiz_score, evaluate_item, infer_response_kind,
};
use sorndi_core::records::{RecordBlock, prefill_for_absence};

#[test]
fn record_blocks_roundtrip_and_absence_prefill() {
    let blocks = vec![
        RecordBlock::Text {
            label: "หมายเหตุ".into(),
            value: "ส่งครบ".into(),
        },
        RecordBlock::Checkbox {
            label: "นำสมุดมา".into(),
            checked: true,
        },
        RecordBlock::Choice {
            label: "ระดับความเข้าใจ".into(),
            options: vec!["ดีมาก".into(), "พอใช้".into()],
            selected: Some(0),
        },
    ];
    let json = match serde_json::to_string(&blocks) {
        Ok(s) => s,
        Err(e) => panic!("serialize failed: {e}"),
    };
    let parsed: Vec<RecordBlock> = match serde_json::from_str(&json) {
        Ok(v) => v,
        Err(e) => panic!("deserialize failed: {e}"),
    };
    assert_eq!(parsed, blocks);

    assert_eq!(
        prefill_for_absence(Some(&AttendanceStatus::AbsentUnexcused)),
        "NA"
    );
    assert_eq!(prefill_for_absence(Some(&AttendanceStatus::Sick)), "NA");
    assert_eq!(prefill_for_absence(Some(&AttendanceStatus::Present)), "");
    assert_eq!(prefill_for_absence(None), "");
}

#[test]
fn quiz_scoring_all_or_nothing_and_partial_credit_clamped() {
    assert_eq!(infer_response_kind(&[1]), ResponseKind::Single);
    assert_eq!(infer_response_kind(&[0, 2]), ResponseKind::Multiple);

    // Single-choice exact match
    assert_eq!(
        evaluate_item(&[1], &[1], QuizScoringRule::PartialCredit),
        1.0
    );
    assert_eq!(
        evaluate_item(&[1], &[0, 1], QuizScoringRule::PartialCredit),
        0.0
    );

    // Multi-choice all-or-nothing
    assert_eq!(
        evaluate_item(&[0, 2], &[0], QuizScoringRule::AllOrNothing),
        0.0
    );
    assert_eq!(
        evaluate_item(&[0, 2], &[2, 0], QuizScoringRule::AllOrNothing),
        1.0
    );

    // Multi-choice partial credit: (1 hit - 0 miss) / 2 = 0.5
    assert_eq!(
        evaluate_item(&[0, 2], &[0], QuizScoringRule::PartialCredit),
        0.5
    );
    // Clamped at 0.0 when misses exceed hits
    assert_eq!(
        evaluate_item(&[0, 2], &[1, 3], QuizScoringRule::PartialCredit),
        0.0
    );
}

#[test]
fn quiz_aggregate_scaling_and_zero_correct_guard() {
    assert_eq!(
        evaluate_item(&[], &[0], QuizScoringRule::PartialCredit),
        0.0
    );
    assert_eq!(aggregate_quiz_score(&[1.0, 0.5, 0.0], 10.0), 5.0);
    assert_eq!(aggregate_quiz_score(&[], 10.0), 0.0);
}

#[test]
fn ai_prompt_builder_renders_thai_6_step_prompt_offline() {
    let profile = PromptProfile {
        target_label: "ChatGPT / Gemini (Copy-Paste)".into(),
        style: PromptStyle::ActiveLearning,
        language: "th".into(),
    };
    let input = ThaiLessonPromptInput {
        grade_level: "ม.2".into(),
        subject: "วิทยาศาสตร์".into(),
        unit_title: "วงจรไฟฟ้าอย่างง่าย".into(),
        hours: 2,
        indicators_be2551: "ว 2.3 ม.2/1".into(),
        kpa_knowledge: "อธิบายการไหลของกระแสไฟฟ้า".into(),
        kpa_process: "ต่อวงจรอนุกรมและขนานได้".into(),
        kpa_attitude: "ใฝ่เรียนรู้และทำงานร่วมกับผู้อื่น".into(),
        pedagogy: "Active Learning / GPAS 5 Steps".into(),
        competencies: "การคิดและการแก้ปัญหา".into(),
        desirable_traits: "มีวินัย ใฝ่เรียนรู้".into(),
        classroom_context: "นักเรียน 30 คน ไม่มีโทรศัพท์มือถือในห้องเรียน".into(),
    };
    let prompt = build_thai_lesson_prompt(&profile, &input);
    assert!(prompt.contains("พ.ศ. 2551"));
    assert!(prompt.contains("ว 2.3 ม.2/1"));
    assert!(prompt.contains("Active Learning / GPAS 5 Steps"));
    assert!(prompt.contains("5E"));
    assert!(prompt.contains("ระดับ 4 / 3 / 2 / 1"));
}
