use crate::model::{CoreError, Settings, StudentId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Behaviour points and 20-star tracker, strictly gated by `Settings.behaviour_points_enabled`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BehaviourTracker {
    pub points: BTreeMap<StudentId, i32>,
    pub stars: BTreeMap<StudentId, u8>,
    pub milestones_claimed: BTreeMap<StudentId, u32>,
}

impl BehaviourTracker {
    pub fn add_points(
        &mut self,
        settings: &Settings,
        student_id: &StudentId,
        delta: i32,
    ) -> Result<i32, CoreError> {
        if !settings.behaviour_points_enabled {
            return Err(CoreError::BehaviourPointsDisabled);
        }
        let entry = self.points.entry(student_id.clone()).or_insert(0);
        *entry = entry.saturating_add(delta);
        Ok(*entry)
    }

    /// Adds a star toward the 20-star milestone; reaching 20 increments claims and resets stars to 0.
    pub fn add_star(
        &mut self,
        settings: &Settings,
        student_id: &StudentId,
    ) -> Result<(u8, bool), CoreError> {
        if !settings.behaviour_points_enabled {
            return Err(CoreError::BehaviourPointsDisabled);
        }
        let s = self.stars.entry(student_id.clone()).or_insert(0);
        *s = s.saturating_add(1);
        if *s >= 20 {
            *s = 0;
            *self
                .milestones_claimed
                .entry(student_id.clone())
                .or_insert(0) += 1;
            return Ok((0, true));
        }
        Ok((*s, false))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoneyCollectionRow {
    pub student_id: StudentId,
    pub student_name: String,
    pub target_baht: u32,
    pub paid_baht: u32,
}

impl MoneyCollectionRow {
    pub fn outstanding_baht(&self) -> u32 {
        self.target_baht.saturating_sub(self.paid_baht)
    }

    pub fn is_paid(&self) -> bool {
        self.paid_baht >= self.target_baht
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoneySummary {
    pub collected_baht: u32,
    pub target_total_baht: u32,
    pub outstanding_baht: u32,
    pub paid_count: usize,
    pub unpaid_count: usize,
}

pub fn summarize_money_collection(rows: &[MoneyCollectionRow]) -> MoneySummary {
    let mut collected = 0u32;
    let mut target = 0u32;
    let mut paid_count = 0usize;
    let mut unpaid_count = 0usize;
    for r in rows {
        collected = collected.saturating_add(r.paid_baht);
        target = target.saturating_add(r.target_baht);
        if r.is_paid() {
            paid_count += 1;
        } else {
            unpaid_count += 1;
        }
    }
    MoneySummary {
        collected_baht: collected,
        target_total_baht: target,
        outstanding_baht: target.saturating_sub(collected),
        paid_count,
        unpaid_count,
    }
}

pub fn format_money_receipt(title: &str, date_iso: &str, row: &MoneyCollectionRow) -> String {
    let status = if row.is_paid() {
        "จ่ายแล้ว"
    } else {
        "ค้างชำระ"
    };
    format!(
        "ใบรับเงินห้องเรียน: {title}\nวันที่: {date_iso}\nนักเรียน: {}\nยอดที่ต้องชำระ: {} บาท\nชำระแล้ว: {} บาท\nคงค้าง: {} บาท\nสถานะ: {status}",
        row.student_name,
        row.target_baht,
        row.paid_baht,
        row.outstanding_baht(),
    )
}
