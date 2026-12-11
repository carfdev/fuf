use crate::audit::domain::{AuditEntry, AuditEntryError, AuditSubject};

use super::audit_entry_row::AuditEntryRow;

pub struct AuditEntryMapper;

impl AuditEntryMapper {
    pub fn to_row(entry: &AuditEntry) -> AuditEntryRow {
        let subject = entry.subject();
        AuditEntryRow {
            actor: entry.actor().to_owned(),
            operation: entry.operation().to_owned(),
            correction_reason: entry.correction_reason().map(str::to_owned),
            subject_type: subject.map(|subject| subject.subject_type().to_owned()),
            subject_id: subject.map(|subject| subject.subject_id().to_owned()),
        }
    }

    pub fn from_row(row: AuditEntryRow) -> Result<AuditEntry, AuditEntryError> {
        let subject = match (row.subject_type.as_deref(), row.subject_id.as_deref()) {
            (Some(subject_type), Some(subject_id)) => {
                Some(AuditSubject::new(subject_type, subject_id)?)
            }
            (None, None) => None,
            _ => return Err(AuditEntryError::IncompleteSubject),
        };

        match (row.correction_reason.as_deref(), subject) {
            (Some(reason), Some(subject)) => {
                AuditEntry::record_correction(&row.actor, &row.operation, reason, subject)
            }
            (Some(_), None) => Err(AuditEntryError::MissingCorrectionSubject),
            (None, Some(subject)) => {
                AuditEntry::record_for_subject(&row.actor, &row.operation, subject)
            }
            (None, None) => AuditEntry::record(&row.actor, &row.operation),
        }
    }
}
