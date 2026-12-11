use fuf::audit::domain::{AuditEntry, AuditEntryError, AuditSubject};
use fuf::audit::infrastructure::mappers::{AuditEntryMapper, AuditEntryRow};

#[test]
fn round_trips_an_ordinary_entry_without_creating_a_correction_reason() {
    let entry = AuditEntry::record("operator-1", "approve_expense").unwrap();

    let row = AuditEntryMapper::to_row(&entry);

    assert_eq!(row.actor, "operator-1");
    assert_eq!(row.operation, "approve_expense");
    assert_eq!(row.correction_reason, None);
    assert_eq!(row.subject_type, None);
    assert_eq!(row.subject_id, None);

    let restored = AuditEntryMapper::from_row(row).unwrap();
    assert_eq!(restored.actor(), entry.actor());
    assert_eq!(restored.operation(), entry.operation());
    assert_eq!(restored.correction_reason(), entry.correction_reason());
    assert!(restored.subject().is_none());
}

#[test]
fn round_trips_a_correction_without_normalizing_its_data() {
    let reason = " Incorrect receipt: kvitto från Örebro. ";
    let subject = AuditSubject::new("expense", "exp-42").unwrap();
    let entry =
        AuditEntry::record_correction("admin-2", "approve_expense", reason, subject).unwrap();

    let row = AuditEntryMapper::to_row(&entry);

    assert_eq!(row.actor, "admin-2");
    assert_eq!(row.operation, "approve_expense");
    assert_eq!(row.correction_reason.as_deref(), Some(reason));
    assert_eq!(row.subject_type.as_deref(), Some("expense"));
    assert_eq!(row.subject_id.as_deref(), Some("exp-42"));

    let restored = AuditEntryMapper::from_row(row).unwrap();
    assert_eq!(restored.actor(), entry.actor());
    assert_eq!(restored.operation(), entry.operation());
    assert_eq!(restored.correction_reason(), entry.correction_reason());
    let subject = restored.subject().unwrap();
    assert_eq!(subject.subject_type(), "expense");
    assert_eq!(subject.subject_id(), "exp-42");
}

#[test]
fn round_trips_an_ordinary_entry_about_a_business_record() {
    let subject = AuditSubject::new("expense", "exp-42").unwrap();
    let entry = AuditEntry::record_for_subject("operator-1", "approve_expense", subject).unwrap();

    let row = AuditEntryMapper::to_row(&entry);
    assert_eq!(row.correction_reason, None);
    assert_eq!(row.subject_type.as_deref(), Some("expense"));
    assert_eq!(row.subject_id.as_deref(), Some("exp-42"));

    let restored = AuditEntryMapper::from_row(row).unwrap();
    assert_eq!(restored.correction_reason(), None);
    let subject = restored.subject().unwrap();
    assert_eq!(subject.subject_type(), "expense");
    assert_eq!(subject.subject_id(), "exp-42");
}

#[test]
fn rejects_stored_entries_with_a_blank_actor_or_operation() {
    for blank in ["", " \t\n"] {
        let missing_actor = AuditEntryRow {
            actor: blank.into(),
            operation: "approve_expense".into(),
            correction_reason: None,
            subject_type: None,
            subject_id: None,
        };
        let missing_operation = AuditEntryRow {
            actor: "operator-1".into(),
            operation: blank.into(),
            correction_reason: None,
            subject_type: None,
            subject_id: None,
        };

        assert_eq!(
            AuditEntryMapper::from_row(missing_actor).unwrap_err(),
            AuditEntryError::BlankActor
        );
        assert_eq!(
            AuditEntryMapper::from_row(missing_operation).unwrap_err(),
            AuditEntryError::BlankOperation
        );
    }
}

#[test]
fn rejects_a_blank_correction_reason_instead_of_treating_it_as_absent() {
    for blank in ["", " \t\n"] {
        let row = AuditEntryRow {
            actor: "admin-2".into(),
            operation: "approve_expense".into(),
            correction_reason: Some(blank.into()),
            subject_type: Some("expense".into()),
            subject_id: Some("exp-42".into()),
        };

        assert_eq!(
            AuditEntryMapper::from_row(row).unwrap_err(),
            AuditEntryError::BlankCorrectionReason
        );
    }
}

#[test]
fn rejects_a_stored_correction_without_a_subject() {
    let row = AuditEntryRow {
        actor: "admin-2".into(),
        operation: "approve_expense".into(),
        correction_reason: Some("Wrong receipt".into()),
        subject_type: None,
        subject_id: None,
    };

    assert_eq!(
        AuditEntryMapper::from_row(row).unwrap_err(),
        AuditEntryError::MissingCorrectionSubject
    );
}

#[test]
fn rejects_a_stored_subject_with_only_one_of_its_fields() {
    for (subject_type, subject_id) in [(Some("expense"), None), (None, Some("exp-42"))] {
        let row = AuditEntryRow {
            actor: "operator-1".into(),
            operation: "approve_expense".into(),
            correction_reason: None,
            subject_type: subject_type.map(str::to_owned),
            subject_id: subject_id.map(str::to_owned),
        };

        assert_eq!(
            AuditEntryMapper::from_row(row).unwrap_err(),
            AuditEntryError::IncompleteSubject
        );
    }
}
