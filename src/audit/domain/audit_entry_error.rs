#[derive(Debug, PartialEq, Eq)]
pub enum AuditEntryError {
    BlankActor,
    BlankOperation,
    BlankCorrectionReason,
    BlankSubjectType,
    BlankSubjectId,
    IncompleteSubject,
    MissingCorrectionSubject,
}
