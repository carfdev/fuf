use sqlx::PgConnection;

use crate::audit::application::repositories::{AuditRepository, AuditRepositoryError};
use crate::audit::domain::AuditEntry;

use super::super::mappers::AuditEntryMapper;

pub struct PostgresAuditRepository<'a> {
    connection: &'a mut PgConnection,
}

impl<'a> PostgresAuditRepository<'a> {
    pub fn new(connection: &'a mut PgConnection) -> Self {
        Self { connection }
    }
}

impl AuditRepository for PostgresAuditRepository<'_> {
    async fn append(&mut self, entry: AuditEntry) -> Result<(), AuditRepositoryError> {
        let row = AuditEntryMapper::to_row(&entry);

        sqlx::query(
            "INSERT INTO public.audit_entries
                (actor, operation, correction_reason, subject_type, subject_id)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(row.actor)
        .bind(row.operation)
        .bind(row.correction_reason)
        .bind(row.subject_type)
        .bind(row.subject_id)
        .execute(&mut *self.connection)
        .await
        .map_err(|_| AuditRepositoryError)?;

        Ok(())
    }
}
