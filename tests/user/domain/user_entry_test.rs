use fuf::user::domain::{User, UserId, UserStatus};

const PERSONAL_IDENTITY_NUMBER: &str = "synthetic-personal-identity-number";
const EMAIL: &str = "user@example.test";
const UPDATED_EMAIL: &str = "updated@example.test";
const PHONE: &str = "+46123456789";
const UPDATED_PHONE: &str = "+46987654321";

#[test]
fn creates_a_pending_profile_with_its_own_id_and_no_contact_details() {
    let id = UserId::new("user-1");
    let user = User::new(id.clone(), PERSONAL_IDENTITY_NUMBER);

    assert_pending_profile(&user, &id, None, None);
}

#[test]
fn allows_an_email_without_a_phone() {
    let id = UserId::new("user-1");
    let mut user = User::new(id.clone(), PERSONAL_IDENTITY_NUMBER);

    user.update_contact_details(Some(EMAIL), None).unwrap();

    assert_pending_profile(&user, &id, Some(EMAIL), None);
}

#[test]
fn allows_a_phone_without_an_email() {
    let id = UserId::new("user-1");
    let mut user = User::new(id.clone(), PERSONAL_IDENTITY_NUMBER);

    user.update_contact_details(None, Some(PHONE)).unwrap();

    assert_pending_profile(&user, &id, None, Some(PHONE));
}

#[test]
fn adding_both_contact_details_does_not_activate_the_profile() {
    let id = UserId::new("user-1");
    let mut user = User::new(id.clone(), PERSONAL_IDENTITY_NUMBER);

    user.update_contact_details(Some(EMAIL), Some(PHONE))
        .unwrap();

    assert_pending_profile(&user, &id, Some(EMAIL), Some(PHONE));
}

#[test]
fn replaces_existing_contact_details_without_changing_identity_or_status() {
    let id = UserId::new("user-1");
    let mut user = User::new(id.clone(), PERSONAL_IDENTITY_NUMBER);
    user.update_contact_details(Some(EMAIL), Some(PHONE))
        .unwrap();

    user.update_contact_details(Some(UPDATED_EMAIL), Some(PHONE))
        .unwrap();
    assert_pending_profile(&user, &id, Some(UPDATED_EMAIL), Some(PHONE));

    user.update_contact_details(Some(UPDATED_EMAIL), Some(UPDATED_PHONE))
        .unwrap();
    assert_pending_profile(&user, &id, Some(UPDATED_EMAIL), Some(UPDATED_PHONE));
}

fn assert_pending_profile(user: &User, id: &UserId, email: Option<&str>, phone: Option<&str>) {
    assert_eq!(user.id(), id);
    assert_eq!(user.personal_identity_number(), PERSONAL_IDENTITY_NUMBER);
    assert_eq!(user.status(), UserStatus::Pending);
    assert_eq!(user.email(), email);
    assert_eq!(user.phone(), phone);
}
