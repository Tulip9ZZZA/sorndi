use crate::model::{
    Assessment, AssessmentId, AttendanceStatus, LessonStage, ScoreValue, StudentId,
};

#[derive(Debug, Clone, PartialEq)]
pub struct AssessmentStats {
    pub recorded: usize,
    pub missing: usize,
    pub excused: usize,
    pub unentered: usize,
    pub sum: f64,
    pub average: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WeightedContribution {
    pub assessment_id: AssessmentId,
    pub pct: f64,
    pub weight: f64,
    pub contribution: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WeightedTotal {
    pub total: Option<f64>,
    pub included: Vec<WeightedContribution>,
    pub missing: usize,
    pub excused: usize,
    pub weight_sum: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AttendanceSummary {
    pub present: usize,
    pub late: usize,
    pub absent_excused: usize,
    pub absent_unexcused: usize,
    pub sick: usize,
    pub left_early: usize,
    pub remote: usize,
    pub other: usize,
    pub not_recorded: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanWarning {
    NoObjective,
    OverTime,
    NoStages,
}

pub fn assessment_stats(scores: &[ScoreValue], max_score: f64) -> AssessmentStats {
    let mut recorded = 0usize;
    let mut missing = 0usize;
    let mut excused = 0usize;
    let mut unentered = 0usize;
    let mut sum = 0.0f64;

    for v in scores {
        match v {
            ScoreValue::Unentered => unentered += 1,
            ScoreValue::Missing => missing += 1,
            ScoreValue::Excused => excused += 1,
            ScoreValue::Numeric(n) if n.is_finite() => {
                recorded += 1;
                sum += n;
            }
            ScoreValue::Numeric(_) => unentered += 1,
        }
    }

    let average = if recorded > 0 && max_score > 0.0 {
        Some(sum / recorded as f64 / max_score * 100.0)
    } else {
        None
    };

    AssessmentStats {
        recorded,
        missing,
        excused,
        unentered,
        sum,
        average,
    }
}

pub fn weighted_total<F>(
    assessments: &[Assessment],
    student_id: &StudentId,
    mut get_score: F,
) -> WeightedTotal
where
    F: FnMut(&AssessmentId, &StudentId) -> ScoreValue,
{
    let mut included = Vec::new();
    let mut weight_sum = 0.0f64;
    let mut weighted_sum = 0.0f64;
    let mut missing = 0usize;
    let mut excused = 0usize;

    for a in assessments {
        match get_score(&a.id, student_id) {
            ScoreValue::Missing => missing += 1,
            ScoreValue::Excused => excused += 1,
            ScoreValue::Unentered => {}
            ScoreValue::Numeric(v) => {
                if !v.is_finite() || v < 0.0 || v > a.max_score || a.max_score <= 0.0 {
                    continue;
                }
                let pct = v / a.max_score * 100.0;
                let contribution = pct * a.weight;
                included.push(WeightedContribution {
                    assessment_id: a.id.clone(),
                    pct,
                    weight: a.weight,
                    contribution,
                });
                weight_sum += a.weight;
                weighted_sum += contribution;
            }
        }
    }

    let total = if weight_sum > 0.0 {
        Some(weighted_sum / weight_sum)
    } else {
        None
    };

    WeightedTotal {
        total,
        included,
        missing,
        excused,
        weight_sum,
    }
}

pub fn weight_sum_of(assessments: &[Assessment]) -> f64 {
    assessments
        .iter()
        .map(|a| if a.weight.is_finite() { a.weight } else { 0.0 })
        .sum()
}

pub fn attendance_summary(statuses: &[Option<AttendanceStatus>]) -> AttendanceSummary {
    let mut s = AttendanceSummary::default();
    for st in statuses {
        match st {
            Some(AttendanceStatus::Present) => s.present += 1,
            Some(AttendanceStatus::Late) => s.late += 1,
            Some(AttendanceStatus::AbsentExcused) => s.absent_excused += 1,
            Some(AttendanceStatus::AbsentUnexcused) => s.absent_unexcused += 1,
            Some(AttendanceStatus::Sick) => s.sick += 1,
            Some(AttendanceStatus::LeftEarly) => s.left_early += 1,
            Some(AttendanceStatus::Remote) => s.remote += 1,
            Some(AttendanceStatus::Other) => s.other += 1,
            Some(AttendanceStatus::Unknown(_)) | None => s.not_recorded += 1,
        }
    }
    s
}

pub fn attendance_rate(statuses: &[Option<AttendanceStatus>]) -> Option<f64> {
    let mut counted = 0usize;
    let mut ok = 0usize;
    for status in statuses.iter().flatten() {
        if !status.is_known() {
            continue;
        }
        counted += 1;
        if matches!(status, AttendanceStatus::Present | AttendanceStatus::Remote) {
            ok += 1;
        }
    }
    if counted == 0 {
        return None;
    }
    Some(((ok as f64 / counted as f64) * 1000.0).round() / 10.0)
}

pub fn template_stages(template_id: &str) -> Option<Vec<LessonStage>> {
    let raw: &[(&str, u32, &str)] = match template_id {
        "retrieval" => &[
            (
                "Retrieval starter",
                8,
                "Recall of prior objectives, no notes",
            ),
            ("Review and correct", 5, "Feedback on the starter"),
            ("New content", 12, "Input with worked examples"),
            ("Guided practice", 12, "Teacher circulates, checks"),
            ("Independent practice", 10, "Solo work"),
            ("Exit check", 3, "One question, all answer"),
        ],
        "worked_example" => &[
            ("Worked example", 10, "Model the thinking aloud"),
            ("Guided practice", 15, "Completion problems"),
            ("Independent practice", 15, "Fading support"),
            ("Exit check", 5, "Evidence of the objective"),
        ],
        "discussion" => &[
            ("Prediction", 5, "Commit before reveal"),
            ("Pair discussion", 10, "Argue from evidence"),
            ("Compare and error analysis", 15, "Contrast solutions"),
            ("Consolidation", 10, "Summarise the rule"),
        ],
        "task" => &[
            ("Task brief", 10, "Goal, roles, success criteria"),
            ("Team work", 25, "Teacher checks in per team"),
            ("Share and feedback", 10, "Two stars and a step"),
            ("Reflection", 5, "What changed in your thinking"),
        ],
        "spaced_review" => &[
            ("Cumulative quiz", 10, "Mix of older objectives"),
            ("Reteach weak spots", 15, "From quiz results"),
            ("Practice", 15, "Apply again"),
            ("Next steps", 5, "Schedule the next review"),
        ],
        _ => return None,
    };

    Some(
        raw.iter()
            .map(|(name, minutes, note)| LessonStage {
                name: (*name).to_string(),
                minutes: *minutes,
                note: (*note).to_string(),
            })
            .collect(),
    )
}

pub fn plan_total_minutes(stages: &[LessonStage]) -> u32 {
    stages.iter().map(|s| s.minutes).sum()
}

pub fn plan_warnings(
    stages: &[LessonStage],
    slot_minutes: Option<u32>,
    has_objective: bool,
) -> Vec<PlanWarning> {
    let mut warns = Vec::new();
    if !has_objective {
        warns.push(PlanWarning::NoObjective);
    }
    let total = plan_total_minutes(stages);
    if let Some(slot) = slot_minutes
        && slot > 0
        && total > slot
    {
        warns.push(PlanWarning::OverTime);
    }
    if total == 0 {
        warns.push(PlanWarning::NoStages);
    }
    warns
}

pub fn csv_escape(v: &str) -> String {
    if v.contains(['"', ',', '\n', '\r']) {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v.to_string()
    }
}

pub fn to_csv(headers: &[&str], rows: &[Vec<&str>]) -> String {
    let mut lines = Vec::with_capacity(rows.len() + 1);
    lines.push(
        headers
            .iter()
            .map(|h| csv_escape(h))
            .collect::<Vec<_>>()
            .join(","),
    );
    for row in rows {
        lines.push(
            row.iter()
                .map(|c| csv_escape(c))
                .collect::<Vec<_>>()
                .join(","),
        );
    }
    lines.join("\r\n")
}

pub fn today_iso_from_ymd(year: i32, month: u32, day: u32) -> String {
    format!("{year:04}-{month:02}-{day:02}")
}

/// Maps an ISO date (`YYYY-MM-DD`) to JS weekday index (`0 = Sunday` .. `6 = Saturday`).
pub fn weekday_index(iso: &str) -> Option<u8> {
    let mut parts = iso.split('-');
    let mut y: i32 = parts.next()?.parse().ok()?;
    let m: u32 = parts.next()?.parse().ok()?;
    let d: u32 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    // Sakamoto's algorithm: 0 = Sunday .. 6 = Saturday
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    if m < 3 {
        y -= 1;
    }
    let idx = (y + y / 4 - y / 100 + y / 400 + T[(m - 1) as usize] + d as i32).rem_euclid(7);
    u8::try_from(idx).ok()
}
