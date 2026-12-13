use crate::user::domain::User;

use super::super::repositories::{UserRepository, UserRepositoryError};

pub struct FindUserByPersonalIdentityNumberUseCase<'a, R: UserRepository> {
    repository: &'a mut R,
}

impl<'a, R: UserRepository> FindUserByPersonalIdentityNumberUseCase<'a, R> {
    pub fn new(repository: &'a mut R) -> Self {
        Self { repository }
    }

    pub async fn execute(&mut self, number: &str) -> Result<Option<User>, UserRepositoryError> {
        self.repository
            .find_by_personal_identity_number(number)
            .await
    }
}
