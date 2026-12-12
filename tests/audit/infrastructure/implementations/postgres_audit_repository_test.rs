use std::env;

use fuf::audit::application::repositories::{AuditRepository, AuditRepositoryError};
use fuf::audit::domain::{AuditEntry, AuditSubject};
use fuf::audit::infrastructure::implementations::PostgresAuditRepository;
use sqlx::postgres::{PgConnectOptions, PgSslMode};
use sqlx::{Connection, PgConnection};

#[path = "postgres_audit_read_repository_tests.rs"]
mod read;

const DATABASE: &str = "fuf_audit_permissions_test";
const ACTOR_PREFIX: &str = "audit-repository-test-";

type StoredEntry = (String, Option<String>, Option<String>, Option<String>, bool);

struct Fixture {
    writer: PgConnection,
    observer: PgConnection,
    actor: String,
}

impl Fixture {
    async fn connect() -> Self {
        let writer = local_options("FUF_AUDIT_DATABASE_URL", "fuf_audit_writer");
        let observer = local_options("FUF_MIGRATION_DATABASE_URL", "fuf_migrator");
        assert_eq!(writer.get_port(), observer.get_port());

        let mut writer = connect_as(&writer, "fuf_audit_writer").await;
        let metadata_is_server_owned: bool = sqlx::query_scalar(
            "SELECT NOT has_column_privilege(current_user, 'public.audit_entries', 'id', 'INSERT')
                AND NOT has_column_privilege(current_user, 'public.audit_entries', 'recorded_at', 'INSERT')",
        )
        .fetch_one(&mut writer)
        .await
        .expect("verify that the writer cannot supply generated metadata");
        assert!(
            metadata_is_server_owned,
            "writer can supply generated metadata"
        );
        let mut observer = connect_as(&observer, "fuf_migrator").await;
        let actor = sqlx::query_scalar("SELECT $1::text || gen_random_uuid()::text")
            .bind(ACTOR_PREFIX)
            .fetch_one(&mut observer)
            .await
            .expect("generate an isolated test actor");

        Self {
            writer,
            observer,
            actor,
        }
    }

    async fn read_and_remove_test_rows(&mut self) -> Vec<StoredEntry> {
        let rows = sqlx::query_as(
            "SELECT operation, correction_reason, subject_type, subject_id,
                id > 0 AND recorded_at IS NOT NULL
             FROM public.audit_entries WHERE actor = $1",
        )
        .bind(&self.actor)
        .fetch_all(&mut self.observer)
        .await;

        assert!(self.actor.starts_with(ACTOR_PREFIX));
        sqlx::query("DELETE FROM public.audit_entries WHERE actor = $1")
            .bind(&self.actor)
            .execute(&mut self.observer)
            .await
            .expect("remove only rows for this test actor");

        rows.expect("read back this test actor's rows")
    }
}

fn local_options(variable: &str, user: &str) -> PgConnectOptions {
    let url = env::var(variable).unwrap_or_else(|_| panic!("missing {variable}"));
    let options: PgConnectOptions = url.parse().unwrap_or_else(|_| panic!("invalid {variable}"));
    assert!(
        options.get_socket().is_none()
            && options.get_host() == "127.0.0.1"
            && options.get_database() == Some(DATABASE)
            && options.get_username() == user,
        "{variable} must target the dedicated loopback test database with the expected role"
    );
    options.ssl_mode(PgSslMode::Disable)
}

async fn connect_as(options: &PgConnectOptions, user: &str) -> PgConnection {
    let mut connection = PgConnection::connect_with(options)
        .await
        .unwrap_or_else(|_| panic!("could not connect to the local test database as {user}"));
    let expected_identity: bool = sqlx::query_scalar(
        "SELECT current_database()::text = $1 AND current_user::text = $2 AND session_user::text = $2",
    )
    .bind(DATABASE)
    .bind(user)
    .fetch_one(&mut connection)
    .await
    .expect("verify the test database and session role");
    assert!(expected_identity, "unexpected database or session role");
    connection
}

#[tokio::test]
async fn appends_one_ordinary_entry_with_database_generated_metadata() {
    let mut fixture = Fixture::connect().await;
    let entry = AuditEntry::record(&fixture.actor, "approve_expense").unwrap();

    let mut repository = PostgresAuditRepository::new(&mut fixture.writer);
    let result = AuditRepository::append(&mut repository, entry).await;
    let rows = fixture.read_and_remove_test_rows().await;

    assert!(matches!(result, Ok(())));
    assert_eq!(
        rows,
        vec![("approve_expense".into(), None, None, None, true)]
    );
}

#[tokio::test]
async fn appends_one_correction_without_changing_its_reason_or_subject() {
    let mut fixture = Fixture::connect().await;
    let subject = AuditSubject::new("expense", "exp-42").unwrap();
    let reason = "  Incorrect receipt: kvitto från Örebro.  ";
    let entry =
        AuditEntry::record_correction(&fixture.actor, "correct_expense", reason, subject).unwrap();

    let mut repository = PostgresAuditRepository::new(&mut fixture.writer);
    let result = AuditRepository::append(&mut repository, entry).await;
    let rows = fixture.read_and_remove_test_rows().await;

    assert!(matches!(result, Ok(())));
    assert_eq!(
        rows,
        vec![(
            "correct_expense".into(),
            Some(reason.into()),
            Some("expense".into()),
            Some("exp-42".into()),
            true,
        )]
    );
}

#[tokio::test]
async fn returns_the_application_error_when_postgres_rejects_the_insert() {
    let mut fixture = Fixture::connect().await;
    let entry = AuditEntry::record(&fixture.actor, "approve_expense").unwrap();
    let mut transaction = fixture
        .writer
        .begin()
        .await
        .expect("begin test transaction");
    sqlx::query("SET TRANSACTION READ ONLY")
        .execute(&mut *transaction)
        .await
        .expect("force PostgreSQL to reject writes");

    let mut repository = PostgresAuditRepository::new(&mut *transaction);
    let result = AuditRepository::append(&mut repository, entry).await;
    transaction
        .rollback()
        .await
        .expect("roll back test transaction");
    let rows = fixture.read_and_remove_test_rows().await;

    assert!(matches!(result, Err(AuditRepositoryError)));
    assert!(rows.is_empty());
}
