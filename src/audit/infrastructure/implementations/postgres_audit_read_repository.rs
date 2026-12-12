use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sqlx::{PgConnection, Row};

use crate::audit::application::audit_query::{AuditCursor, AuditQuery, AuditRecord};
use crate::audit::application::repositories::{AuditReadRepository, AuditReadRepositoryError};
use crate::shared::application::pagination::{CursorPage, CursorPageRequest};

use super::super::mappers::{AuditEntryMapper, AuditEntryRow};

const LIST_AUDIT_ENTRIES: &str = "
    SELECT id, (EXTRACT(EPOCH FROM recorded_at) * 1000000)::bigint AS recorded_micros,
           actor, operation, correction_reason, subject_type, subject_id
    FROM public.audit_entries
    WHERE ($1::text IS NULL OR actor = $1)
      AND ($2::text IS NULL OR operation = $2)
      AND ($3::text IS NULL OR (subject_type, subject_id) = ($3, $4::text))
      AND ($5::text IS NULL OR recorded_at >= TIMESTAMPTZ 'epoch' + $5::text::interval)
      AND ($6::text IS NULL OR recorded_at < TIMESTAMPTZ 'epoch' + $6::text::interval)
      AND ($7::text IS NULL OR (recorded_at, id) < (TIMESTAMPTZ 'epoch' + $7::text::interval, $8::bigint))
    ORDER BY recorded_at DESC, id DESC
    LIMIT $9::bigint";

pub struct PostgresAuditReadRepository<'a> {
    connection: &'a mut PgConnection,
}

impl<'a> PostgresAuditReadRepository<'a> {
    pub fn new(connection: &'a mut PgConnection) -> Self {
        Self { connection }
    }
}

impl AuditReadRepository for PostgresAuditReadRepository<'_> {
    async fn list(
        &mut self,
        query: AuditQuery,
        page: CursorPageRequest<AuditCursor>,
    ) -> Result<CursorPage<AuditRecord, AuditCursor>, AuditReadRepositoryError> {
        let fetch_limit = i64::try_from(page.limit())
            .ok()
            .and_then(|limit| limit.checked_add(1))
            .ok_or(AuditReadRepositoryError)?;
        let subject = query.subject.as_ref();
        let cursor = page.cursor();
        let mut rows = sqlx::query(LIST_AUDIT_ENTRIES)
            .bind(query.actor.as_deref())
            .bind(query.operation.as_deref())
            .bind(subject.map(|subject| subject.subject_type()))
            .bind(subject.map(|subject| subject.subject_id()))
            .bind(query.recorded_from.map(epoch_interval).transpose()?)
            .bind(query.recorded_before.map(epoch_interval).transpose()?)
            .bind(
                cursor
                    .map(|cursor| epoch_interval(cursor.recorded_at))
                    .transpose()?,
            )
            .bind(cursor.map(|cursor| cursor.id))
            .bind(fetch_limit)
            .fetch_all(&mut *self.connection)
            .await
            .map_err(|_| AuditReadRepositoryError)?;

        let has_more = rows.len() > page.limit();
        rows.truncate(page.limit());
        let items: Vec<_> = rows.into_iter().map(to_record).collect::<Result<_, _>>()?;
        let next_cursor = if has_more {
            items.last().map(|record| AuditCursor {
                recorded_at: record.recorded_at,
                id: record.id,
            })
        } else {
            None
        };

        Ok(CursorPage { items, next_cursor })
    }
}

fn to_record(row: sqlx::postgres::PgRow) -> Result<AuditRecord, AuditReadRepositoryError> {
    let decode_error = |_| AuditReadRepositoryError;
    let payload = AuditEntryRow {
        actor: row.try_get("actor").map_err(decode_error)?,
        operation: row.try_get("operation").map_err(decode_error)?,
        correction_reason: row.try_get("correction_reason").map_err(decode_error)?,
        subject_type: row.try_get("subject_type").map_err(decode_error)?,
        subject_id: row.try_get("subject_id").map_err(decode_error)?,
    };
    let micros: i64 = row.try_get("recorded_micros").map_err(decode_error)?;
    let elapsed = Duration::from_micros(micros.unsigned_abs());
    let recorded_at = if micros >= 0 {
        UNIX_EPOCH.checked_add(elapsed)
    } else {
        UNIX_EPOCH.checked_sub(elapsed)
    }
    .ok_or(AuditReadRepositoryError)?;

    Ok(AuditRecord {
        id: row.try_get("id").map_err(decode_error)?,
        recorded_at,
        entry: AuditEntryMapper::from_row(payload).map_err(|_| AuditReadRepositoryError)?,
    })
}

fn epoch_interval(time: SystemTime) -> Result<String, AuditReadRepositoryError> {
    // Both half-open date bounds round up to the next stored microsecond.
    // Returned cursors are already aligned. No floating-point epoch conversion is needed.
    let micros = match time.duration_since(UNIX_EPOCH) {
        Ok(duration) => duration.as_nanos().div_ceil(1_000) as i128,
        Err(error) => -(error.duration().as_micros() as i128),
    };
    let micros = i64::try_from(micros).map_err(|_| AuditReadRepositoryError)?;
    Ok(format!("{micros} microseconds"))
}
