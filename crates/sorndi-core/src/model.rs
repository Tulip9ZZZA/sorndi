use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreError {
    InvalidJson(String),
    UnsupportedVersion(u32),
    InvalidDate(String),
    HolidayBlocked(String),
    DateOutOfRange {
        date: String,
        start: String,
        end: String,
    },
    InvalidWeightSum {
        actual: i64,
    },
    DuplicateWeightCategory(String),
    EmptyWeightList,
    OverrideNoteRequired,
    BehaviourPointsDisabled,
    Io(String),
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidJson(msg) => write!(f, "invalid JSON: {msg}"),
            Self::UnsupportedVersion(v) => write!(f, "unsupported store version: {v}"),
            Self::InvalidDate(d) => write!(f, "invalid ISO date: {d}"),
            Self::HolidayBlocked(d) => write!(f, "attendance blocked on holiday: {d}"),
            Self::DateOutOfRange { date, start, end } => {
                write!(f, "date {date} is outside term range {start}..={end}")
            }
            Self::InvalidWeightSum { actual } => {
                write!(
                    f,
                    "assessment weights must sum to 100.00, got {:.2}",
                    *actual as f64 / 100.0
                )
            }
            Self::DuplicateWeightCategory(c) => write!(f, "duplicate weight category: {c}"),
            Self::EmptyWeightList => write!(f, "at least one weight category is required"),
            Self::OverrideNoteRequired => {
                write!(
                    f,
                    "a non-empty teacher note is required when overriding a grade"
                )
            }
            Self::BehaviourPointsDisabled => {
                write!(f, "behaviour points are disabled in Settings")
            }
            Self::Io(msg) => write!(f, "storage I/O error: {msg}"),
        }
    }
}

impl std::error::Error for CoreError {}

macro_rules! id_type {
    ($name:ident) => {
        #[derive(
            Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(pub String);

        impl From<&str> for $name {
            fn from(value: &str) -> Self {
                Self(value.to_string())
            }
        }

        impl From<String> for $name {
            fn from(value: String) -> Self {
                Self(value)
            }
        }

        impl $name {
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
    };
}

id_type!(ClassId);
id_type!(StudentId);
id_type!(ObjectiveId);
id_type!(LessonId);
id_type!(SessionId);
id_type!(AssessmentId);
id_type!(RecordTemplateId);
id_type!(QuizId);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default = "default_lang")]
    pub lang: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub teacher_name: String,
    #[serde(default)]
    pub school: String,
    /// Behaviour points and star trackers are off by default per locked privacy decision.
    #[serde(default)]
    pub behaviour_points_enabled: bool,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

fn default_lang() -> String {
    "th".to_string()
}

