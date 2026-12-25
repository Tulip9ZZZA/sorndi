#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Th,
    En,
}

impl Lang {
    pub fn from_code(code: &str) -> Self {
        if code.eq_ignore_ascii_case("en") {
            Self::En
        } else {
            Self::Th
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Th => "th",
            Self::En => "en",
        }
    }
}

pub const EN_STRINGS: &[(&str, &str)] = &[
    ("app.title", "SornDi - Teacher OS"),
    ("nav.today", "Today"),
    ("nav.attendance", "Attendance"),
    ("nav.scorebook", "Scorebook"),
    ("nav.ai_prompt", "AI Prompt"),
    ("nav.tools", "Tools"),
    ("nav.exports", "Exports"),
    ("nav.settings", "Settings"),
    ("today.heading", "Today in Class"),
    (
        "today.local_note",
        "Local-first, offline, no account required.",
    ),
    ("att.heading", "Session Attendance"),
    (
        "att.rule",
        "Untouched rows stay Not recorded and are never counted as absent.",
    ),
    ("score.heading", "Weighted Scorebook"),
    (
        "score.rule",
        "Missing and excused scores are excluded, never counted as zero.",
    ),
    ("ai.heading", "Offline Lesson-Plan Prompt Builder"),
    (
        "ai.copy_hint",
        "Copy this prompt into any AI tool. SornDi makes zero cloud calls.",
    ),
    ("tools.heading", "Classroom Tools"),
    ("tools.timer", "Class Timer"),
    ("tools.picker", "Fair Student Picker"),
    ("tools.teams", "Balanced Team Splitter"),
    ("exports.heading", "Local File Exports"),
    ("exports.scoreboard", "Export Local Scoreboard HTML"),
    ("exports.link_hub", "Export Local Link Hub HTML"),
    ("exports.save_now", "Save Store to Disk"),
    ("set.heading", "Settings"),
    ("set.teacher", "Teacher name"),
    ("set.school", "School"),
    ("set.lang", "Language"),
    (
        "set.behaviour_points",
        "Enable behaviour points and 20-star tracker (off by default)",
    ),
];

pub const TH_STRINGS: &[(&str, &str)] = &[
    ("app.title", "สอนดี - ระบบประจำวันครู"),
    ("nav.today", "วันนี้"),
    ("nav.attendance", "เช็คชื่อ"),
    ("nav.scorebook", "สมุดคะแนน"),
    ("nav.ai_prompt", "สร้างคำสั่ง AI"),
    ("nav.tools", "เครื่องมือ"),
    ("nav.exports", "ส่งออกไฟล์"),
    ("nav.settings", "ตั้งค่า"),
    ("today.heading", "คาบเรียนวันนี้"),
    ("today.local_note", "ทำงานออฟไลน์บนเครื่อง ไม่ต้องมีบัญชีผู้ใช้"),
    ("att.heading", "บันทึกการเข้าเรียน"),
    ("att.rule", "แถวที่ยังไม่บันทึกจะไม่ถูกนับเป็นขาดเรียน"),
    ("score.heading", "สมุดคะแนนถ่วงน้ำหนัก"),
    ("score.rule", "ไม่ส่งและยกเว้นจะไม่ถูกคิดเป็นศูนย์"),
    ("ai.heading", "เครื่องมือสร้างคำสั่งแผนการสอน (ออฟไลน์)"),
    (
        "ai.copy_hint",
        "คัดลอกคำสั่งนี้ไปวางใน AI ที่ต้องการ ไม่มีข้อมูลออกจากเครื่อง",
    ),
    ("tools.heading", "เครื่องมือในห้องเรียน"),
    ("tools.timer", "นาฬิกาจับเวลา"),
    ("tools.picker", "สุ่มชื่อนักเรียน"),
    ("tools.teams", "แบ่งกลุ่มอัตโนมัติ"),
    ("exports.heading", "ส่งออกไฟล์ลงเครื่อง"),
    ("exports.scoreboard", "ส่งออกใบคะแนน HTML"),
    ("exports.link_hub", "ส่งออกหน้ารวมลิงก์ HTML"),
    ("exports.save_now", "บันทึกข้อมูลลงเครื่อง"),
    ("set.heading", "การตั้งค่า"),
    ("set.teacher", "ชื่อครูผู้สอน"),
    ("set.school", "โรงเรียน"),
    ("set.lang", "ภาษา"),
    (
        "set.behaviour_points",
        "เปิดระบบสะสมแต้มและดาว 20 ดวง (ปิดไว้เป็นค่าเริ่มต้น)",
    ),
];

pub fn t(lang: Lang, key: &str) -> &'static str {
    let table = match lang {
        Lang::Th => TH_STRINGS,
        Lang::En => EN_STRINGS,
    };
    if let Some((_, val)) = table.iter().find(|(k, _)| *k == key) {
        return val;
    }
    if let Some((_, val)) = EN_STRINGS.iter().find(|(k, _)| *k == key) {
        return val;
    }
    ""
}
