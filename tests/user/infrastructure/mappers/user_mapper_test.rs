use fuf::user::domain::{User, UserEntryError, UserId, UserStatus};
use fuf::user::infrastructure::mappers::{UserMapper, UserMapperError, UserRow};

const USER_ID: &str = "3b241101-e2bb-4255-8caf-4136c566a962";
// Published Skatteverket test number (SKV 263, edition 26, section 3).
const PERSONAL_IDENTITY_NUMBER: &str = "193704297450";
const EMAIL: &str = "user+profile@example.test";
const PHONE: &str = "+12025550123";
const CONTACT_CASES: [(Option<&str>, Option<&str>); 4] = [
    (None, None),
    (Some(EMAIL), None),
    (None, Some(PHONE)),
    (Some(EMAIL), Some(PHONE)),
];

fn stored_user(email: Option<&str>, phone: Option<&str>) -> UserRow {
    UserRow {
        id: USER_ID.to_owned(),
        personal_identity_number: PERSONAL_IDENTITY_NUMBER.to_owned(),
        email: email.map(str::to_owned),
        phone: phone.map(str::to_owned),
        status: "pending".to_owned(),
    }
}

#[test]
fn maps_pending_users_to_rows_without_changing_any_field() {
    for (email, phone) in CONTACT_CASES {
        let id = UserId::new(&USER_ID.to_ascii_uppercase()).unwrap();
        let mut user = User::new(id, PERSONAL_IDENTITY_NUMBER).unwrap();
        user.update_contact_details(email, phone).unwrap();

        let row = UserMapper::to_row(&user);

        assert_eq!(row.id, USER_ID);
        assert_eq!(row.personal_identity_number, PERSONAL_IDENTITY_NUMBER);
        assert_eq!(row.email.as_deref(), email);
        assert_eq!(row.phone.as_deref(), phone);
        assert_eq!(row.status, "pending");
    }
}

#[test]
fn restores_pending_users_from_independent_rows_with_optional_contacts() {
    for (email, phone) in CONTACT_CASES {
        let row = stored_user(email, phone);

        let user = UserMapper::from_row(row).unwrap();

        assert_eq!(user.id(), &UserId::new(USER_ID).unwrap());
        assert_eq!(user.personal_identity_number(), PERSONAL_IDENTITY_NUMBER);
        assert_eq!(user.email(), email);
        assert_eq!(user.phone(), phone);
        assert_eq!(user.status(), UserStatus::Pending);
    }
}

#[test]
fn rejects_stored_ids_that_are_not_uuid_v4() {
    let row = UserRow {
        id: "3b241101-e2bb-1255-8caf-4136c566a962".to_owned(),
        ..stored_user(None, None)
    };

    assert!(matches!(
        UserMapper::from_row(row),
        Err(UserMapperError::Domain(UserEntryError::InvalidUserId))
    ));
}

#[test]
fn rejects_a_stored_personal_identity_number_with_an_invalid_checksum() {
    let row = UserRow {
        personal_identity_number: "193704297451".to_owned(),
        ..stored_user(None, None)
    };

    assert!(matches!(
        UserMapper::from_row(row),
        Err(UserMapperError::Domain(
            UserEntryError::InvalidPersonalIdentityNumber
        ))
    ));
}

#[test]
fn rejects_an_invalid_stored_email_instead_of_dropping_it() {
    assert!(matches!(
        UserMapper::from_row(stored_user(Some("invalid-email"), Some(PHONE))),
        Err(UserMapperError::Domain(UserEntryError::InvalidEmail))
    ));
}

#[test]
fn rejects_an_invalid_stored_phone_instead_of_dropping_it() {
    assert!(matches!(
        UserMapper::from_row(stored_user(Some(EMAIL), Some("invalid-phone"))),
        Err(UserMapperError::Domain(UserEntryError::InvalidPhone))
    ));
}

#[test]
fn rejects_an_unknown_stored_status_instead_of_defaulting_to_pending() {
    let row = UserRow {
        status: "unexpected-status".to_owned(),
        ..stored_user(None, None)
    };

    assert!(matches!(
        UserMapper::from_row(row),
        Err(UserMapperError::InvalidStatus)
    ));
}
