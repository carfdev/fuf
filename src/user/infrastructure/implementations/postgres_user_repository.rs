use sqlx::postgres::PgConnection;
use sqlx::{Error, Row};

use crate::user::application::repositories::{UserRepository, UserRepositoryError};
use crate::user::domain::{User, UserId};

use super::super::mappers::{UserMapper, UserRow};

const INSERT_USER: &str = "
    INSERT INTO public.users
        (id, personal_identity_number, email, phone, status)
    VALUES ($1::text::uuid, $2, $3, $4, $5)";

const FIND_USER_BY_ID: &str = "
    SELECT id::text AS id, personal_identity_number, email, phone, status
    FROM public.users
    WHERE id = $1::text::uuid";

const FIND_USER_BY_PERSONAL_IDENTITY_NUMBER: &str = "
    SELECT id::text AS id, personal_identity_number, email, phone, status
    FROM public.users
    WHERE personal_identity_number = $1";

const UPDATE_CONTACT_DETAILS: &str = "
    UPDATE public.users
    SET email = $2, phone = $3
    WHERE id = $1::text::uuid";

const USER_ID_CONSTRAINT: &str = "users_pkey";
const PERSONAL_IDENTITY_NUMBER_CONSTRAINT: &str = "users_personal_identity_number_key";

/// PostgreSQL implementation of the invoicing-user repository.
///
/// The caller owns the connection and transaction boundary.
pub struct PostgresUserRepository<'a> {
    connection: &'a mut PgConnection,
}

impl<'a> PostgresUserRepository<'a> {
    pub fn new(connection: &'a mut PgConnection) -> Self {
        Self { connection }
    }
}

impl UserRepository for PostgresUserRepository<'_> {
    async fn insert(&mut self, user: &User) -> Result<(), UserRepositoryError> {
        let row = UserMapper::to_row(user);
        sqlx::query(INSERT_USER)
            .bind(row.id)
            .bind(row.personal_identity_number)
            .bind(row.email)
            .bind(row.phone)
            .bind(row.status)
            .execute(&mut *self.connection)
            .await
            .map_err(map_insert_error)?;

        Ok(())
    }

    async fn find_by_id(&mut self, id: &UserId) -> Result<Option<User>, UserRepositoryError> {
        let row = sqlx::query(FIND_USER_BY_ID)
            .bind(id.as_str())
            .fetch_optional(&mut *self.connection)
            .await
            .map_err(|_| UserRepositoryError::Unavailable)?;

        row.map(decode_user).transpose()
    }

    async fn find_by_personal_identity_number(
        &mut self,
        number: &str,
    ) -> Result<Option<User>, UserRepositoryError> {
        let row = sqlx::query(FIND_USER_BY_PERSONAL_IDENTITY_NUMBER)
            .bind(number)
            .fetch_optional(&mut *self.connection)
            .await
            .map_err(|_| UserRepositoryError::Unavailable)?;

        row.map(decode_user).transpose()
    }

    async fn update_contact_details(&mut self, user: &User) -> Result<(), UserRepositoryError> {
        let result = sqlx::query(UPDATE_CONTACT_DETAILS)
            .bind(user.id().as_str())
            .bind(user.email())
            .bind(user.phone())
            .execute(&mut *self.connection)
            .await
            .map_err(|_| UserRepositoryError::Unavailable)?;

        if result.rows_affected() == 0 {
            return Err(UserRepositoryError::UserNotFound);
        }

        Ok(())
    }
}

fn decode_user(row: sqlx::postgres::PgRow) -> Result<User, UserRepositoryError> {
    let decode_error = |_| UserRepositoryError::Unavailable;
    let row = UserRow {
        id: row.try_get("id").map_err(decode_error)?,
        personal_identity_number: row
            .try_get("personal_identity_number")
            .map_err(decode_error)?,
        email: row.try_get("email").map_err(decode_error)?,
        phone: row.try_get("phone").map_err(decode_error)?,
        status: row.try_get("status").map_err(decode_error)?,
    };

    UserMapper::from_row(row).map_err(|_| UserRepositoryError::Unavailable)
}

fn map_insert_error(error: Error) -> UserRepositoryError {
    if let Some(database_error) = error.as_database_error()
        && database_error.code().as_deref() == Some("23505")
    {
        return match database_error.constraint() {
            Some(USER_ID_CONSTRAINT) => UserRepositoryError::DuplicateUserId,
            Some(PERSONAL_IDENTITY_NUMBER_CONSTRAINT) => {
                UserRepositoryError::DuplicatePersonalIdentityNumber
            }
            _ => UserRepositoryError::Unavailable,
        };
    }

    UserRepositoryError::Unavailable
}
