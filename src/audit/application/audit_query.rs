use std::time::SystemTime;

use super::super::domain::{AuditEntry, AuditSubject};

/// Optional filters for listing recorded audit entries.
pub struct AuditQuery {
    pub actor: Option<String>,
    pub operation: Option<String>,
    pub subject: Option<AuditSubject>,
    /// Inclusive lower bound on the recorded timestamp.
    pub recorded_from: Option<SystemTime>,
    /// Exclusive upper bound on the recorded timestamp.
    pub recorded_before: Option<SystemTime>,
}

/// The timestamp and ID of the last record returned on a page.
pub struct AuditCursor {
    pub recorded_at: SystemTime,
    pub id: i64,
}

/// An audit entry with its stored identity and timestamp.
pub struct AuditRecord {
    pub id: i64,
    pub recorded_at: SystemTime,
    pub entry: AuditEntry,
}
