use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PromptStyle {
    Concise,
    Detailed,
    ActiveLearning,
}

/// Config-only prompt profile. SORNDI makes zero network calls and stores zero API keys:
/// teachers copy the generated prompt into any AI tool they choose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromptProfile {
    pub target_label: String,
    pub style: PromptStyle,
    pub language: String,
}

impl Default for PromptProfile {
    fn default() -> Self {
        Self {
            target_label: "Any AI Chat (Copy & Paste)".to_string(),
            style: PromptStyle::ActiveLearning,
            language: "th".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ThaiLessonPromptInput {
    pub grade_level: String,
    pub subject: String,
    pub unit_title: String,
    pub hours: u32,
    pub indicators_be2551: String,
    pub kpa_knowledge: String,
    pub kpa_process: String,
    pub kpa_attitude: String,
    pub pedagogy: String,
    pub competencies: String,
    pub desirable_traits: String,
    pub classroom_context: String,
}

/// Builds a copyable Thai BE 2551 6-step lesson-plan prompt completely offline.
pub fn build_thai_lesson_prompt(profile: &PromptProfile, input: &ThaiLessonPromptInput) -> String {
    let style_note = match profile.style {
        PromptStyle::Concise => "สรุปกระชับ ใช้สอนจริงได้ทันทีใน 1 หน้า",
        PromptStyle::Detailed => "ละเอียดครบองค์ประกอบ พร้อมคำถามนำคิดและใบงาน",
        PromptStyle::ActiveLearning => "เน้น Active Learning / GPAS 5 Steps และกิจกรรมลงมือปฏิบัติ",
    };

    format!(
        "คุณคือผู้เชี่ยวชาญการออกแบบแผนการจัดการเรียนรู้ตามหลักสูตรแกนกลาง พ.ศ. 2551\n\
         รูปแบบที่ต้องการ: {style_note} (สำหรับคัดลอกไปใช้กับ: {target})\n\n\
         1. ข้อมูลพื้นฐาน: ระดับชั้น {grade} | วิชา {subject} | หน่วยการเรียนรู้: {unit} | เวลา {hours} ชั่วโมง\n\
         2. ตัวชี้วัด (พ.ศ. 2551): {indicators}\n\
         3. จุดประสงค์การเรียนรู้ (K-P-A):\n\
            - K (ความรู้): {k}\n\
            - P (ทักษะ/กระบวนการ): {p}\n\
            - A (เจตคติ): {a}\n\
         4. รูปแบบการสอน: {pedagogy}\n\
         5. สมรรถนะสำคัญ 5 ประการ และคุณลักษณะอันพึงประสงค์ 8 ประการ: {comp} / {traits}\n\
         6. บริบทห้องเรียน: {ctx}\n\n\
         กรุณาสร้างแผนการสอนเป็นภาษาไทย ประกอบด้วย:\n\
         - ขั้นตอนการจัดกิจกรรม 5E (ระบุนาทีต่อขั้น)\n\
         - สื่อและอุปกรณ์ที่ไม่ต้องพึ่งพาโทรศัพท์มือถือของนักเรียน\n\
         - ตารางเกณฑ์การประเมินรูบริก 4 ระดับ (ระดับ 4 / 3 / 2 / 1)",
        style_note = style_note,
        target = profile.target_label,
        grade = input.grade_level,
        subject = input.subject,
        unit = input.unit_title,
        hours = input.hours,
        indicators = input.indicators_be2551,
        k = input.kpa_knowledge,
        p = input.kpa_process,
        a = input.kpa_attitude,
        pedagogy = input.pedagogy,
        comp = input.competencies,
        traits = input.desirable_traits,
        ctx = input.classroom_context,
    )
}
