use crate::user::domain::{User, UserEntryError, UserId, UserStatus};

use super::user_row::UserRow;

const PENDING_STATUS: &str = "pending";

pub struct UserMapper;

#[derive(Debug, PartialEq, Eq)]
pub enum UserMapperError {
    Domain(UserEntryError),
    InvalidStatus,
}

impl From<UserEntryError> for UserMapperError {
    fn from(error: UserEntryError) -> Self {
        Self::Domain(error)
    }
}

impl UserMapper {
    pub fn to_row(user: &User) -> UserRow {
        UserRow {
            id: user.id().as_str().to_owned(),
            personal_identity_number: user.personal_identity_number().to_owned(),
            email: user.email().map(str::to_owned),
            phone: user.phone().map(str::to_owned),
            status: match user.status() {
                UserStatus::Pending => PENDING_STATUS.to_owned(),
            },
        }
    }

    pub fn from_row(row: UserRow) -> Result<User, UserMapperError> {
        if row.status != PENDING_STATUS {
            return Err(UserMapperError::InvalidStatus);
        }

        let id = UserId::new(&row.id)?;
        let mut user = User::new(id, &row.personal_identity_number)?;
        user.update_contact_details(row.email.as_deref(), row.phone.as_deref())?;
        Ok(user)
    }
}
