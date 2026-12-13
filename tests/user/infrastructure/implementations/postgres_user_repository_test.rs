use std::env;

use fuf::user::application::repositories::{UserRepository, UserRepositoryError};
use fuf::user::application::use_cases::{CreateUserUseCase, FindUserByIdUseCase};
use fuf::user::domain::{User, UserId, UserStatus};
use fuf::user::infrastructure::implementations::PostgresUserRepository;
use sqlx::postgres::{PgConnectOptions, PgSslMode};
use sqlx::{Connection, PgConnection};

const DATABASE: &str = "fuf_user_repository_test";
const ROLE: &str = "fuf_user_repository_test";
const DATABASE_URL: &str = "FUF_USER_TEST_DATABASE_URL";
const FIRST_ID: &str = "3b241101-e2bb-4255-8caf-4136c566a962";
const SECOND_ID: &str = "3b241101-e2bb-4255-8caf-4136c566a963";
// Published Skatteverket test numbers (SKV 263, edition 26, section 3).
const FIRST_NUMBER: &str = "193704297450";
const SECOND_NUMBER: &str = "193910108020";
const EMAIL: &str = "user@example.test";
const UPDATED_EMAIL: &str = "updated@example.test";
const PHONE: &str = "+12025550123";

type StoredUser = (String, String, Option<String>, Option<String>, String);

async fn connect() -> PgConnection {
    let url = env::var(DATABASE_URL).unwrap_or_else(|_| panic!("missing {DATABASE_URL}"));
    let options: PgConnectOptions = url
        .parse()
        .unwrap_or_else(|_| panic!("invalid {DATABASE_URL}"));
    assert!(
        options.get_socket().is_none()
            && options.get_host() == "127.0.0.1"
            && options.get_database() == Some(DATABASE)
            && options.get_username() == ROLE,
        "{DATABASE_URL} must point to the dedicated loopback database and test role"
    );

    let mut connection = PgConnection::connect_with(&options.ssl_mode(PgSslMode::Disable))
        .await
        .expect("connect to the local user repository test database");
    let expected_identity: bool = sqlx::query_scalar(
        "SELECT current_database()::text = $1 AND current_user::text = $2 AND session_user::text = $2",
    )
    .bind(DATABASE)
    .bind(ROLE)
    .fetch_one(&mut connection)
    .await
    .expect("verify the test database and session role");
    assert!(expected_identity, "unexpected database or session role");
    connection
}

async fn lock_fixtures(connection: &mut PgConnection) {
    // All tests share synthetic identities. The lock is released on rollback.
    sqlx::query("SELECT pg_advisory_xact_lock(67194205)")
        .execute(connection)
        .await
        .expect("serialize access to the shared test fixtures");
}

fn user(id: &str, number: &str, email: Option<&str>, phone: Option<&str>) -> User {
    let mut user = User::new(UserId::new(id).unwrap(), number).unwrap();
    user.update_contact_details(email, phone).unwrap();
    user
}

async fn seed(connection: &mut PgConnection, user: &User) {
    sqlx::query(
        "INSERT INTO public.users (id, personal_identity_number, email, phone, status)
         VALUES ($1::text::uuid, $2, $3, $4, 'pending')",
    )
    .bind(user.id().as_str())
    .bind(user.personal_identity_number())
    .bind(user.email())
    .bind(user.phone())
    .execute(connection)
    .await
    .expect("seed a synthetic user without the adapter");
}

async fn read_rows(connection: &mut PgConnection) -> Result<Vec<StoredUser>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id::text, personal_identity_number, email, phone, status
         FROM public.users ORDER BY id",
    )
    .fetch_all(connection)
    .await
}

async fn stored(connection: &mut PgConnection) -> Vec<StoredUser> {
    read_rows(connection)
        .await
        .expect("read all rows in the isolated fixture")
}

async fn assert_collision_did_not_write(connection: &mut PgConnection, original: &User) {
    match read_rows(connection).await {
        Ok(rows) => assert_eq!(rows, [expected_row(original)]),
        // A unique-constraint error can leave the savepoint aborted until rollback.
        Err(sqlx::Error::Database(error)) if error.code().as_deref() == Some("25P02") => {}
        Err(_) => panic!("could not verify whether the duplicate attempt modified rows"),
    }
}

