use std::future::Future;

use fuf::audit::application::repositories::{AuditRepository, AuditRepositoryError};
use fuf::audit::domain::AuditEntry;

struct AppendOnlyProbe;

impl AuditRepository for AppendOnlyProbe {
    async fn append(&mut self, _entry: AuditEntry) -> Result<(), AuditRepositoryError> {
        Ok(())
    }
}

#[test]
fn append_accepts_an_owned_entry_and_returns_a_send_future() {
    fn append<R: AuditRepository>(
        repository: &mut R,
        entry: AuditEntry,
    ) -> impl Future<Output = Result<(), AuditRepositoryError>> + Send + '_ {
        repository.append(entry)
    }

    let mut repository = AppendOnlyProbe;
    let entry = AuditEntry::record("operator-1", "approve_expense").unwrap();
    drop(append(&mut repository, entry));
}

trait ForbiddenOperations {
    fn update() {}
    fn delete() {}
}

impl<T: AuditRepository + ?Sized> ForbiddenOperations for T {}

#[test]
fn repository_does_not_expose_update_or_delete() {
    // Both names must resolve only to the sentinels. An identically named
    // item on AuditRepository makes the lookup ambiguous at compile time.
    fn check<R: AuditRepository + ForbiddenOperations + ?Sized>() {
        let _: fn() = R::update;
        let _: fn() = R::delete;
    }

    check::<AppendOnlyProbe>();
}
