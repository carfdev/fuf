use std::future::{Future, pending};

use fuf::user::application::repositories::{UserRepository, UserRepositoryError};
use fuf::user::domain::{User, UserId};

// The probe supplies signatures only; it does not simulate persistence.
struct RepositoryProbe;

impl UserRepository for RepositoryProbe {
    async fn insert(&mut self, _user: &User) -> Result<(), UserRepositoryError> {
        pending().await
    }

    async fn find_by_id(&mut self, _id: &UserId) -> Result<Option<User>, UserRepositoryError> {
        pending().await
    }

    async fn find_by_personal_identity_number(
        &mut self,
        _number: &str,
    ) -> Result<Option<User>, UserRepositoryError> {
        pending().await
    }

    async fn update_contact_details(&mut self, _user: &User) -> Result<(), UserRepositoryError> {
        pending().await
    }
}

fn assert_send<T: Send>() {}

fn assert_send_result<T>(_: impl Future<Output = Result<T, UserRepositoryError>> + Send) {}

#[test]
fn inserts_a_user_with_a_send_future() {
    fn check<R: UserRepository>(repository: &mut R, user: &User) {
        assert_send::<R>();
        assert_send_result::<()>(repository.insert(user));
    }

    let _ = check::<RepositoryProbe>;
}

#[test]
fn finds_a_user_by_internal_id_or_returns_none() {
    fn check<R: UserRepository>(repository: &mut R, id: &UserId) {
        assert_send_result::<Option<User>>(repository.find_by_id(id));
    }

    let _ = check::<RepositoryProbe>;
}

#[test]
fn finds_a_user_by_personal_identity_number_or_returns_none() {
    fn check<R: UserRepository>(repository: &mut R, number: &str) {
        assert_send_result::<Option<User>>(repository.find_by_personal_identity_number(number));
    }

    let _ = check::<RepositoryProbe>;
}

#[test]
fn persists_contact_details_as_a_separate_operation() {
    fn check<R: UserRepository>(repository: &mut R, user: &User) {
        assert_send_result::<()>(repository.update_contact_details(user));
    }

    let _ = check::<RepositoryProbe>;
}

#[test]
fn exposes_duplicate_identity_missing_user_and_storage_failure_as_typed_errors() {
    let _: [UserRepositoryError; 4] = [
        UserRepositoryError::DuplicateUserId,
        UserRepositoryError::DuplicatePersonalIdentityNumber,
        UserRepositoryError::UserNotFound,
        UserRepositoryError::Unavailable,
    ];
}
