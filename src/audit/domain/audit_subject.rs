use super::audit_entry_error::AuditEntryError;

#[derive(Debug)]
pub struct AuditSubject {
    subject_type: String,
    subject_id: String,
}

impl AuditSubject {
    pub fn new(subject_type: &str, subject_id: &str) -> Result<Self, AuditEntryError> {
        if subject_type.trim().is_empty() {
            return Err(AuditEntryError::BlankSubjectType);
        }
        if subject_id.trim().is_empty() {
            return Err(AuditEntryError::BlankSubjectId);
        }

        Ok(Self {
            subject_type: subject_type.to_owned(),
            subject_id: subject_id.to_owned(),
        })
    }

    pub fn subject_type(&self) -> &str {
        &self.subject_type
    }

    pub fn subject_id(&self) -> &str {
        &self.subject_id
    }
}
