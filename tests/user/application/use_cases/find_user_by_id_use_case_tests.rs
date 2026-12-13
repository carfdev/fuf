use fuf::user::application::repositories::UserRepositoryError;
use fuf::user::application::use_cases::FindUserByIdUseCase;

use super::support::{
    EMAIL, ExpectedCall, PHONE, RepositorySpy, assert_profile, complete_ready, user_id,
    user_with_contacts,
};

#[test]
fn returns_the_profile_found_for_the_internal_id() {
    let mut repository = RepositorySpy::expecting([ExpectedCall::FindById(Ok(Some(
        user_with_contacts(Some(EMAIL), Some(PHONE)),
    )))]);

    let user = complete_ready(FindUserByIdUseCase::new(&mut repository).execute(&user_id()))
        .unwrap()
        .unwrap();

    assert_profile(&user, Some(EMAIL), Some(PHONE));
    repository.assert_finished();
}

#[test]
fn returns_none_for_an_unknown_internal_id() {
    let mut repository = RepositorySpy::expecting([ExpectedCall::FindById(Ok(None))]);

    let result = complete_ready(FindUserByIdUseCase::new(&mut repository).execute(&user_id()));

    assert!(matches!(result, Ok(None)));
    repository.assert_finished();
}

#[test]
fn propagates_storage_failure_instead_of_returning_none_or_retrying() {
    let mut repository = RepositorySpy::expecting([ExpectedCall::FindById(Err(
        UserRepositoryError::Unavailable,
    ))]);

    let result = complete_ready(FindUserByIdUseCase::new(&mut repository).execute(&user_id()));

    assert!(matches!(result, Err(UserRepositoryError::Unavailable)));
    repository.assert_finished();
}
