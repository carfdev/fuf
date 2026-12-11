pub struct AuditEntryRow {
    pub actor: String,
    pub operation: String,
    pub correction_reason: Option<String>,
    pub subject_type: Option<String>,
    pub subject_id: Option<String>,
}
