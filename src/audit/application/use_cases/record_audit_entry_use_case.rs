use crate::audit::domain::AuditEntry;

use super::super::repositories::{AuditRepository, AuditRepositoryError};

pub struct RecordAuditEntryUseCase<'a, R: AuditRepository> {
    repository: &'a mut R,
}

impl<'a, R: AuditRepository> RecordAuditEntryUseCase<'a, R> {
    pub fn new(repository: &'a mut R) -> Self {
        Self { repository }
    }

    pub async fn execute(&mut self, entry: AuditEntry) -> Result<(), AuditRepositoryError> {
        self.repository.append(entry).await
    }
}
