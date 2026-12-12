use std::future::Future;

use crate::shared::application::pagination::{CursorPage, CursorPageRequest};

use super::super::audit_query::{AuditCursor, AuditQuery, AuditRecord};

#[derive(Debug)]
pub struct AuditReadRepositoryError;

pub trait AuditReadRepository: Send {
    /// Lists matching records newest first, breaking timestamp ties by descending ID.
    /// If a cursor is supplied, continues strictly after that position.
    fn list(
        &mut self,
        query: AuditQuery,
        page: CursorPageRequest<AuditCursor>,
    ) -> impl Future<Output = Result<CursorPage<AuditRecord, AuditCursor>, AuditReadRepositoryError>>
    + Send;
}
