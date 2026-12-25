use crate::i18n::{Lang, t};
use directories::ProjectDirs;
use sorndi_core::ai_prompt::{PromptProfile, ThaiLessonPromptInput, build_thai_lesson_prompt};
use sorndi_core::exports::{
    LinkHubItem, ScoreboardEntry, render_local_link_hub_html, render_local_scoreboard_html,
};
use sorndi_core::grading::{lookup_grade_band, thai_four_point_scale};
use sorndi_core::model::Store;
use sorndi_core::parity::weighted_total;
use sorndi_core::storage::{load_store_from_path, save_store_to_path};
use sorndi_core::tools::ClassTimer;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Today,
    Attendance,
    Scorebook,
    AiPrompt,
    Tools,
    Exports,
    Settings,
}

pub struct SorndiApp {
    pub store: Store,
    store_path: PathBuf,
    tab: Tab,
    status_msg: String,
    ai_input: ThaiLessonPromptInput,
    generated_prompt: String,
    timer: ClassTimer,
}

impl SorndiApp {
    pub fn load_default() -> Self {
        let store_path = default_store_path();
        let store = load_store_from_path(&store_path).unwrap_or_default();
        let ai_input = ThaiLessonPromptInput {
            grade_level: "ม.2".into(),
            subject: "วิทยาศาสตร์".into(),
            unit_title: "วงจรไฟฟ้าอย่างง่าย".into(),
            hours: 2,
            indicators_be2551: "ว 2.3 ม.2/1".into(),
            kpa_knowledge: "อธิบายการเปลี่ยนรูปพลังงานในวงจรไฟฟ้า".into(),
            kpa_process: "ต่อวงจรไฟฟ้าอย่างง่ายได้ถูกต้อง".into(),
            kpa_attitude: "ใฝ่เรียนรู้และรับผิดชอบ".into(),
            pedagogy: "Active Learning / GPAS 5 Steps".into(),
            competencies: "ความสามารถในการคิดและการแก้ปัญหา".into(),
            desirable_traits: "มีวินัย ใฝ่เรียนรู้ มุ่งมั่นในการทำงาน".into(),
            classroom_context: "ห้องเรียนปกติ ไม่มีโทรศัพท์มือถือของนักเรียน".into(),
        };
        let generated_prompt = build_thai_lesson_prompt(&PromptProfile::default(), &ai_input);
        Self {
            store,
            store_path,
            tab: Tab::Today,
            status_msg: String::new(),
            ai_input,
            generated_prompt,
            timer: ClassTimer::new(5, 0),
        }
    }

    fn lang(&self) -> Lang {
        Lang::from_code(&self.store.settings.lang)
    }

    fn save_now(&mut self) {
        match save_store_to_path(&self.store_path, &self.store) {
            Ok(()) => self.status_msg = format!("Saved: {}", self.store_path.display()),
            Err(e) => self.status_msg = format!("Save error: {e}"),
        }
    }
}

pub fn default_store_path() -> PathBuf {
    if let Some(dirs) = ProjectDirs::from("com", "sorndi", "sorndi") {
        dirs.data_local_dir().join("sorndi-store.json")
    } else {
        PathBuf::from("sorndi-store.json")
    }
}

