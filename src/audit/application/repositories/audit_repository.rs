use std::future::Future;

use crate::audit::domain::AuditEntry;

#[derive(Debug)]
pub struct AuditRepositoryError;

pub trait AuditRepository: Send {
    /// Appends a new entry without modifying or removing existing entries.
    fn append(
        &mut self,
        entry: AuditEntry,
    ) -> impl Future<Output = Result<(), AuditRepositoryError>> + Send;
}
