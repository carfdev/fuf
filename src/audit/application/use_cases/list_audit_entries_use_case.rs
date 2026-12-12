use std::num::NonZeroUsize;

use crate::shared::application::pagination::{CursorPage, CursorPageRequest};

use super::super::audit_query::{AuditCursor, AuditQuery, AuditRecord};
use super::super::repositories::{AuditReadRepository, AuditReadRepositoryError};

#[derive(Debug)]
pub enum ListAuditEntriesError {
    InvalidPageLimit,
    InvalidDateRange,
    Repository(AuditReadRepositoryError),
}

pub struct ListAuditEntriesUseCase<'a, R: AuditReadRepository> {
    repository: &'a mut R,
    max_limit: NonZeroUsize,
}

impl<'a, R: AuditReadRepository> ListAuditEntriesUseCase<'a, R> {
    pub fn new(repository: &'a mut R, max_limit: NonZeroUsize) -> Self {
        Self {
            repository,
            max_limit,
        }
    }

    pub async fn execute(
        &mut self,
        query: AuditQuery,
        page: CursorPageRequest<AuditCursor>,
    ) -> Result<CursorPage<AuditRecord, AuditCursor>, ListAuditEntriesError> {
        if !(1..=self.max_limit.get()).contains(&page.limit()) {
            return Err(ListAuditEntriesError::InvalidPageLimit);
        }

        if let (Some(from), Some(before)) = (query.recorded_from, query.recorded_before)
            && from > before
        {
            return Err(ListAuditEntriesError::InvalidDateRange);
        }

        self.repository
            .list(query, page)
            .await
            .map_err(ListAuditEntriesError::Repository)
    }
}
