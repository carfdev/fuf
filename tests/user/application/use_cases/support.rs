use std::collections::VecDeque;
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use fuf::user::application::repositories::{UserRepository, UserRepositoryError};
use fuf::user::domain::{User, UserId, UserStatus};

// Published Skatteverket test number (SKV 263, edition 26, section 3).
pub(super) const PERSONAL_IDENTITY_NUMBER: &str = "193704297450";
pub(super) const EMAIL: &str = "user@example.test";
pub(super) const PHONE: &str = "+12025550123";
pub(super) const UPDATED_EMAIL: &str = "updated@example.test";
pub(super) const UPDATED_PHONE: &str = "+12025550124";

pub(super) fn user_id() -> UserId {
    UserId::new("3b241101-e2bb-4255-8caf-4136c566a962").unwrap()
}

pub(super) fn user_with_contacts(email: Option<&str>, phone: Option<&str>) -> User {
    let mut user = User::new(user_id(), PERSONAL_IDENTITY_NUMBER).unwrap();
    user.update_contact_details(email, phone).unwrap();
    user
}

pub(super) fn assert_profile(user: &User, email: Option<&str>, phone: Option<&str>) {
    assert_eq!(user.id(), &user_id());
    assert_eq!(user.personal_identity_number(), PERSONAL_IDENTITY_NUMBER);
    assert_eq!(user.status(), UserStatus::Pending);
    assert_eq!(user.email(), email);
    assert_eq!(user.phone(), phone);
}

pub(super) fn complete_ready<F: Future + Send>(future: F) -> F::Output {
    let Poll::Ready(output) = pin!(future).poll(&mut Context::from_waker(Waker::noop())) else {
        panic!("expected a ready result from the scripted repository");
    };
    output
}

pub(super) enum ExpectedCall {
    Insert(Result<(), UserRepositoryError>),
    FindById(Result<Option<User>, UserRepositoryError>),
    FindByPersonalIdentityNumber(Result<Option<User>, UserRepositoryError>),
    UpdateContacts(Result<(), UserRepositoryError>),
}

// Every operation consumes exactly one expectation. An unscripted call fails the test.
pub(super) struct RepositorySpy(VecDeque<ExpectedCall>);

impl RepositorySpy {
    pub(super) fn expecting(calls: impl IntoIterator<Item = ExpectedCall>) -> Self {
        Self(calls.into_iter().collect())
    }

    pub(super) fn assert_finished(&self) {
        assert!(self.0.is_empty(), "expected repository calls were not made");
    }
}

impl UserRepository for RepositorySpy {
    async fn insert(&mut self, user: &User) -> Result<(), UserRepositoryError> {
        let Some(ExpectedCall::Insert(result)) = self.0.pop_front() else {
            panic!("unexpected insert call");
        };
        assert_profile(user, None, None);
        result
    }

    async fn find_by_id(&mut self, id: &UserId) -> Result<Option<User>, UserRepositoryError> {
        let Some(ExpectedCall::FindById(result)) = self.0.pop_front() else {
            panic!("unexpected lookup by user ID");
        };
        assert_eq!(id, &user_id());
        result
    }

    async fn find_by_personal_identity_number(
        &mut self,
        number: &str,
    ) -> Result<Option<User>, UserRepositoryError> {
        let Some(ExpectedCall::FindByPersonalIdentityNumber(result)) = self.0.pop_front() else {
            panic!("unexpected lookup by personal identity number");
        };
        assert_eq!(number, PERSONAL_IDENTITY_NUMBER);
        result
    }

    async fn update_contact_details(&mut self, user: &User) -> Result<(), UserRepositoryError> {
        let Some(ExpectedCall::UpdateContacts(result)) = self.0.pop_front() else {
            panic!("unexpected contact update");
        };
        assert_profile(user, Some(UPDATED_EMAIL), Some(UPDATED_PHONE));
        result
    }
}
