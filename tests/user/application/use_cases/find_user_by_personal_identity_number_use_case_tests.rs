use fuf::user::application::repositories::UserRepositoryError;
use fuf::user::application::use_cases::FindUserByPersonalIdentityNumberUseCase;

use super::support::{
    EMAIL, ExpectedCall, PERSONAL_IDENTITY_NUMBER, PHONE, RepositorySpy, assert_profile,
    complete_ready, user_with_contacts,
};

#[test]
fn returns_the_existing_profile_for_the_exact_personal_identity_number() {
    let mut repository = RepositorySpy::expecting([ExpectedCall::FindByPersonalIdentityNumber(
        Ok(Some(user_with_contacts(Some(EMAIL), Some(PHONE)))),
    )]);

    let user = complete_ready(
        FindUserByPersonalIdentityNumberUseCase::new(&mut repository)
            .execute(PERSONAL_IDENTITY_NUMBER),
    )
    .unwrap()
    .unwrap();

    assert_profile(&user, Some(EMAIL), Some(PHONE));
    repository.assert_finished();
}

#[test]
fn returns_none_for_an_unknown_personal_identity_number() {
    let mut repository =
        RepositorySpy::expecting([ExpectedCall::FindByPersonalIdentityNumber(Ok(None))]);

    let result = complete_ready(
        FindUserByPersonalIdentityNumberUseCase::new(&mut repository)
            .execute(PERSONAL_IDENTITY_NUMBER),
    );

    assert!(matches!(result, Ok(None)));
    repository.assert_finished();
}

#[test]
fn propagates_storage_failure_without_retrying_or_inserting() {
    let mut repository = RepositorySpy::expecting([ExpectedCall::FindByPersonalIdentityNumber(
        Err(UserRepositoryError::Unavailable),
    )]);

    let result = complete_ready(
        FindUserByPersonalIdentityNumberUseCase::new(&mut repository)
            .execute(PERSONAL_IDENTITY_NUMBER),
    );

    assert!(matches!(result, Err(UserRepositoryError::Unavailable)));
    repository.assert_finished();
}
