CREATE FUNCTION audit_text_is_nonblank(value text)
RETURNS boolean
LANGUAGE sql
IMMUTABLE
STRICT
-- Match the Unicode whitespace removed by Rust's str::trim without changing stored values.
RETURN pg_catalog.length(pg_catalog.btrim(
    value,
    U&'\0009\000A\000B\000C\000D\0020\0085\00A0\1680\2000\2001\2002\2003\2004\2005\2006\2007\2008\2009\200A\2028\2029\202F\205F\3000'
)) > 0;

CREATE TABLE audit_entries (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    recorded_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    actor text NOT NULL,
    operation text NOT NULL,
    correction_reason text,
    subject_type text,
    subject_id text,

    CONSTRAINT audit_entries_actor_nonblank CHECK (audit_text_is_nonblank(actor)),
    CONSTRAINT audit_entries_operation_nonblank CHECK (audit_text_is_nonblank(operation)),
    CONSTRAINT audit_entries_reason_nonblank CHECK (audit_text_is_nonblank(correction_reason)),
    CONSTRAINT audit_entries_subject_type_nonblank CHECK (audit_text_is_nonblank(subject_type)),
    CONSTRAINT audit_entries_subject_id_nonblank CHECK (audit_text_is_nonblank(subject_id)),
    CONSTRAINT audit_entries_subject_pair CHECK ((subject_type IS NULL) = (subject_id IS NULL)),
    CONSTRAINT audit_entries_correction_has_subject CHECK (
        correction_reason IS NULL OR subject_id IS NOT NULL
    )
);
