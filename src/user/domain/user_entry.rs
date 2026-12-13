use super::user_entry_error::UserEntryError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserId(String);

impl UserId {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn new(value: &str) -> Result<Self, UserEntryError> {
        let bytes = value.as_bytes();
        let valid = bytes.len() == 36
            && bytes.iter().enumerate().all(|(index, byte)| match index {
                8 | 13 | 18 | 23 => *byte == b'-',
                14 => *byte == b'4',
                19 => matches!(byte.to_ascii_lowercase(), b'8' | b'9' | b'a' | b'b'),
                _ => byte.is_ascii_hexdigit(),
            });
        if !valid {
            return Err(UserEntryError::InvalidUserId);
        }

        Ok(Self(value.to_ascii_lowercase()))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserStatus {
    Pending,
}

pub struct User {
    id: UserId,
    personal_identity_number: String,
    email: Option<String>,
    phone: Option<String>,
    status: UserStatus,
}

impl User {
    pub fn new(id: UserId, personal_identity_number: &str) -> Result<Self, UserEntryError> {
        if !is_valid_personal_identity_number(personal_identity_number) {
            return Err(UserEntryError::InvalidPersonalIdentityNumber);
        }

        Ok(Self {
            id,
            personal_identity_number: personal_identity_number.to_owned(),
            email: None,
            phone: None,
            status: UserStatus::Pending,
        })
    }

    pub fn id(&self) -> &UserId {
        &self.id
    }

    pub fn personal_identity_number(&self) -> &str {
        &self.personal_identity_number
    }

    pub fn email(&self) -> Option<&str> {
        self.email.as_deref()
    }

    pub fn phone(&self) -> Option<&str> {
        self.phone.as_deref()
    }

    pub fn status(&self) -> UserStatus {
        self.status
    }

    pub fn update_contact_details(
        &mut self,
        email: Option<&str>,
        phone: Option<&str>,
    ) -> Result<(), UserEntryError> {
        if email.is_some_and(|value| !is_valid_email(value)) {
            return Err(UserEntryError::InvalidEmail);
        }
        if phone.is_some_and(|value| !is_valid_phone(value)) {
            return Err(UserEntryError::InvalidPhone);
        }

        self.email = email.map(str::to_owned);
        self.phone = phone.map(str::to_owned);
        Ok(())
    }
}

fn is_valid_personal_identity_number(value: &str) -> bool {
    if value.len() != 12 || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return false;
    }
    if !is_valid_birth_date(&value[..8]) {
        return false;
    }

    // The century digits are not part of the Swedish modulus-10 calculation.
    value
        .bytes()
        .skip(2)
        .enumerate()
        .map(|(index, byte)| {
            let digit = u32::from(byte - b'0');
            let product = if index.is_multiple_of(2) {
                digit * 2
            } else {
                digit
            };
            product / 10 + product % 10
        })
        .sum::<u32>()
        .is_multiple_of(10)
}

fn is_valid_birth_date(date: &str) -> bool {
    let (Ok(year), Ok(month), Ok(day)) = (
        date[..4].parse::<u16>(),
        date[4..6].parse::<u16>(),
        date[6..].parse::<u16>(),
    ) else {
        return false;
    };

    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        _ => return false,
    };
    year != 0 && (1..=max_day).contains(&day)
}

fn is_valid_email(value: &str) -> bool {
    let Some((local, domain)) = value.split_once('@') else {
        return false;
    };
    value.len() <= 254
        && local.len() <= 64
        && local.split('.').all(|atom| {
            !atom.is_empty()
                && atom.bytes().all(|byte| {
                    byte.is_ascii_alphanumeric() || b"!#$%&'*+-/=?^_`{|}~".contains(&byte)
                })
        })
        && domain.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        })
}

fn is_valid_phone(value: &str) -> bool {
    let Some(digits) = value.strip_prefix('+') else {
        return false;
    };
    (2..=15).contains(&digits.len())
        && !digits.starts_with('0')
        && digits.bytes().all(|byte| byte.is_ascii_digit())
}