impl eframe::App for SorndiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let lang = self.lang();
        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.strong(t(lang, "app.title"));
                ui.separator();
                let tabs = [
                    (Tab::Today, "nav.today"),
                    (Tab::Attendance, "nav.attendance"),
                    (Tab::Scorebook, "nav.scorebook"),
                    (Tab::AiPrompt, "nav.ai_prompt"),
                    (Tab::Tools, "nav.tools"),
                    (Tab::Exports, "nav.exports"),
                    (Tab::Settings, "nav.settings"),
                ];
                for (tab, key) in tabs {
                    if ui.selectable_label(self.tab == tab, t(lang, key)).clicked() {
                        self.tab = tab;
                    }
                }
            });
            ui.separator();

            match self.tab {
                Tab::Today => {
                    ui.heading(t(lang, "today.heading"));
                    ui.label(t(lang, "today.local_note"));
                    ui.label(format!(
                        "Classes: {} | Students: {} | Sessions: {}",
                        self.store.classes.len(),
                        self.store.students.len(),
                        self.store.sessions.len()
                    ));
                }
                Tab::Attendance => {
                    ui.heading(t(lang, "att.heading"));
                    ui.label(t(lang, "att.rule"));
                    ui.label(format!(
                        "Attendance records: {}",
                        self.store.attendance.len()
                    ));
                }
                Tab::Scorebook => {
                    ui.heading(t(lang, "score.heading"));
                    ui.label(t(lang, "score.rule"));
                    let scale = thai_four_point_scale();
                    for student in &self.store.students {
                        let wt =
                            weighted_total(&self.store.assessments, &student.id, |aid, sid| {
                                self.store
                                    .scores
                                    .iter()
                                    .find(|s| &s.assessment_id == aid && &s.student_id == sid)
                                    .map_or(sorndi_core::model::ScoreValue::Unentered, |s| {
                                        s.value.clone()
                                    })
                            });
                        let grade = wt
                            .total
                            .and_then(|pct| lookup_grade_band(&scale, pct))
                            .unwrap_or("-");
                        ui.label(format!(
                            "{}. {} | {:?} | Grade {}",
                            student.student_number, student.full_name, wt.total, grade
                        ));
                    }
                }
                Tab::AiPrompt => {
                    ui.heading(t(lang, "ai.heading"));
                    ui.label(t(lang, "ai.copy_hint"));
                    ui.horizontal(|ui| {
                        ui.label("Subject:");
                        ui.text_edit_singleline(&mut self.ai_input.subject);
                        ui.label("Unit:");
                        ui.text_edit_singleline(&mut self.ai_input.unit_title);
                    });
                    if ui.button("Generate Prompt").clicked() {
                        self.generated_prompt =
                            build_thai_lesson_prompt(&PromptProfile::default(), &self.ai_input);
                    }
                    ui.add(
                        egui::TextEdit::multiline(&mut self.generated_prompt)
                            .desired_rows(12)
                            .desired_width(f32::INFINITY),
                    );
                }
                Tab::Tools => {
                    ui.heading(t(lang, "tools.heading"));
                    ui.label(format!(
                        "{}: {}",
                        t(lang, "tools.timer"),
                        self.timer.formatted()
                    ));
                    ui.horizontal(|ui| {
                        if ui.button("Start").clicked() {
                            self.timer.start();
                        }
                        if ui.button("Pause").clicked() {
                            self.timer.pause();
                        }
                        if ui.button("Reset").clicked() {
                            self.timer.reset();
                        }
                    });
                }
                Tab::Exports => {
                    ui.heading(t(lang, "exports.heading"));
                    if ui.button(t(lang, "exports.save_now")).clicked() {
                        self.save_now();
                    }
                    if ui.button(t(lang, "exports.scoreboard")).clicked() {
                        let html = render_local_scoreboard_html(
                            "SornDi Scoreboard",
                            "Term 1",
                            &[ScoreboardEntry {
                                student_number: "1".into(),
                                display_name: "Sample".into(),
                                total_pct: Some(85.0),
                                grade_label: "4".into(),
                            }],
                        );
                        let out = self.store_path.with_file_name("scoreboard.html");
                        match std::fs::write(&out, html) {
                            Ok(()) => self.status_msg = format!("Exported: {}", out.display()),
                            Err(e) => self.status_msg = format!("Export error: {e}"),
                        }
                    }
                    if ui.button(t(lang, "exports.link_hub")).clicked() {
                        let html = render_local_link_hub_html(
                            &self.store.settings.teacher_name,
                            "Classroom Links",
                            &[LinkHubItem {
                                title: "Worksheet".into(),
                                url: "https://example.org".into(),
                                description: "Local hub export".into(),
                            }],
                        );
                        let out = self.store_path.with_file_name("link-hub.html");
                        match std::fs::write(&out, html) {
                            Ok(()) => self.status_msg = format!("Exported: {}", out.display()),
                            Err(e) => self.status_msg = format!("Export error: {e}"),
                        }
                    }
                }
                Tab::Settings => {
                    ui.heading(t(lang, "set.heading"));
                    ui.horizontal(|ui| {
                        ui.label(t(lang, "set.teacher"));
                        ui.text_edit_singleline(&mut self.store.settings.teacher_name);
                    });
                    ui.horizontal(|ui| {
                        ui.label(t(lang, "set.school"));
                        ui.text_edit_singleline(&mut self.store.settings.school);
                    });
                    ui.horizontal(|ui| {
                        ui.label(t(lang, "set.lang"));
                        if ui.selectable_label(lang == Lang::Th, "ไทย").clicked() {
                            self.store.settings.lang = Lang::Th.code().to_string();
                        }
                        if ui.selectable_label(lang == Lang::En, "English").clicked() {
                            self.store.settings.lang = Lang::En.code().to_string();
                        }
                    });
                    ui.checkbox(
                        &mut self.store.settings.behaviour_points_enabled,
                        t(lang, "set.behaviour_points"),
                    );
                    if ui.button(t(lang, "exports.save_now")).clicked() {
                        self.save_now();
                    }
                }
            }

            if !self.status_msg.is_empty() {
                ui.separator();
                ui.label(&self.status_msg);
            }
        });
    }
}
