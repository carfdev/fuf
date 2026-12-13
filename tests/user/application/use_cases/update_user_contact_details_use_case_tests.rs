use fuf::user::application::repositories::UserRepositoryError;
use fuf::user::application::use_cases::{
    UpdateUserContactDetailsUseCase, UpdateUserContactDetailsUseCaseError,
};
use fuf::user::domain::UserEntryError;

use super::support::{
    EMAIL, ExpectedCall, PHONE, RepositorySpy, UPDATED_EMAIL, UPDATED_PHONE, assert_profile,
    complete_ready, user_id, user_with_contacts,
};

#[test]
fn persists_the_validated_contact_update_and_returns_the_updated_profile() {
    let mut repository = RepositorySpy::expecting([
        ExpectedCall::FindById(Ok(Some(user_with_contacts(Some(EMAIL), Some(PHONE))))),
        ExpectedCall::UpdateContacts(Ok(())),
    ]);

    let user = complete_ready(
        UpdateUserContactDetailsUseCase::new(&mut repository).execute(
            &user_id(),
            Some(UPDATED_EMAIL),
            Some(UPDATED_PHONE),
        ),
    )
    .unwrap();

    assert_profile(&user, Some(UPDATED_EMAIL), Some(UPDATED_PHONE));
    repository.assert_finished();
}

#[test]
fn rejects_invalid_contact_details_without_persisting_them() {
    for (email, phone, expected) in [
        (
            Some("invalid-email"),
            Some(UPDATED_PHONE),
            UserEntryError::InvalidEmail,
        ),
        (
            Some(UPDATED_EMAIL),
            Some("invalid-phone"),
            UserEntryError::InvalidPhone,
        ),
    ] {
        let mut repository = RepositorySpy::expecting([ExpectedCall::FindById(Ok(Some(
            user_with_contacts(Some(EMAIL), Some(PHONE)),
        )))]);

        let result = complete_ready(
            UpdateUserContactDetailsUseCase::new(&mut repository).execute(&user_id(), email, phone),
        );

        assert!(
            matches!(result, Err(UpdateUserContactDetailsUseCaseError::Domain(error)) if error == expected)
        );
        repository.assert_finished();
    }
}

#[test]
fn returns_not_found_without_insert_or_update_when_the_user_is_absent() {
    let mut repository = RepositorySpy::expecting([ExpectedCall::FindById(Ok(None))]);

    let result = complete_ready(
        UpdateUserContactDetailsUseCase::new(&mut repository).execute(
            &user_id(),
            Some(UPDATED_EMAIL),
            Some(UPDATED_PHONE),
        ),
    );

    assert!(matches!(
        result,
        Err(UpdateUserContactDetailsUseCaseError::UserNotFound)
    ));
    repository.assert_finished();
}

#[test]
fn propagates_a_failed_lookup_without_issuing_an_update() {
    let mut repository = RepositorySpy::expecting([ExpectedCall::FindById(Err(
        UserRepositoryError::Unavailable,
    ))]);

    let result = complete_ready(
        UpdateUserContactDetailsUseCase::new(&mut repository).execute(
            &user_id(),
            Some(UPDATED_EMAIL),
            Some(UPDATED_PHONE),
        ),
    );

    assert!(matches!(
        result,
        Err(UpdateUserContactDetailsUseCaseError::Repository(
            UserRepositoryError::Unavailable
        ))
    ));
    repository.assert_finished();
}

#[test]
fn propagates_a_failed_update_without_retrying_or_returning_a_changed_profile() {
    let mut repository = RepositorySpy::expecting([
        ExpectedCall::FindById(Ok(Some(user_with_contacts(Some(EMAIL), Some(PHONE))))),
        ExpectedCall::UpdateContacts(Err(UserRepositoryError::Unavailable)),
    ]);

    let result = complete_ready(
        UpdateUserContactDetailsUseCase::new(&mut repository).execute(
            &user_id(),
            Some(UPDATED_EMAIL),
            Some(UPDATED_PHONE),
        ),
    );

    assert!(matches!(
        result,
        Err(UpdateUserContactDetailsUseCaseError::Repository(
            UserRepositoryError::Unavailable
        ))
    ));
    repository.assert_finished();
}

#[test]
fn returns_not_found_if_the_user_disappears_between_lookup_and_update() {
    let mut repository = RepositorySpy::expecting([
        ExpectedCall::FindById(Ok(Some(user_with_contacts(Some(EMAIL), Some(PHONE))))),
        ExpectedCall::UpdateContacts(Err(UserRepositoryError::UserNotFound)),
    ]);

    let result = complete_ready(
        UpdateUserContactDetailsUseCase::new(&mut repository).execute(
            &user_id(),
            Some(UPDATED_EMAIL),
            Some(UPDATED_PHONE),
        ),
    );

    assert!(matches!(
        result,
        Err(UpdateUserContactDetailsUseCaseError::UserNotFound)
    ));
    repository.assert_finished();
}
