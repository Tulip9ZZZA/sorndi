use sorndi_core::exports::{
    LinkHubItem, ScoreboardEntry, render_local_link_hub_html, render_local_scoreboard_html,
};
use sorndi_core::extras::{
    BehaviourTracker, MoneyCollectionRow, format_money_receipt, summarize_money_collection,
};
use sorndi_core::model::{CoreError, Settings, Store, StudentId};
use sorndi_core::storage::{load_store_from_path, save_store_to_path};
use sorndi_core::tools::{ClassTimer, FairPicker, split_balanced_teams};
use std::collections::BTreeSet;

#[test]
fn settings_behaviour_points_default_false() {
    let s = Settings::default();
    assert!(!s.behaviour_points_enabled);
}

#[test]
fn storage_roundtrip_tempdir() {
    let dir = std::env::temp_dir().join("sorndi_core_storage_test");
    let path = dir.join("store.json");
    let _ = std::fs::remove_file(&path);

    // Missing file returns default store
    let empty = match load_store_from_path(&path) {
        Ok(s) => s,
        Err(e) => panic!("expected default store: {e}"),
    };
    assert_eq!(empty.version, 3);
    assert!(!empty.settings.behaviour_points_enabled);

    let mut store = Store::default();
    store.settings.teacher_name = "ครูสมหญิง".into();
    assert!(save_store_to_path(&path, &store).is_ok());

    let loaded = match load_store_from_path(&path) {
        Ok(s) => s,
        Err(e) => panic!("reload failed: {e}"),
    };
    assert_eq!(loaded.settings.teacher_name, "ครูสมหญิง");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn html_exports_escape_and_render_offline() {
    let board = render_local_scoreboard_html(
        "ม.2/1 <script>alert(1)</script>",
        "1/2569",
        &[ScoreboardEntry {
            student_number: "1".into(),
            display_name: "อาริสา & โชคชัย".into(),
            total_pct: Some(84.5),
            grade_label: "4".into(),
        }],
    );
    assert!(!board.contains("<script>"));
    assert!(board.contains("&lt;script&gt;"));
    assert!(board.contains("84.5%"));
    assert!(board.contains("ลงชื่อครูผู้สอน"));
    assert!(!board.contains("http://") && !board.contains("https://"));

    let hub = render_local_link_hub_html(
        "ครูบอส",
        "รวมลิงก์ห้องเรียน",
        &[
            LinkHubItem {
                title: "ใบงาน".into(),
                url: "https://example.org/sheet".into(),
                description: "ดาวน์โหลดใบงาน".into(),
            },
            LinkHubItem {
                title: "Unsafe".into(),
                url: "javascript:alert(1)".into(),
                description: "blocked".into(),
            },
        ],
    );
    assert!(hub.contains("https://example.org/sheet"));
    assert!(!hub.contains("javascript:alert"));
}

#[test]
fn classroom_tools_timer_randomizer_teams() {
    let mut timer = ClassTimer::new(1, 5);
    assert_eq!(timer.formatted(), "01:05");
    timer.start();
    assert!(!timer.tick(60));
    assert_eq!(timer.formatted(), "00:05");
    assert!(timer.tick(5));
    assert_eq!(timer.formatted(), "00:00");
    assert!(!timer.running);
    timer.reset();
    assert_eq!(timer.formatted(), "01:05");

    let roster = vec!["A".into(), "B".into(), "C".into(), "D".into()];
    let mut picker = FairPicker::new(roster.clone(), 42);
    let mut first_round = BTreeSet::new();
    for _ in 0..4 {
        if let Some(name) = picker.pick_next() {
            first_round.insert(name);
        }
    }
    assert_eq!(first_round.len(), 4);

    let teams = split_balanced_teams(&roster, 2, 7);
    assert_eq!(teams.len(), 2);
    assert_eq!(teams[0].len(), 2);
    assert_eq!(teams[1].len(), 2);
}

#[test]
fn behaviour_points_gated_off_by_default() {
    let mut tracker = BehaviourTracker::default();
    let mut settings = Settings::default();
    let st = StudentId::from("st1");

    assert_eq!(
        tracker.add_points(&settings, &st, 1),
        Err(CoreError::BehaviourPointsDisabled)
    );
    assert_eq!(
        tracker.add_star(&settings, &st),
        Err(CoreError::BehaviourPointsDisabled)
    );

    settings.behaviour_points_enabled = true;
    assert_eq!(tracker.add_points(&settings, &st, 5), Ok(5));
    for _ in 0..19 {
        assert_eq!(tracker.add_star(&settings, &st).map(|x| x.1), Ok(false));
    }
    // 20th star triggers milestone claim and resets count to 0
    assert_eq!(tracker.add_star(&settings, &st), Ok((0, true)));
    assert_eq!(tracker.milestones_claimed.get(&st), Some(&1));
}

#[test]
fn money_tracker_balances_and_receipt() {
    let rows = vec![
        MoneyCollectionRow {
            student_id: StudentId::from("s1"),
            student_name: "อาริสา".into(),
            target_baht: 50,
            paid_baht: 50,
        },
        MoneyCollectionRow {
            student_id: StudentId::from("s2"),
            student_name: "โชคชัย".into(),
            target_baht: 50,
            paid_baht: 20,
        },
    ];
    let sum = summarize_money_collection(&rows);
    assert_eq!(sum.collected_baht, 70);
    assert_eq!(sum.target_total_baht, 100);
    assert_eq!(sum.outstanding_baht, 30);
    assert_eq!(sum.paid_count, 1);
    assert_eq!(sum.unpaid_count, 1);

    let receipt = format_money_receipt("ค่าชีทวิทย์", "2026-11-10", &rows[0]);
    assert!(receipt.contains("จ่ายแล้ว"));
    assert!(receipt.contains("50 บาท"));
}
