use crate::user::domain::{User, UserId};

use super::super::repositories::{UserRepository, UserRepositoryError};

pub struct FindUserByIdUseCase<'a, R: UserRepository> {
    repository: &'a mut R,
}

impl<'a, R: UserRepository> FindUserByIdUseCase<'a, R> {
    pub fn new(repository: &'a mut R) -> Self {
        Self { repository }
    }

    pub async fn execute(&mut self, id: &UserId) -> Result<Option<User>, UserRepositoryError> {
        self.repository.find_by_id(id).await
    }
}
