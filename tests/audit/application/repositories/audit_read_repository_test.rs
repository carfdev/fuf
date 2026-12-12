use std::future::{Future, pending};

use fuf::audit::application::audit_query::{AuditCursor, AuditQuery, AuditRecord};
use fuf::audit::application::repositories::{AuditReadRepository, AuditReadRepositoryError};
use fuf::shared::application::pagination::{CursorPage, CursorPageRequest};

struct ReadOnlyProbe;

impl AuditReadRepository for ReadOnlyProbe {
    async fn list(
        &mut self,
        _query: AuditQuery,
        _page: CursorPageRequest<AuditCursor>,
    ) -> Result<CursorPage<AuditRecord, AuditCursor>, AuditReadRepositoryError> {
        pending().await
    }
}

#[test]
fn list_accepts_a_query_and_typed_cursor_request_and_returns_a_send_future() {
    fn list<R: AuditReadRepository>(
        repository: &mut R,
        query: AuditQuery,
        page: CursorPageRequest<AuditCursor>,
    ) -> impl Future<Output = Result<CursorPage<AuditRecord, AuditCursor>, AuditReadRepositoryError>>
    + Send
    + '_ {
        repository.list(query, page)
    }

    let _ = list::<ReadOnlyProbe>;
}

trait ForbiddenWriteOperations {
    fn append() {}
    fn update() {}
    fn delete() {}
}

impl<T: AuditReadRepository + ?Sized> ForbiddenWriteOperations for T {}

#[test]
fn read_repository_does_not_expose_append_update_or_delete() {
    // Each name must resolve only to its sentinel, never to the read port.
    fn check<R: AuditReadRepository + ForbiddenWriteOperations + ?Sized>() {
        let _: fn() = R::append;
        let _: fn() = R::update;
        let _: fn() = R::delete;
    }

    check::<ReadOnlyProbe>();
}
