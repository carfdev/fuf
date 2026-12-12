use std::time::{Duration, SystemTime};

use fuf::audit::application::audit_query::AuditQuery;
use fuf::audit::application::repositories::{AuditReadRepository, AuditReadRepositoryError};
use fuf::audit::domain::AuditSubject;
use fuf::audit::infrastructure::implementations::PostgresAuditReadRepository;
use fuf::shared::application::pagination::CursorPageRequest;
use sqlx::{Connection, PgConnection};

use super::{connect_as, local_options};

const ACTOR_PREFIX: &str = "audit-read-repository-test-";
const OPERATION: &str = "correct_collection";
const REASON: &str = "  Incorrect allocation: Örebro.  ";

async fn connect() -> PgConnection {
    let options = local_options("FUF_MIGRATION_DATABASE_URL", "fuf_migrator");
    connect_as(&options, "fuf_migrator").await
}

async fn new_actor(connection: &mut PgConnection) -> String {
    sqlx::query_scalar("SELECT $1::text || gen_random_uuid()::text")
        .bind(ACTOR_PREFIX)
        .fetch_one(connection)
        .await
        .expect("generate an isolated test actor")
}

async fn insert_record(
    connection: &mut PgConnection,
    actor: &str,
    operation: &str,
    subject: (&str, &str),
    seconds: u32,
    reason: Option<&str>,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO public.audit_entries
            (actor, operation, subject_type, subject_id, recorded_at, correction_reason)
         VALUES ($1, $2, $3, $4, to_timestamp($5) + interval '123457 microseconds', $6)
         RETURNING id",
    )
    .bind(actor)
    .bind(operation)
    .bind(subject.0)
    .bind(subject.1)
    .bind(f64::from(seconds))
    .bind(reason)
    .fetch_one(connection)
    .await
    .expect("insert a synthetic audit record")
}

fn time(seconds: u32) -> SystemTime {
    SystemTime::UNIX_EPOCH
        + Duration::from_secs(u64::from(seconds))
        + Duration::from_micros(123_457)
}

fn actor_query(actor: &str) -> AuditQuery {
    AuditQuery {
        actor: Some(actor.into()),
        operation: None,
        subject: None,
        recorded_from: None,
        recorded_before: None,
    }
}

#[tokio::test]
async fn combines_filters_and_returns_the_stored_metadata_and_correction() {
    let mut connection = connect().await;
    let mut transaction = connection.begin().await.expect("begin test transaction");
    let actor = new_actor(&mut transaction).await;
    let other_actor = new_actor(&mut transaction).await;
    let subject = ("collection", "collection-42");
    let expected_id = insert_record(
        &mut transaction,
        &actor,
        OPERATION,
        subject,
        10,
        Some(REASON),
    )
    .await;

    for (actor, operation, subject, seconds) in [
        (other_actor.as_str(), OPERATION, subject, 15),
        (actor.as_str(), "inspect_collection", subject, 15),
        (actor.as_str(), OPERATION, ("invoice", subject.1), 15),
        (actor.as_str(), OPERATION, (subject.0, "collection-43"), 15),
        (actor.as_str(), OPERATION, subject, 9),
        (actor.as_str(), OPERATION, subject, 20),
    ] {
        insert_record(&mut transaction, actor, operation, subject, seconds, None).await;
    }

    let mut repository = PostgresAuditReadRepository::new(&mut transaction);
    let page = repository
        .list(
            AuditQuery {
                operation: Some(OPERATION.into()),
                subject: Some(AuditSubject::new(subject.0, subject.1).unwrap()),
                recorded_from: Some(time(10)),
                recorded_before: Some(time(20)),
                ..actor_query(&actor)
            },
            CursorPageRequest::new(10, None),
        )
        .await;
    transaction.rollback().await.expect("roll back test rows");

    let page = page.expect("list filtered audit records");
    let [record] = page.items.as_slice() else {
        panic!("expected only the record matching every filter");
    };
    assert_eq!(record.id, expected_id);
    assert_eq!(record.recorded_at, time(10));
    assert_eq!(record.entry.actor(), actor);
    assert_eq!(record.entry.operation(), OPERATION);
    assert_eq!(record.entry.correction_reason(), Some(REASON));
    let stored_subject = record
        .entry
        .subject()
        .expect("return the correction subject");
    assert_eq!(
        (stored_subject.subject_type(), stored_subject.subject_id()),
        subject
    );
    assert!(page.next_cursor.is_none());
}

#[tokio::test]
async fn continues_across_tied_timestamps_without_duplicates_or_a_spurious_cursor() {
    let mut connection = connect().await;
    let mut transaction = connection.begin().await.expect("begin test transaction");
    let actor = new_actor(&mut transaction).await;
    let subject = ("collection", "collection-42");
    let lower_tie = insert_record(&mut transaction, &actor, OPERATION, subject, 20, None).await;
    let newest = insert_record(&mut transaction, &actor, OPERATION, subject, 30, None).await;
    let higher_tie = insert_record(&mut transaction, &actor, OPERATION, subject, 20, None).await;
    let oldest = insert_record(&mut transaction, &actor, OPERATION, subject, 10, None).await;

    let mut repository = PostgresAuditReadRepository::new(&mut transaction);
    let first = repository
        .list(actor_query(&actor), CursorPageRequest::new(2, None))
        .await
        .expect("list the first page");
    let cursor = first.next_cursor.expect("return a continuation cursor");
    assert_eq!((cursor.recorded_at, cursor.id), (time(20), higher_tie));
    let second = repository
        .list(actor_query(&actor), CursorPageRequest::new(2, Some(cursor)))
        .await;
    transaction.rollback().await.expect("roll back test rows");

    let second = second.expect("list the second page");
    assert_eq!(
        first.items.iter().map(|row| row.id).collect::<Vec<_>>(),
        [newest, higher_tie]
    );
    assert_eq!(
        second.items.iter().map(|row| row.id).collect::<Vec<_>>(),
        [lower_tie, oldest]
    );
    assert!(second.next_cursor.is_none());
}

#[tokio::test]
async fn returns_an_empty_page_when_no_records_match() {
    let mut connection = connect().await;
    let actor = new_actor(&mut connection).await;
    let mut repository = PostgresAuditReadRepository::new(&mut connection);

    let page = repository
        .list(actor_query(&actor), CursorPageRequest::new(2, None))
        .await
        .expect("list no matching records");

    assert!(page.items.is_empty());
    assert!(page.next_cursor.is_none());
}

#[tokio::test]
async fn returns_the_application_error_when_postgres_rejects_the_query() {
    let mut connection = connect().await;
    let actor = new_actor(&mut connection).await;
    let mut transaction = connection.begin().await.expect("begin test transaction");
    assert!(
        sqlx::query("SELECT 1 / 0")
            .execute(&mut *transaction)
            .await
            .is_err()
    );

    let mut repository = PostgresAuditReadRepository::new(&mut transaction);
    let result = repository
        .list(actor_query(&actor), CursorPageRequest::new(2, None))
        .await;
    transaction
        .rollback()
        .await
        .expect("roll back test transaction");

    assert!(matches!(result, Err(AuditReadRepositoryError)));
}
