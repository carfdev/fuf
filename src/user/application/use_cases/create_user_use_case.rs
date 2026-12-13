use crate::user::domain::{User, UserEntryError, UserId};

use super::super::repositories::{UserRepository, UserRepositoryError};

pub struct CreateUserUseCase<'a, R: UserRepository> {
    repository: &'a mut R,
}

impl<'a, R: UserRepository> CreateUserUseCase<'a, R> {
    pub fn new(repository: &'a mut R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &mut self,
        id: UserId,
        personal_identity_number: &str,
    ) -> Result<User, CreateUserUseCaseError> {
        let user =
            User::new(id, personal_identity_number).map_err(CreateUserUseCaseError::Domain)?;
        self.repository
            .insert(&user)
            .await
            .map_err(CreateUserUseCaseError::Repository)?;
        Ok(user)
    }
}

#[derive(Debug)]
pub enum CreateUserUseCaseError {
    Domain(UserEntryError),
    Repository(UserRepositoryError),
}
