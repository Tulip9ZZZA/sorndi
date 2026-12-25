use crate::model::AttendanceStatus;
use serde::{Deserialize, Serialize};

/// Typed record/lesson content block (clean-room Rust tagged enum).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RecordBlock {
    Text {
        label: String,
        value: String,
    },
    Checkbox {
        label: String,
        checked: bool,
    },
    Number {
        label: String,
        value: f64,
    },
    Choice {
        label: String,
        options: Vec<String>,
        selected: Option<usize>,
    },
    Checklist {
        label: String,
        items: Vec<(String, bool)>,
    },
}

/// Prefills "NA" for absent students while leaving present/unrecorded students editable.
pub fn prefill_for_absence(attendance: Option<&AttendanceStatus>) -> &'static str {
    match attendance {
        Some(
            AttendanceStatus::AbsentExcused
            | AttendanceStatus::AbsentUnexcused
            | AttendanceStatus::Sick,
        ) => "NA",
        _ => "",
    }
}
