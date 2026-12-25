use crate::model::{
    AttendanceHistoryEntry, AttendanceRow, AttendanceStatus, CoreError, SessionId, StudentId,
};
use crate::parity::weekday_index;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermWindow {
    pub start_iso: String,
    pub end_iso: String,
    pub holidays: Vec<String>,
}

/// Validates an ISO date (`YYYY-MM-DD`) against optional term bounds and holiday list.
pub fn validate_session_date(iso: &str, window: Option<&TermWindow>) -> Result<(), CoreError> {
    if iso.len() != 10 || weekday_index(iso).is_none() {
        return Err(CoreError::InvalidDate(iso.to_string()));
    }
    if let Some(w) = window {
        if w.holidays.iter().any(|h| h == iso) {
            return Err(CoreError::HolidayBlocked(iso.to_string()));
        }
        if iso < w.start_iso.as_str() || iso > w.end_iso.as_str() {
            return Err(CoreError::DateOutOfRange {
                date: iso.to_string(),
                start: w.start_iso.clone(),
                end: w.end_iso.clone(),
            });
        }
    }
    Ok(())
}

/// Idempotent composite-key upsert by `(session_id, student_id)` with who/what/when history.
/// Never auto-marks untouched rows as absent; returns `true` if the row changed.
pub fn upsert_attendance(
    rows: &mut Vec<AttendanceRow>,
    session_id: &SessionId,
    student_id: &StudentId,
    new_status: Option<AttendanceStatus>,
    note: Option<&str>,
    actor: &str,
    timestamp_iso: &str,
) -> bool {
    if let Some(existing) = rows
        .iter_mut()
        .find(|r| &r.session_id == session_id && &r.student_id == student_id)
    {
        let status_changed = existing.status != new_status;
        let note_changed = note.is_some_and(|n| existing.note != n);
        if status_changed && existing.status.is_some() {
            existing.history.push(AttendanceHistoryEntry {
                from: existing.status.clone(),
                to: new_status.clone(),
                actor: actor.to_string(),
                at: timestamp_iso.to_string(),
            });
        }
        existing.status = new_status;
        if let Some(n) = note {
            existing.note = n.to_string();
        }
        if status_changed || note_changed {
            existing.updated_at = timestamp_iso.to_string();
        }
        return status_changed || note_changed;
    }

    rows.push(AttendanceRow {
        id: format!("att_{}_{}", session_id.as_str(), student_id.as_str()),
        session_id: session_id.clone(),
        student_id: student_id.clone(),
        status: new_status,
        note: note.unwrap_or_default().to_string(),
        history: Vec::new(),
        updated_at: timestamp_iso.to_string(),
        extra: BTreeMap::new(),
    });
    true
}
