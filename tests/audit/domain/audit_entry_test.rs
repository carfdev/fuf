use fuf::audit::domain::{AuditEntry, AuditEntryError, AuditSubject};

#[test]
fn records_the_actor_and_operation_without_a_correction_reason() {
    let entry = AuditEntry::record("operator-1", "approve_expense").unwrap();

    assert_eq!(entry.actor(), "operator-1");
    assert_eq!(entry.operation(), "approve_expense");
    assert_eq!(entry.correction_reason(), None);
    assert!(entry.subject().is_none());
}

#[test]
fn records_the_correcting_actor_reason_and_subject_without_rewriting_the_original() {
    let original = AuditEntry::record("operator-1", "approve_expense").unwrap();
    let subject = AuditSubject::new("expense", "exp-42").unwrap();
    let correction =
        AuditEntry::record_correction("admin-2", original.operation(), "Wrong receipt", subject)
            .unwrap();

    assert_eq!(correction.actor(), "admin-2");
    assert_eq!(correction.operation(), "approve_expense");
    assert_eq!(correction.correction_reason(), Some("Wrong receipt"));
    let subject = correction.subject().unwrap();
    assert_eq!(subject.subject_type(), "expense");
    assert_eq!(subject.subject_id(), "exp-42");
    assert_eq!(original.actor(), "operator-1");
    assert_eq!(original.operation(), "approve_expense");
    assert_eq!(original.correction_reason(), None);
    assert!(original.subject().is_none());
}

#[test]
fn rejects_an_operation_without_an_actor_or_operation_name() {
    for blank in ["", " \t\n"] {
        assert_eq!(
            AuditEntry::record(blank, "approve_expense").unwrap_err(),
            AuditEntryError::BlankActor
        );
        assert!(AuditEntry::record("operator-1", blank).is_err());
    }
}

#[test]
fn rejects_a_correction_without_an_actor_operation_or_reason() {
    let subject = || AuditSubject::new("expense", "exp-42").unwrap();
    for blank in ["", " \t\n"] {
        assert_eq!(
            AuditEntry::record_correction(blank, "approve_expense", "Wrong receipt", subject())
                .unwrap_err(),
            AuditEntryError::BlankActor
        );
        assert_eq!(
            AuditEntry::record_correction("admin-2", blank, "Wrong receipt", subject())
                .unwrap_err(),
            AuditEntryError::BlankOperation
        );
        assert_eq!(
            AuditEntry::record_correction("admin-2", "approve_expense", blank, subject())
                .unwrap_err(),
            AuditEntryError::BlankCorrectionReason
        );
    }
}

#[test]
fn rejects_a_subject_without_a_type_or_an_identifier() {
    for blank in ["", " \t\n"] {
        assert_eq!(
            AuditSubject::new(blank, "exp-42").unwrap_err(),
            AuditEntryError::BlankSubjectType
        );
        assert_eq!(
            AuditSubject::new("expense", blank).unwrap_err(),
            AuditEntryError::BlankSubjectId
        );
    }
}