fn expected_row(user: &User) -> StoredUser {
    (
        user.id().as_str().to_owned(),
        user.personal_identity_number().to_owned(),
        user.email().map(str::to_owned),
        user.phone().map(str::to_owned),
        "pending".to_owned(),
    )
}

fn assert_same_user(actual: &User, expected: &User) {
    assert_eq!(actual.id(), expected.id());
    assert_eq!(
        actual.personal_identity_number(),
        expected.personal_identity_number()
    );
    assert_eq!(actual.email(), expected.email());
    assert_eq!(actual.phone(), expected.phone());
    assert_eq!(actual.status(), UserStatus::Pending);
}

#[tokio::test]
async fn inserts_users_with_present_and_absent_contacts() {
    let mut connection = connect().await;
    let mut transaction = connection.begin().await.unwrap();
    lock_fixtures(&mut transaction).await;
    let first = user(FIRST_ID, FIRST_NUMBER, None, None);
    let second = user(SECOND_ID, SECOND_NUMBER, Some(EMAIL), Some(PHONE));

    let mut repository = PostgresUserRepository::new(&mut transaction);
    repository.insert(&first).await.unwrap();
    repository.insert(&second).await.unwrap();

    assert_eq!(
        stored(&mut transaction).await,
        [expected_row(&first), expected_row(&second)]
    );
    transaction.rollback().await.unwrap();
}

#[tokio::test]
async fn creates_and_reloads_a_pending_user_without_contact_details() {
    let mut connection = connect().await;
    let mut transaction = connection.begin().await.unwrap();
    lock_fixtures(&mut transaction).await;
    let id = UserId::new(FIRST_ID).unwrap();

    let created = {
        let mut repository = PostgresUserRepository::new(&mut transaction);
        CreateUserUseCase::new(&mut repository)
            .execute(id.clone(), FIRST_NUMBER)
            .await
            .unwrap()
    };
    let reloaded = {
        let mut repository = PostgresUserRepository::new(&mut transaction);
        FindUserByIdUseCase::new(&mut repository)
            .execute(&id)
            .await
            .unwrap()
            .unwrap()
    };

    let expected = user(FIRST_ID, FIRST_NUMBER, None, None);
    assert_same_user(&created, &expected);
    assert_same_user(&reloaded, &expected);
    assert_eq!(stored(&mut transaction).await, [expected_row(&expected)]);
    transaction.rollback().await.unwrap();
}

#[tokio::test]
async fn finds_the_correct_user_by_either_key_and_returns_none_for_absence() {
    let mut connection = connect().await;
    let mut transaction = connection.begin().await.unwrap();
    lock_fixtures(&mut transaction).await;
    let first = user(FIRST_ID, FIRST_NUMBER, Some(EMAIL), None);
    let second = user(SECOND_ID, SECOND_NUMBER, None, Some(PHONE));
    seed(&mut transaction, &first).await;
    seed(&mut transaction, &second).await;
    let missing_id = UserId::new("3b241101-e2bb-4255-8caf-4136c566a964").unwrap();

    let mut repository = PostgresUserRepository::new(&mut transaction);
    let by_id = repository.find_by_id(second.id()).await.unwrap().unwrap();
    let by_number = repository
        .find_by_personal_identity_number(FIRST_NUMBER)
        .await
        .unwrap()
        .unwrap();
    assert_same_user(&by_id, &second);
    assert_same_user(&by_number, &first);
    assert!(repository.find_by_id(&missing_id).await.unwrap().is_none());
    // A third number from the same Skatteverket test data.
    assert!(
        repository
            .find_by_personal_identity_number("194503135883")
            .await
            .unwrap()
            .is_none()
    );
    transaction.rollback().await.unwrap();
}

