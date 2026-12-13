use std::future::Future;

use crate::user::domain::{User, UserId};

/// Errors returned by user repository operations.
#[derive(Debug)]
pub enum UserRepositoryError {
    /// A user with the same internal identifier already exists.
    DuplicateUserId,
    /// A user with the same personal identity number already exists.
    DuplicatePersonalIdentityNumber,
    /// The requested user does not exist.
    UserNotFound,
    /// The repository could not complete the operation because of a storage failure.
    Unavailable,
}

/// Application-owned asynchronous persistence contract for invoicing users.
pub trait UserRepository: Send {
    /// Inserts a user without overwriting existing records.
    ///
    /// Returns a typed collision error if either the `UserId` or exact personal identity
    /// number is already present.
    fn insert(
        &mut self,
        user: &User,
    ) -> impl Future<Output = Result<(), UserRepositoryError>> + Send;

    /// Finds a user by internal identifier, returning `Ok(None)` when absent.
    fn find_by_id(
        &mut self,
        id: &UserId,
    ) -> impl Future<Output = Result<Option<User>, UserRepositoryError>> + Send;

    /// Finds a user by exact personal identity number, returning `Ok(None)` when absent.
    fn find_by_personal_identity_number(
        &mut self,
        number: &str,
    ) -> impl Future<Output = Result<Option<User>, UserRepositoryError>> + Send;

    /// Updates only the contact details of an existing user identified by `UserId`.
    ///
    /// This operation never inserts a user and preserves identity and status. If the user
    /// does not exist, it returns [`UserRepositoryError::UserNotFound`].
    fn update_contact_details(
        &mut self,
        user: &User,
    ) -> impl Future<Output = Result<(), UserRepositoryError>> + Send;
}
