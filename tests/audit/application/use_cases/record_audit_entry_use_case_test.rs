use std::future::{Future, poll_fn};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use fuf::audit::application::repositories::{AuditRepository, AuditRepositoryError};
use fuf::audit::application::use_cases::RecordAuditEntryUseCase;
use fuf::audit::domain::{AuditEntry, AuditSubject};

#[derive(Default)]
struct AuditRepositorySpy {
    append_attempts: Vec<AuditEntry>,
    fail_append: bool,
    yield_once: bool,
}

impl AuditRepository for AuditRepositorySpy {
    async fn append(&mut self, entry: AuditEntry) -> Result<(), AuditRepositoryError> {
        self.append_attempts.push(entry);
        poll_fn(|context| {
            if std::mem::take(&mut self.yield_once) {
                context.waker().wake_by_ref();
                Poll::Pending
            } else {
                Poll::Ready(())
            }
        })
        .await;
        if self.fail_append {
            Err(AuditRepositoryError)
        } else {
            Ok(())
        }
    }
}

impl AuditRepositorySpy {
    fn assert_single_append(&self, actor: &str, operation: &str, reason: Option<&str>) {
        assert_eq!(self.append_attempts.len(), 1, "expected one append attempt");
        let entry = &self.append_attempts[0];
        assert_eq!(entry.actor(), actor);
        assert_eq!(entry.operation(), operation);
        assert_eq!(entry.correction_reason(), reason);
    }
}

fn complete_ready<F: Future + Send>(future: F) -> F::Output {
    let Poll::Ready(output) = pin!(future).poll(&mut Context::from_waker(Waker::noop())) else {
        panic!("expected the repository operation to be ready");
    };
    output
}

#[test]
fn appends_an_ordinary_entry_once_without_changing_its_data() {
    let mut repository = AuditRepositorySpy::default();
    let entry = AuditEntry::record("operator-1", "approve_expense").unwrap();

    let result = complete_ready(RecordAuditEntryUseCase::new(&mut repository).execute(entry));

    assert!(matches!(result, Ok(())));
    repository.assert_single_append("operator-1", "approve_expense", None);
}

#[test]
fn appends_a_correction_once_and_preserves_its_actor_reason_and_subject() {
    let mut repository = AuditRepositorySpy::default();
    let subject = AuditSubject::new("expense", "exp-42").unwrap();
    let entry =
        AuditEntry::record_correction("admin-2", "approve_expense", "Wrong receipt", subject)
            .unwrap();

    let result = complete_ready(RecordAuditEntryUseCase::new(&mut repository).execute(entry));

    assert!(matches!(result, Ok(())));
    repository.assert_single_append("admin-2", "approve_expense", Some("Wrong receipt"));
    let subject = repository.append_attempts[0].subject().unwrap();
    assert_eq!(subject.subject_type(), "expense");
    assert_eq!(subject.subject_id(), "exp-42");
}

#[test]
fn propagates_repository_failure_without_retrying() {
    let mut repository = AuditRepositorySpy {
        fail_append: true,
        ..AuditRepositorySpy::default()
    };
    let entry = AuditEntry::record("operator-1", "approve_expense").unwrap();

    let result = complete_ready(RecordAuditEntryUseCase::new(&mut repository).execute(entry));

    assert!(matches!(result, Err(AuditRepositoryError)));
    repository.assert_single_append("operator-1", "approve_expense", None);
}

#[test]
fn waits_for_a_pending_append_without_starting_another_attempt() {
    let mut repository = AuditRepositorySpy {
        yield_once: true,
        ..AuditRepositorySpy::default()
    };
    let entry = AuditEntry::record("operator-1", "approve_expense").unwrap();

    {
        let mut use_case = RecordAuditEntryUseCase::new(&mut repository);
        let mut future = pin!(use_case.execute(entry));
        let mut context = Context::from_waker(Waker::noop());

        assert!(future.as_mut().poll(&mut context).is_pending());
        assert!(matches!(
            future.as_mut().poll(&mut context),
            Poll::Ready(Ok(()))
        ));
    }

    repository.assert_single_append("operator-1", "approve_expense", None);
}
