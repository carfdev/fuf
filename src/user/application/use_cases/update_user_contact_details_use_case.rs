use crate::user::domain::{User, UserEntryError, UserId};

use super::super::repositories::{UserRepository, UserRepositoryError};

pub struct UpdateUserContactDetailsUseCase<'a, R: UserRepository> {
    repository: &'a mut R,
}

impl<'a, R: UserRepository> UpdateUserContactDetailsUseCase<'a, R> {
    pub fn new(repository: &'a mut R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &mut self,
        id: &UserId,
        email: Option<&str>,
        phone: Option<&str>,
    ) -> Result<User, UpdateUserContactDetailsUseCaseError> {
        let Some(mut user) = self
            .repository
            .find_by_id(id)
            .await
            .map_err(UpdateUserContactDetailsUseCaseError::Repository)?
        else {
            return Err(UpdateUserContactDetailsUseCaseError::UserNotFound);
        };

        user.update_contact_details(email, phone)
            .map_err(UpdateUserContactDetailsUseCaseError::Domain)?;
        self.repository
            .update_contact_details(&user)
            .await
            .map_err(|error| match error {
                UserRepositoryError::UserNotFound => {
                    UpdateUserContactDetailsUseCaseError::UserNotFound
                }
                error => UpdateUserContactDetailsUseCaseError::Repository(error),
            })?;

        Ok(user)
    }
}

#[derive(Debug)]
pub enum UpdateUserContactDetailsUseCaseError {
    UserNotFound,
    Domain(UserEntryError),
    Repository(UserRepositoryError),
}
