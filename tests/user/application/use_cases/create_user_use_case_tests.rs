use std::mem::discriminant;

use fuf::user::application::repositories::UserRepositoryError;
use fuf::user::application::use_cases::{CreateUserUseCase, CreateUserUseCaseError};
use fuf::user::domain::UserEntryError;

use super::support::{
    ExpectedCall, PERSONAL_IDENTITY_NUMBER, RepositorySpy, assert_profile, complete_ready, user_id,
};

#[test]
fn inserts_and_returns_a_pending_user_without_contacts() {
    let mut repository = RepositorySpy::expecting([ExpectedCall::Insert(Ok(()))]);

    let user = complete_ready(
        CreateUserUseCase::new(&mut repository).execute(user_id(), PERSONAL_IDENTITY_NUMBER),
    )
    .unwrap();

    assert_profile(&user, None, None);
    repository.assert_finished();
}

#[test]
fn rejects_an_invalid_personal_identity_number_without_calling_the_repository() {
    let mut repository = RepositorySpy::expecting([]);

    let result = complete_ready(CreateUserUseCase::new(&mut repository).execute(user_id(), ""));

    assert!(matches!(
        result,
        Err(CreateUserUseCaseError::Domain(
            UserEntryError::InvalidPersonalIdentityNumber
        ))
    ));
    repository.assert_finished();
}

#[test]
fn preserves_insert_conflicts_and_storage_failures_without_retrying() {
    for error in [
        UserRepositoryError::DuplicateUserId,
        UserRepositoryError::DuplicatePersonalIdentityNumber,
        UserRepositoryError::Unavailable,
    ] {
        let expected = discriminant(&error);
        let mut repository = RepositorySpy::expecting([ExpectedCall::Insert(Err(error))]);

        let result = complete_ready(
            CreateUserUseCase::new(&mut repository).execute(user_id(), PERSONAL_IDENTITY_NUMBER),
        );

        assert!(
            matches!(result, Err(CreateUserUseCaseError::Repository(error)) if discriminant(&error) == expected)
        );
        repository.assert_finished();
    }
}
