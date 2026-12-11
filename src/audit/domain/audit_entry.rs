use super::audit_entry_error::AuditEntryError;
use super::audit_subject::AuditSubject;

#[derive(Debug)]
pub struct AuditEntry {
    actor: String,
    operation: String,
    correction_reason: Option<String>,
    subject: Option<AuditSubject>,
}

impl AuditEntry {
    pub fn record(actor: &str, operation: &str) -> Result<Self, AuditEntryError> {
        Self::new(actor, operation, None, None)
    }

    pub fn record_for_subject(
        actor: &str,
        operation: &str,
        subject: AuditSubject,
    ) -> Result<Self, AuditEntryError> {
        Self::new(actor, operation, None, Some(subject))
    }

    pub fn record_correction(
        actor: &str,
        operation: &str,
        reason: &str,
        subject: AuditSubject,
    ) -> Result<Self, AuditEntryError> {
        Self::new(actor, operation, Some(reason), Some(subject))
    }

    pub fn actor(&self) -> &str {
        &self.actor
    }

    pub fn operation(&self) -> &str {
        &self.operation
    }

    pub fn correction_reason(&self) -> Option<&str> {
        self.correction_reason.as_deref()
    }

    pub fn subject(&self) -> Option<&AuditSubject> {
        self.subject.as_ref()
    }

    fn new(
        actor: &str,
        operation: &str,
        correction_reason: Option<&str>,
        subject: Option<AuditSubject>,
    ) -> Result<Self, AuditEntryError> {
        if actor.trim().is_empty() {
            return Err(AuditEntryError::BlankActor);
        }
        if operation.trim().is_empty() {
            return Err(AuditEntryError::BlankOperation);
        }
        if correction_reason.is_some_and(|reason| reason.trim().is_empty()) {
            return Err(AuditEntryError::BlankCorrectionReason);
        }

        Ok(Self {
            actor: actor.to_owned(),
            operation: operation.to_owned(),
            correction_reason: correction_reason.map(str::to_owned),
            subject,
        })
    }
}