#[tokio::test]
async fn reports_each_identity_collision_without_overwriting_the_existing_user() {
    let mut connection = connect().await;
    let mut transaction = connection.begin().await.unwrap();
    lock_fixtures(&mut transaction).await;
    let original = user(FIRST_ID, FIRST_NUMBER, Some(EMAIL), Some(PHONE));
    seed(&mut transaction, &original).await;

    let mut attempt = transaction.begin().await.unwrap();
    let same_id = user(FIRST_ID, SECOND_NUMBER, Some(UPDATED_EMAIL), None);
    let result = PostgresUserRepository::new(&mut attempt)
        .insert(&same_id)
        .await;
    assert!(matches!(result, Err(UserRepositoryError::DuplicateUserId)));
    assert_collision_did_not_write(&mut attempt, &original).await;
    attempt.rollback().await.unwrap();
    assert_eq!(stored(&mut transaction).await, [expected_row(&original)]);

    let mut attempt = transaction.begin().await.unwrap();
    let same_number = user(SECOND_ID, FIRST_NUMBER, Some(UPDATED_EMAIL), None);
    let result = PostgresUserRepository::new(&mut attempt)
        .insert(&same_number)
        .await;
    assert!(matches!(
        result,
        Err(UserRepositoryError::DuplicatePersonalIdentityNumber)
    ));
    assert_collision_did_not_write(&mut attempt, &original).await;
    attempt.rollback().await.unwrap();
    assert_eq!(stored(&mut transaction).await, [expected_row(&original)]);
    transaction.rollback().await.unwrap();
}

#[tokio::test]
async fn reports_an_unrelated_unique_constraint_as_unavailable_without_inserting() {
    let mut connection = connect().await;
    let mut transaction = connection.begin().await.unwrap();
    lock_fixtures(&mut transaction).await;
    let original = user(FIRST_ID, FIRST_NUMBER, Some(EMAIL), Some(PHONE));
    seed(&mut transaction, &original).await;
    // Test-only constraint: email uniqueness is not a requirement of the user repository.
    sqlx::query("CREATE UNIQUE INDEX users_probe_email_unique ON public.users (email)")
        .execute(&mut *transaction)
        .await
        .unwrap();

    let candidate = user(SECOND_ID, SECOND_NUMBER, Some(EMAIL), None);
    let mut attempt = transaction.begin().await.unwrap();
    let result = PostgresUserRepository::new(&mut attempt)
        .insert(&candidate)
        .await;

    assert!(matches!(result, Err(UserRepositoryError::Unavailable)));
    assert_collision_did_not_write(&mut attempt, &original).await;
    attempt.rollback().await.unwrap();
    assert_eq!(stored(&mut transaction).await, [expected_row(&original)]);
    transaction.rollback().await.unwrap();
}

#[tokio::test]
async fn updates_only_the_selected_users_contacts_and_can_clear_a_contact() {
    let mut connection = connect().await;
    let mut transaction = connection.begin().await.unwrap();
    lock_fixtures(&mut transaction).await;
    let first = user(FIRST_ID, FIRST_NUMBER, Some(EMAIL), Some(PHONE));
    let second = user(SECOND_ID, SECOND_NUMBER, Some(EMAIL), Some(PHONE));
    seed(&mut transaction, &first).await;
    seed(&mut transaction, &second).await;

    let update = user(FIRST_ID, SECOND_NUMBER, Some(UPDATED_EMAIL), None);
    PostgresUserRepository::new(&mut transaction)
        .update_contact_details(&update)
        .await
        .unwrap();

    let expected = user(FIRST_ID, FIRST_NUMBER, Some(UPDATED_EMAIL), None);
    assert_eq!(
        stored(&mut transaction).await,
        [expected_row(&expected), expected_row(&second)]
    );
    transaction.rollback().await.unwrap();
}

#[tokio::test]
async fn reports_a_missing_user_without_inserting_it() {
    let mut connection = connect().await;
    let mut transaction = connection.begin().await.unwrap();
    lock_fixtures(&mut transaction).await;
    let missing = user(FIRST_ID, FIRST_NUMBER, Some(EMAIL), None);

    let result = PostgresUserRepository::new(&mut transaction)
        .update_contact_details(&missing)
        .await;

    assert!(matches!(result, Err(UserRepositoryError::UserNotFound)));
    assert!(stored(&mut transaction).await.is_empty());
    transaction.rollback().await.unwrap();
}

