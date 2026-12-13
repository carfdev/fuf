#[derive(Debug, PartialEq, Eq)]
pub enum UserEntryError {
    InvalidUserId,
    InvalidPersonalIdentityNumber,
    InvalidEmail,
    InvalidPhone,
}
