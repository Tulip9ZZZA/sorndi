use crate::model::{AttendanceStatus, CoreError};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq)]
pub struct WeightCategory {
    pub name: String,
    pub weight_pct: f64,
}

/// Enforces non-empty unique categories whose percentage weights sum to 100.00.
pub fn validate_weight_categories(categories: &[WeightCategory]) -> Result<(), CoreError> {
    if categories.is_empty() {
        return Err(CoreError::EmptyWeightList);
    }
    let mut seen = BTreeSet::new();
    let mut total_hundredths: i64 = 0;
    for cat in categories {
        let key = cat.name.trim().to_lowercase();
        if !seen.insert(key) {
            return Err(CoreError::DuplicateWeightCategory(cat.name.clone()));
        }
        let scaled = (cat.weight_pct * 100.0).round() as i64;
        total_hundredths += scaled;
    }
    if total_hundredths != 10_000 {
        return Err(CoreError::InvalidWeightSum {
            actual: total_hundredths,
        });
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttendanceGradeBucket {
    Present,
    Absent,
    Excused,
    Uncounted,
}

/// Explicit mapping from classroom attendance status to grading bucket.
pub fn map_attendance_to_grade_bucket(status: Option<&AttendanceStatus>) -> AttendanceGradeBucket {
    match status {
        Some(AttendanceStatus::Present | AttendanceStatus::Remote | AttendanceStatus::Late) => {
            AttendanceGradeBucket::Present
        }
        Some(AttendanceStatus::AbsentUnexcused) => AttendanceGradeBucket::Absent,
        Some(AttendanceStatus::AbsentExcused | AttendanceStatus::Sick) => {
            AttendanceGradeBucket::Excused
        }
        Some(
            AttendanceStatus::LeftEarly | AttendanceStatus::Other | AttendanceStatus::Unknown(_),
        )
        | None => AttendanceGradeBucket::Uncounted,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct GradeBand {
    pub min_pct: f64,
    pub max_pct: f64,
    pub label: String,
}

/// Standard Thai 0-4 grading scale (8 bands).
pub fn thai_four_point_scale() -> Vec<GradeBand> {
    vec![
        GradeBand {
            min_pct: 80.0,
            max_pct: 100.0,
            label: "4".into(),
        },
        GradeBand {
            min_pct: 75.0,
            max_pct: 79.99,
            label: "3.5".into(),
        },
        GradeBand {
            min_pct: 70.0,
            max_pct: 74.99,
            label: "3".into(),
        },
        GradeBand {
            min_pct: 65.0,
            max_pct: 69.99,
            label: "2.5".into(),
        },
        GradeBand {
            min_pct: 60.0,
            max_pct: 64.99,
            label: "2".into(),
        },
        GradeBand {
            min_pct: 55.0,
            max_pct: 59.99,
            label: "1.5".into(),
        },
        GradeBand {
            min_pct: 50.0,
            max_pct: 54.99,
            label: "1".into(),
        },
        GradeBand {
            min_pct: 0.0,
            max_pct: 49.99,
            label: "0".into(),
        },
    ]
}

/// Looks up the matching grade label by checking bands from highest `min_pct` downward.
pub fn lookup_grade_band(bands: &[GradeBand], pct: f64) -> Option<&str> {
    if !pct.is_finite() || pct < 0.0 {
        return None;
    }
    let mut ordered: Vec<&GradeBand> = bands.iter().collect();
    ordered.sort_by(|a, b| b.min_pct.total_cmp(&a.min_pct));
    for band in ordered {
        if pct >= band.min_pct && pct <= band.max_pct {
            return Some(band.label.as_str());
        }
    }
    None
}

#[derive(Debug, Clone, PartialEq)]
pub struct StudentGradeRecord {
    pub computed_pct: f64,
    pub final_pct: f64,
    pub is_overridden: bool,
    pub teacher_note: String,
}

impl StudentGradeRecord {
    pub fn from_computed(computed_pct: f64) -> Self {
        Self {
            computed_pct,
            final_pct: computed_pct,
            is_overridden: false,
            teacher_note: String::new(),
        }
    }

    pub fn apply_override(&mut self, new_pct: f64, note: &str) -> Result<(), CoreError> {
        let trimmed = note.trim();
        if trimmed.is_empty() {
            return Err(CoreError::OverrideNoteRequired);
        }
        self.final_pct = new_pct;
        self.is_overridden = true;
        self.teacher_note = trimmed.to_string();
        Ok(())
    }

    pub fn clear_override(&mut self) {
        self.final_pct = self.computed_pct;
        self.is_overridden = false;
        self.teacher_note.clear();
    }
}