#[tokio::test]
async fn reports_a_row_that_cannot_be_mapped_as_unavailable() {
    let mut connection = connect().await;
    let mut transaction = connection.begin().await.unwrap();
    lock_fixtures(&mut transaction).await;
    let corrupted = user(FIRST_ID, FIRST_NUMBER, None, None);
    seed(&mut transaction, &corrupted).await;
    sqlx::query("UPDATE public.users SET status = 'unexpected-status' WHERE id = $1::text::uuid")
        .bind(FIRST_ID)
        .execute(&mut *transaction)
        .await
        .unwrap();

    let mut repository = PostgresUserRepository::new(&mut transaction);
    assert!(matches!(
        repository.find_by_id(corrupted.id()).await,
        Err(UserRepositoryError::Unavailable)
    ));
    assert!(matches!(
        repository
            .find_by_personal_identity_number(FIRST_NUMBER)
            .await,
        Err(UserRepositoryError::Unavailable)
    ));
    transaction.rollback().await.unwrap();
}

#[tokio::test]
async fn reports_database_query_failures_as_unavailable_not_missing_or_duplicate() {
    let mut connection = connect().await;
    let mut transaction = connection.begin().await.unwrap();
    lock_fixtures(&mut transaction).await;
    let candidate = user(FIRST_ID, FIRST_NUMBER, Some(EMAIL), None);
    // A deliberately aborted savepoint produces real PostgreSQL errors without
    // dropping tables, revoking permissions, or stopping the server.
    let mut attempt = transaction.begin().await.unwrap();
    assert!(
        sqlx::query("SELECT 1 / 0")
            .execute(&mut *attempt)
            .await
            .is_err()
    );

    let mut repository = PostgresUserRepository::new(&mut attempt);
    assert!(matches!(
        repository.insert(&candidate).await,
        Err(UserRepositoryError::Unavailable)
    ));
    assert!(matches!(
        repository.find_by_id(candidate.id()).await,
        Err(UserRepositoryError::Unavailable)
    ));
    assert!(matches!(
        repository
            .find_by_personal_identity_number(FIRST_NUMBER)
            .await,
        Err(UserRepositoryError::Unavailable)
    ));
    assert!(matches!(
        repository.update_contact_details(&candidate).await,
        Err(UserRepositoryError::Unavailable)
    ));
    attempt.rollback().await.unwrap();
    assert!(stored(&mut transaction).await.is_empty());
    transaction.rollback().await.unwrap();
}

#[tokio::test]
async fn preserves_stored_status_and_all_rows_when_contact_write_is_rejected() {
    let mut connection = connect().await;
    let mut transaction = connection.begin().await.unwrap();
    lock_fixtures(&mut transaction).await;
    let target = user(FIRST_ID, FIRST_NUMBER, Some(EMAIL), Some(PHONE));
    let neighbor = user(SECOND_ID, SECOND_NUMBER, Some(UPDATED_EMAIL), None);
    seed(&mut transaction, &target).await;
    seed(&mut transaction, &neighbor).await;
    // Pending is the only domain status; a storage sentinel exposes accidental
    // writes to the status column that two pending aggregates cannot detect.
    sqlx::query("UPDATE public.users SET status = 'stored-sentinel' WHERE id = $1::text::uuid")
        .bind(FIRST_ID)
        .execute(&mut *transaction)
        .await
        .unwrap();

    let update = user(FIRST_ID, SECOND_NUMBER, None, Some(PHONE));
    PostgresUserRepository::new(&mut transaction)
        .update_contact_details(&update)
        .await
        .unwrap();
    let mut expected = expected_row(&target);
    expected.2 = None;
    expected.4 = "stored-sentinel".into();
    let expected = [expected, expected_row(&neighbor)];
    assert_eq!(stored(&mut transaction).await, expected);

    sqlx::query("CREATE UNIQUE INDEX users_probe_email_unique ON public.users (email)")
        .execute(&mut *transaction)
        .await
        .unwrap();
    let mut attempt = transaction.begin().await.unwrap();
    let rejected = user(FIRST_ID, SECOND_NUMBER, Some(UPDATED_EMAIL), None);
    assert!(matches!(
        PostgresUserRepository::new(&mut attempt)
            .update_contact_details(&rejected)
            .await,
        Err(UserRepositoryError::Unavailable)
    ));
    attempt.rollback().await.unwrap();
    assert_eq!(stored(&mut transaction).await, expected);
    transaction.rollback().await.unwrap();
}
