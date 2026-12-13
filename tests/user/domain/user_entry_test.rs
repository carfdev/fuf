use fuf::user::domain::{User, UserEntryError, UserId, UserStatus};

const USER_ID: &str = "3b241101-e2bb-4255-8caf-4136c566a962";
// Published Skatteverket test number (SKV 263, edition 26, section 3).
const PERSONAL_IDENTITY_NUMBER: &str = "193704297450";
const EMAIL: &str = "user+profile@example.test";
const UPDATED_EMAIL: &str = "updated@example.test";
const PHONE: &str = "+12025550123";
const UPDATED_PHONE: &str = "+12025550124";

#[test]
fn creates_a_pending_profile_with_its_own_id_and_no_contact_details() {
    let id = UserId::new(USER_ID).unwrap();
    let user = User::new(id.clone(), PERSONAL_IDENTITY_NUMBER).unwrap();

    assert_pending_profile(&user, &id, None, None);
}

#[test]
fn rejects_ids_that_are_not_uuid_v4() {
    for invalid_id in [
        "not-a-uuid",
        "3b241101-e2bb-1255-8caf-4136c566a962",
        "3b241101-e2bb-4255-7caf-4136c566a962",
    ] {
        assert_eq!(
            UserId::new(invalid_id).err(),
            Some(UserEntryError::InvalidUserId),
            "accepted a malformed UUID, non-v4 UUID, or UUID with the wrong variant"
        );
    }
}

#[test]
fn compares_uuid_ids_by_value_regardless_of_hex_case() {
    let lowercase = UserId::new(USER_ID).unwrap();
    let uppercase = UserId::new(&USER_ID.to_ascii_uppercase()).unwrap();

    assert_eq!(lowercase, uppercase);
}

#[test]
fn rejects_personal_identity_numbers_that_are_not_twelve_ascii_digits() {
    let id = UserId::new(USER_ID).unwrap();

    for (case, input) in [
        ("ten digits", "3704297450"),
        ("eleven digits", "19370429745"),
        ("thirteen digits", "1937042974500"),
        ("separator", "19370429-7450"),
        ("letter", "19370429745X"),
        ("non-ASCII digit", "１９3704297450"),
    ] {
        assert_eq!(
            User::new(id.clone(), input).err(),
            Some(UserEntryError::InvalidPersonalIdentityNumber),
            "failed to reject input with {case}"
        );
    }
}

#[test]
fn rejects_a_twelve_digit_personal_identity_number_with_an_invalid_checksum() {
    let id = UserId::new(USER_ID).unwrap();

    assert_eq!(
        User::new(id, "193704297451").err(),
        Some(UserEntryError::InvalidPersonalIdentityNumber)
    );
}

#[test]
fn rejects_numbers_with_valid_checksums_but_no_valid_calendar_date() {
    let id = UserId::new(USER_ID).unwrap();

    for input in ["000000000000", "193702307459", "193704897457"] {
        assert_eq!(
            User::new(id.clone(), input).err(),
            Some(UserEntryError::InvalidPersonalIdentityNumber)
        );
    }
}

#[test]
fn allows_an_email_without_a_phone() {
    let id = UserId::new(USER_ID).unwrap();
    let mut user = User::new(id.clone(), PERSONAL_IDENTITY_NUMBER).unwrap();

    user.update_contact_details(Some(EMAIL), None).unwrap();

    assert_pending_profile(&user, &id, Some(EMAIL), None);
}

#[test]
fn allows_a_phone_without_an_email() {
    let id = UserId::new(USER_ID).unwrap();
    let mut user = User::new(id.clone(), PERSONAL_IDENTITY_NUMBER).unwrap();

    user.update_contact_details(None, Some(PHONE)).unwrap();

    assert_pending_profile(&user, &id, None, Some(PHONE));
}

#[test]
fn adding_both_contact_details_does_not_activate_the_profile() {
    let id = UserId::new(USER_ID).unwrap();
    let mut user = User::new(id.clone(), PERSONAL_IDENTITY_NUMBER).unwrap();

    user.update_contact_details(Some(EMAIL), Some(PHONE))
        .unwrap();

    assert_pending_profile(&user, &id, Some(EMAIL), Some(PHONE));
}

#[test]
fn replaces_existing_contact_details_without_changing_identity_or_status() {
    let id = UserId::new(USER_ID).unwrap();
    let mut user = User::new(id.clone(), PERSONAL_IDENTITY_NUMBER).unwrap();
    user.update_contact_details(Some(EMAIL), Some(PHONE))
        .unwrap();

    user.update_contact_details(Some(UPDATED_EMAIL), Some(PHONE))
        .unwrap();
    assert_pending_profile(&user, &id, Some(UPDATED_EMAIL), Some(PHONE));

    user.update_contact_details(Some(UPDATED_EMAIL), Some(UPDATED_PHONE))
        .unwrap();
    assert_pending_profile(&user, &id, Some(UPDATED_EMAIL), Some(UPDATED_PHONE));
}

#[test]
fn rejects_invalid_email_without_applying_either_contact_update() {
    let id = UserId::new(USER_ID).unwrap();
    let mut user = User::new(id.clone(), PERSONAL_IDENTITY_NUMBER).unwrap();
    user.update_contact_details(Some(EMAIL), Some(PHONE))
        .unwrap();

    for email in [
        "",
        "user.example.test",
        "@example.test",
        "user@",
        "user@@example.test",
        "user..name@example.test",
        "user@-example.test",
    ] {
        assert_eq!(
            user.update_contact_details(Some(email), Some(UPDATED_PHONE)),
            Err(UserEntryError::InvalidEmail)
        );
        assert_pending_profile(&user, &id, Some(EMAIL), Some(PHONE));
    }
}

#[test]
fn rejects_invalid_phone_without_applying_either_contact_update() {
    let id = UserId::new(USER_ID).unwrap();
    let mut user = User::new(id.clone(), PERSONAL_IDENTITY_NUMBER).unwrap();
    user.update_contact_details(Some(EMAIL), Some(PHONE))
        .unwrap();

    for phone in [
        "",
        "+",
        "+1",
        "+02025550123",
        "not-a-phone-number",
        "+12025550123456789",
    ] {
        assert_eq!(
            user.update_contact_details(Some(UPDATED_EMAIL), Some(phone)),
            Err(UserEntryError::InvalidPhone)
        );
        assert_pending_profile(&user, &id, Some(EMAIL), Some(PHONE));
    }
}

fn assert_pending_profile(user: &User, id: &UserId, email: Option<&str>, phone: Option<&str>) {
    assert_eq!(user.id(), id);
    assert_eq!(user.personal_identity_number(), PERSONAL_IDENTITY_NUMBER);
    assert_eq!(user.status(), UserStatus::Pending);
    assert_eq!(user.email(), email);
    assert_eq!(user.phone(), phone);
}
