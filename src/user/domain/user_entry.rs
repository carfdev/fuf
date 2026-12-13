#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserId(String);

impl UserId {
    pub fn new(value: &str) -> Self {
        Self(value.to_owned())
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
    pub fn new(id: UserId, personal_identity_number: &str) -> Self {
        Self {
            id,
            personal_identity_number: personal_identity_number.to_owned(),
            email: None,
            phone: None,
            status: UserStatus::Pending,
        }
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
    ) -> Result<(), std::convert::Infallible> {
        self.email = email.map(str::to_owned);
        self.phone = phone.map(str::to_owned);
        Ok(())
    }
}