fn default_theme() -> String {
    "system".to_string()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: default_lang(),
            theme: default_theme(),
            teacher_name: String::new(),
            school: String::new(),
            behaviour_points_enabled: false,
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimetableSlot {
    pub day: u8,
    #[serde(default)]
    pub start: String,
    #[serde(default)]
    pub end: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Classroom {
    pub id: ClassId,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub subject: String,
    #[serde(default)]
    pub grade_level: String,
    #[serde(default)]
    pub room: String,
    #[serde(default)]
    pub term: String,
    #[serde(default)]
    pub archived: bool,
    #[serde(default)]
    pub created_at: u64,
    #[serde(default)]
    pub timetable: Vec<TimetableSlot>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Student {
    pub id: StudentId,
    pub class_id: ClassId,
    #[serde(default)]
    pub student_number: String,
    #[serde(default)]
    pub full_name: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default = "default_true")]
    pub active: bool,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Objective {
    pub id: ObjectiveId,
    pub class_id: ClassId,
    #[serde(default)]
    pub statement: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LessonStage {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub minutes: u32,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Lesson {
    pub id: LessonId,
    pub class_id: ClassId,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub objective: String,
    #[serde(default)]
    pub template: String,
    #[serde(default)]
    pub stages: Vec<LessonStage>,
    #[serde(default)]
    pub planned_date: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub created_at: u64,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeachingSession {
    pub id: SessionId,
    pub class_id: ClassId,
    #[serde(default)]
    pub lesson_id: Option<LessonId>,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub start_time: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub reflection: String,
    #[serde(default)]
    pub next_action: String,
    #[serde(default)]
    pub created_at: u64,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AttendanceStatus {
    Present,
    Late,
    AbsentExcused,
    AbsentUnexcused,
    Sick,
    LeftEarly,
    Remote,
    Other,
    /// Preserves unknown status values from v2 backups without data loss.
    Unknown(String),
}

impl AttendanceStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Present => "present",
            Self::Late => "late",
            Self::AbsentExcused => "absent_excused",
            Self::AbsentUnexcused => "absent_unexcused",
            Self::Sick => "sick",
            Self::LeftEarly => "left_early",
            Self::Remote => "remote",
            Self::Other => "other",
            Self::Unknown(raw) => raw.as_str(),
        }
    }

    pub fn from_raw(s: &str) -> Self {
        match s {
            "present" => Self::Present,
            "late" => Self::Late,
            "absent_excused" => Self::AbsentExcused,
            "absent_unexcused" => Self::AbsentUnexcused,
            "sick" => Self::Sick,
            "left_early" => Self::LeftEarly,
            "remote" => Self::Remote,
            "other" => Self::Other,
            other => Self::Unknown(other.to_string()),
        }
    }

    pub fn is_known(&self) -> bool {
        !matches!(self, Self::Unknown(_))
    }
}

impl Serialize for AttendanceStatus {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for AttendanceStatus {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from_raw(&s))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceHistoryEntry {
    pub from: Option<AttendanceStatus>,
    pub to: Option<AttendanceStatus>,
    #[serde(default)]
    pub actor: String,
    #[serde(default)]
    pub at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceRow {
    #[serde(default)]
    pub id: String,
    pub session_id: SessionId,
    pub student_id: StudentId,
    #[serde(default)]
    pub status: Option<AttendanceStatus>,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub history: Vec<AttendanceHistoryEntry>,
    #[serde(default)]
    pub updated_at: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Assessment {
    pub id: AssessmentId,
    pub class_id: ClassId,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub date: String,
    pub max_score: f64,
    pub weight: f64,
    #[serde(default)]
    pub objective_id: Option<ObjectiveId>,
    #[serde(default)]
    pub created_at: u64,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ScoreValue {
    Numeric(f64),
    Missing,
    Excused,
    Unentered,
}

impl Serialize for ScoreValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Numeric(v) => serializer.serialize_f64(*v),
            Self::Missing => serializer.serialize_str("missing"),
            Self::Excused => serializer.serialize_str("excused"),
            Self::Unentered => serializer.serialize_none(),
        }
    }
}

impl<'de> Deserialize<'de> for ScoreValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let val = serde_json::Value::deserialize(deserializer)?;
        match val {
            serde_json::Value::Null => Ok(Self::Unentered),
            serde_json::Value::Number(n) => Ok(n
                .as_f64()
                .filter(|x| x.is_finite())
                .map_or(Self::Unentered, Self::Numeric)),
            serde_json::Value::String(s) => match s.as_str() {
                "missing" => Ok(Self::Missing),
                "excused" => Ok(Self::Excused),
                _ => Ok(Self::Unentered),
            },
            _ => Ok(Self::Unentered),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoreEntry {
    pub assessment_id: AssessmentId,
    pub student_id: StudentId,
    pub value: ScoreValue,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordFieldDef {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default, rename = "type")]
    pub field_type: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordTemplate {
    pub id: RecordTemplateId,
    pub class_id: ClassId,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub fields: Vec<RecordFieldDef>,
    #[serde(default)]
    pub created_at: u64,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordEntry {
    pub id: String,
    pub template_id: RecordTemplateId,
    pub session_id: SessionId,
    pub student_id: StudentId,
    pub field_id: String,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub auto: bool,
    #[serde(default)]
    pub at: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuizQuestion {
    #[serde(default)]
    pub prompt: String,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub correct: usize,
    #[serde(default)]
    pub explanation: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Quiz {
    pub id: QuizId,
    pub class_id: ClassId,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub objective: String,
    #[serde(default)]
    pub seconds: u32,
    #[serde(default)]
    pub created_at: u64,
    #[serde(default)]
    pub questions: Vec<QuizQuestion>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuizRun {
    pub id: String,
    pub quiz_id: QuizId,
    #[serde(default)]
    pub session_id: Option<SessionId>,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub mode: String,
    #[serde(default)]
    pub results: serde_json::Value,
    #[serde(default)]
    pub teams: Option<serde_json::Value>,
    #[serde(default)]
    pub created_at: u64,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Store {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub classes: Vec<Classroom>,
    #[serde(default)]
    pub students: Vec<Student>,
    #[serde(default)]
    pub objectives: Vec<Objective>,
    #[serde(default)]
    pub lessons: Vec<Lesson>,
    #[serde(default)]
    pub sessions: Vec<TeachingSession>,
    #[serde(default)]
    pub attendance: Vec<AttendanceRow>,
    #[serde(default)]
    pub assessments: Vec<Assessment>,
    #[serde(default)]
    pub scores: Vec<ScoreEntry>,
    #[serde(default)]
    pub record_templates: Vec<RecordTemplate>,
    #[serde(default)]
    pub record_entries: Vec<RecordEntry>,
    #[serde(default)]
    pub quizzes: Vec<Quiz>,
    #[serde(default)]
    pub quiz_runs: Vec<QuizRun>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

fn default_version() -> u32 {
    3
}

impl Default for Store {
    fn default() -> Self {
        Self {
            version: default_version(),
            settings: Settings::default(),
            classes: Vec::new(),
            students: Vec::new(),
            objectives: Vec::new(),
            lessons: Vec::new(),
            sessions: Vec::new(),
            attendance: Vec::new(),
            assessments: Vec::new(),
            scores: Vec::new(),
            record_templates: Vec::new(),
            record_entries: Vec::new(),
            quizzes: Vec::new(),
            quiz_runs: Vec::new(),
            extra: BTreeMap::new(),
        }
    }
}
