use std::future::Future;
use std::num::NonZeroUsize;
use std::pin::pin;
use std::task::{Context, Poll, Waker};
use std::time::{Duration, SystemTime};

use fuf::audit::application::audit_query::{AuditCursor, AuditQuery, AuditRecord};
use fuf::audit::application::repositories::{AuditReadRepository, AuditReadRepositoryError};
use fuf::audit::application::use_cases::{ListAuditEntriesError, ListAuditEntriesUseCase};
use fuf::audit::domain::{AuditEntry, AuditSubject};
use fuf::shared::application::pagination::{CursorPage, CursorPageRequest};

const MAX_LIMIT: NonZeroUsize = NonZeroUsize::new(1).unwrap();
type AuditPage = CursorPage<AuditRecord, AuditCursor>;

#[derive(Default)]
struct ReadRepositorySpy {
    calls: Vec<(AuditQuery, CursorPageRequest<AuditCursor>)>,
    reply: Option<Result<AuditPage, AuditReadRepositoryError>>,
}

impl AuditReadRepository for ReadRepositorySpy {
    async fn list(
        &mut self,
        query: AuditQuery,
        page: CursorPageRequest<AuditCursor>,
    ) -> Result<AuditPage, AuditReadRepositoryError> {
        self.calls.push((query, page));
        self.reply.take().expect("unexpected repository call")
    }
}

fn execute(
    repository: &mut ReadRepositorySpy,
    query: AuditQuery,
    page: CursorPageRequest<AuditCursor>,
) -> Result<AuditPage, ListAuditEntriesError> {
    let mut use_case = ListAuditEntriesUseCase::new(repository, MAX_LIMIT);
    let Poll::Ready(result) =
        pin!(use_case.execute(query, page)).poll(&mut Context::from_waker(Waker::noop()))
    else {
        panic!("the repository spy should complete immediately");
    };
    result
}

fn no_filters() -> AuditQuery {
    AuditQuery {
        actor: None,
        operation: None,
        subject: None,
        recorded_from: None,
        recorded_before: None,
    }
}

fn time(seconds: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(seconds)
}

#[test]
fn forwards_the_filters_and_cursor_once_and_returns_the_repository_page() {
    let record = AuditRecord {
        id: 8,
        recorded_at: time(20),
        entry: AuditEntry::record_correction(
            "admin-1",
            "correct_collection",
            "Wrong allocation",
            AuditSubject::new("collection", "collection-1").unwrap(),
        )
        .unwrap(),
    };
    let mut repository = ReadRepositorySpy {
        reply: Some(Ok(CursorPage {
            items: vec![record],
            next_cursor: Some(AuditCursor {
                recorded_at: time(20),
                id: 8,
            }),
        })),
        ..ReadRepositorySpy::default()
    };
    let query = AuditQuery {
        actor: Some("admin-1".into()),
        operation: Some("correct_collection".into()),
        subject: Some(AuditSubject::new("collection", "collection-1").unwrap()),
        recorded_from: Some(time(10)),
        recorded_before: Some(time(30)),
    };
    let page = CursorPageRequest::new(
        MAX_LIMIT.get(),
        Some(AuditCursor {
            recorded_at: time(25),
            id: 9,
        }),
    );

    let result = execute(&mut repository, query, page).unwrap();

    let [(query, page)] = repository.calls.as_slice() else {
        panic!("expected one repository call");
    };
    assert_eq!(query.actor.as_deref(), Some("admin-1"));
    assert_eq!(query.operation.as_deref(), Some("correct_collection"));
    let subject = query.subject.as_ref().unwrap();
    assert_eq!(subject.subject_type(), "collection");
    assert_eq!(subject.subject_id(), "collection-1");
    assert_eq!(query.recorded_from, Some(time(10)));
    assert_eq!(query.recorded_before, Some(time(30)));
    assert_eq!(page.limit(), MAX_LIMIT.get());
    let cursor = page.cursor().unwrap();
    assert_eq!((cursor.recorded_at, cursor.id), (time(25), 9));

    let [record] = result.items.as_slice() else {
        panic!("expected one audit record");
    };
    assert_eq!((record.recorded_at, record.id), (time(20), 8));
    assert_eq!(record.entry.actor(), "admin-1");
    assert_eq!(record.entry.operation(), "correct_collection");
    assert_eq!(record.entry.correction_reason(), Some("Wrong allocation"));
    let subject = record.entry.subject().unwrap();
    assert_eq!(subject.subject_type(), "collection");
    assert_eq!(subject.subject_id(), "collection-1");
    let cursor = result.next_cursor.unwrap();
    assert_eq!((cursor.recorded_at, cursor.id), (time(20), 8));
}

#[test]
fn returns_an_empty_page_as_a_success() {
    let mut repository = ReadRepositorySpy {
        reply: Some(Ok(CursorPage {
            items: vec![],
            next_cursor: None,
        })),
        ..ReadRepositorySpy::default()
    };

    let result = execute(
        &mut repository,
        no_filters(),
        CursorPageRequest::new(1, None),
    )
    .unwrap();

    assert!(result.items.is_empty());
    assert!(result.next_cursor.is_none());
    assert_eq!(repository.calls.len(), 1);
}

#[test]
fn rejects_zero_or_above_maximum_limits_before_calling_the_repository() {
    for limit in [0, MAX_LIMIT.get() + 1] {
        let mut repository = ReadRepositorySpy::default();

        let result = execute(
            &mut repository,
            no_filters(),
            CursorPageRequest::new(limit, None),
        );

        assert!(matches!(
            result,
            Err(ListAuditEntriesError::InvalidPageLimit)
        ));
        assert!(repository.calls.is_empty());
    }
}

#[test]
fn rejects_an_inverted_date_range_before_calling_the_repository() {
    let mut repository = ReadRepositorySpy::default();
    let query = AuditQuery {
        recorded_from: Some(time(30)),
        recorded_before: Some(time(10)),
        ..no_filters()
    };

    let result = execute(&mut repository, query, CursorPageRequest::new(1, None));

    assert!(matches!(
        result,
        Err(ListAuditEntriesError::InvalidDateRange)
    ));
    assert!(repository.calls.is_empty());
}

#[test]
fn returns_repository_failure_without_retrying() {
    let mut repository = ReadRepositorySpy {
        reply: Some(Err(AuditReadRepositoryError)),
        ..ReadRepositorySpy::default()
    };

    let result = execute(
        &mut repository,
        no_filters(),
        CursorPageRequest::new(1, None),
    );

    assert!(matches!(
        result,
        Err(ListAuditEntriesError::Repository(AuditReadRepositoryError))
    ));
    assert_eq!(repository.calls.len(), 1);
}
