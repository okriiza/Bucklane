use sqlx::sqlite::SqliteRow;
use sqlx::{Row, SqlitePool};

use crate::domain::transfer::{StoredTransfer, TransferDirection, TransferSource, TransferStatus};
use crate::errors::AppError;

macro_rules! columns {
    () => {
        "id, connection_id, connection_name_snapshot, direction, bucket, object_key, local_path, \
         bytes_total, bytes_transferred, status, retry_count, error_code, error_message, \
         multipart_upload_id, overwrite, resume_etag, resume_offset, created_at, started_at, \
         completed_at, source_connection_id, source_connection_name_snapshot, source_bucket, \
         source_key, source_delete_after_copy"
    };
}

/// A multipart part already stored by the provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredPart {
    pub number: i32,
    pub etag: String,
    pub size: i64,
}

/// How many transfers the panel shows; older history stays in the database.
const LIST_LIMIT: i64 = 500;

#[derive(Clone)]
pub struct TransferRepository {
    pool: SqlitePool,
}

impl TransferRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn insert(&self, t: &StoredTransfer) -> Result<(), AppError> {
        sqlx::query(concat!(
            "INSERT INTO transfers (",
            columns!(),
            ") VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
        ))
        .bind(&t.id)
        .bind(&t.connection_id)
        .bind(&t.connection_name_snapshot)
        .bind(t.direction.as_db_str())
        .bind(&t.bucket)
        .bind(&t.object_key)
        .bind(&t.local_path)
        .bind(t.bytes_total)
        .bind(t.bytes_transferred)
        .bind(t.status.as_db_str())
        .bind(t.retry_count)
        .bind(&t.error_code)
        .bind(&t.error_message)
        .bind(&t.multipart_upload_id)
        .bind(t.overwrite)
        .bind(&t.resume_etag)
        .bind(t.resume_offset)
        .bind(&t.created_at)
        .bind(&t.started_at)
        .bind(&t.completed_at)
        .bind(t.source.as_ref().and_then(|s| s.connection_id.as_deref()))
        .bind(
            t.source
                .as_ref()
                .map(|s| s.connection_name_snapshot.as_str()),
        )
        .bind(t.source.as_ref().map(|s| s.bucket.as_str()))
        .bind(t.source.as_ref().map(|s| s.key.as_str()))
        .bind(t.source.as_ref().is_some_and(|s| s.delete_after_copy))
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn get(&self, id: &str) -> Result<Option<StoredTransfer>, AppError> {
        let row = sqlx::query(concat!(
            "SELECT ",
            columns!(),
            " FROM transfers WHERE id = ?"
        ))
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        row.as_ref().map(from_row).transpose()
    }

    /// The newest transfers, plus every one still queued or running: a large
    /// queue must not drop out of the list.
    pub async fn list_recent(&self) -> Result<Vec<StoredTransfer>, AppError> {
        let rows = sqlx::query(concat!(
            "SELECT ",
            columns!(),
            " FROM transfers
              WHERE status IN ('QUEUED', 'RUNNING')
                 OR id IN (SELECT id FROM transfers ORDER BY created_at DESC LIMIT ?)
              ORDER BY created_at DESC"
        ))
        .bind(LIST_LIMIT)
        .fetch_all(&self.pool)
        .await?;
        rows.iter().map(from_row).collect()
    }

    /// Writes every mutable column. The transfer task is the only writer of a
    /// row while it runs, so whole-row updates cannot clobber each other.
    pub async fn update(&self, t: &StoredTransfer) -> Result<(), AppError> {
        sqlx::query(
            "UPDATE transfers SET
                bytes_total = ?, bytes_transferred = ?, status = ?, retry_count = ?,
                error_code = ?, error_message = ?, multipart_upload_id = ?, overwrite = ?,
                started_at = ?, completed_at = ?, object_key = ?, local_path = ?,
                resume_etag = ?, resume_offset = ?
             WHERE id = ?",
        )
        .bind(t.bytes_total)
        .bind(t.bytes_transferred)
        .bind(t.status.as_db_str())
        .bind(t.retry_count)
        .bind(&t.error_code)
        .bind(&t.error_message)
        .bind(&t.multipart_upload_id)
        .bind(t.overwrite)
        .bind(&t.started_at)
        .bind(&t.completed_at)
        .bind(&t.object_key)
        .bind(&t.local_path)
        .bind(&t.resume_etag)
        .bind(t.resume_offset)
        .bind(&t.id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Records a download checkpoint: `offset` bytes are fsynced to disk.
    pub async fn update_resume_offset(&self, id: &str, offset: i64) -> Result<(), AppError> {
        sqlx::query("UPDATE transfers SET resume_offset = ? WHERE id = ?")
            .bind(offset)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Failed (not paused) downloads that may have kept a temporary file;
    /// clearing history removes them, paused ones stay.
    /// Failed transfers the user did not pause; Clear history removes them.
    pub async fn failed_unpaused(&self) -> Result<Vec<StoredTransfer>, AppError> {
        let rows = sqlx::query(concat!(
            "SELECT ",
            columns!(),
            " FROM transfers WHERE status = 'FAILED' AND error_code IS NOT 'PAUSED'"
        ))
        .fetch_all(&self.pool)
        .await?;
        rows.iter().map(from_row).collect()
    }

    pub async fn update_progress(&self, id: &str, bytes: i64) -> Result<(), AppError> {
        sqlx::query("UPDATE transfers SET bytes_transferred = ? WHERE id = ?")
            .bind(bytes)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Records a stored part and counts it into the transfer's
    /// `resume_offset`, the bytes a resumed upload can skip.
    pub async fn add_part(
        &self,
        transfer_id: &str,
        part_number: i32,
        etag: &str,
        size: i64,
    ) -> Result<(), AppError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query(
            "INSERT INTO transfer_parts (id, transfer_id, part_number, etag, size_bytes)
             VALUES (?, ?, ?, ?, ?)
             ON CONFLICT (transfer_id, part_number) DO UPDATE SET etag = excluded.etag, size_bytes = excluded.size_bytes",
        )
        .bind(uuid::Uuid::now_v7().to_string())
        .bind(transfer_id)
        .bind(part_number)
        .bind(etag)
        .bind(size)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "UPDATE transfers SET resume_offset =
               (SELECT COALESCE(SUM(size_bytes), 0) FROM transfer_parts WHERE transfer_id = ?)
             WHERE id = ?",
        )
        .bind(transfer_id)
        .bind(transfer_id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Stored parts in ascending order.
    pub async fn parts(&self, transfer_id: &str) -> Result<Vec<StoredPart>, AppError> {
        let rows = sqlx::query(
            "SELECT part_number, etag, size_bytes FROM transfer_parts
             WHERE transfer_id = ? ORDER BY part_number",
        )
        .bind(transfer_id)
        .fetch_all(&self.pool)
        .await?;
        rows.iter()
            .map(|row| {
                Ok(StoredPart {
                    number: row.try_get("part_number")?,
                    etag: row.try_get("etag")?,
                    size: row.try_get("size_bytes")?,
                })
            })
            .collect()
    }

    /// Forgets the stored parts and the bytes they accounted for.
    pub async fn delete_parts(&self, transfer_id: &str) -> Result<(), AppError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("DELETE FROM transfer_parts WHERE transfer_id = ?")
            .bind(transfer_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE transfers SET resume_offset = 0 WHERE id = ?")
            .bind(transfer_id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Transfers left QUEUED or RUNNING by a previous session (TSD §9.2).
    pub async fn unfinished(&self) -> Result<Vec<StoredTransfer>, AppError> {
        let rows = sqlx::query(concat!(
            "SELECT ",
            columns!(),
            " FROM transfers WHERE status IN ('QUEUED', 'RUNNING')"
        ))
        .fetch_all(&self.pool)
        .await?;
        rows.iter().map(from_row).collect()
    }

    /// Canceled transfers whose multipart upload may still exist remotely.
    /// A failed one keeps its upload to resume.
    pub async fn with_orphaned_uploads(&self) -> Result<Vec<StoredTransfer>, AppError> {
        let rows = sqlx::query(concat!(
            "SELECT ",
            columns!(),
            " FROM transfers WHERE multipart_upload_id IS NOT NULL AND status = 'CANCELED'"
        ))
        .fetch_all(&self.pool)
        .await?;
        rows.iter().map(from_row).collect()
    }

    /// Removes finished history, keeping rows that still track a multipart
    /// upload awaiting cleanup. Returns the number of rows removed.
    pub async fn clear_history(&self) -> Result<u64, AppError> {
        let result = sqlx::query(
            "DELETE FROM transfers
             WHERE status IN ('COMPLETED', 'FAILED', 'CANCELED') AND multipart_upload_id IS NULL
               AND NOT (status = 'FAILED' AND error_code = 'PAUSED')",
        )
        .execute(&self.pool)
        .await?;
        Ok(result.rows_affected())
    }
}

fn from_row(row: &SqliteRow) -> Result<StoredTransfer, AppError> {
    let direction: String = row.try_get("direction")?;
    let status: String = row.try_get("status")?;
    let source_bucket: Option<String> = row.try_get("source_bucket")?;
    let source = match source_bucket {
        Some(bucket) => Some(TransferSource {
            connection_id: row.try_get("source_connection_id")?,
            connection_name_snapshot: row
                .try_get::<Option<String>, _>("source_connection_name_snapshot")?
                .unwrap_or_default(),
            bucket,
            key: row
                .try_get::<Option<String>, _>("source_key")?
                .unwrap_or_default(),
            delete_after_copy: row.try_get("source_delete_after_copy")?,
        }),
        None => None,
    };
    Ok(StoredTransfer {
        id: row.try_get("id")?,
        connection_id: row.try_get("connection_id")?,
        connection_name_snapshot: row.try_get("connection_name_snapshot")?,
        direction: TransferDirection::from_db_str(&direction)
            .ok_or_else(|| AppError::internal("Unknown transfer direction in database."))?,
        bucket: row.try_get("bucket")?,
        object_key: row.try_get("object_key")?,
        local_path: row.try_get("local_path")?,
        bytes_total: row.try_get("bytes_total")?,
        bytes_transferred: row.try_get("bytes_transferred")?,
        status: TransferStatus::from_db_str(&status)
            .ok_or_else(|| AppError::internal("Unknown transfer status in database."))?,
        retry_count: row.try_get("retry_count")?,
        error_code: row.try_get("error_code")?,
        error_message: row.try_get("error_message")?,
        multipart_upload_id: row.try_get("multipart_upload_id")?,
        overwrite: row.try_get("overwrite")?,
        resume_etag: row.try_get("resume_etag")?,
        resume_offset: row.try_get("resume_offset")?,
        source,
        created_at: row.try_get("created_at")?,
        started_at: row.try_get("started_at")?,
        completed_at: row.try_get("completed_at")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::test_pool;

    #[tokio::test]
    async fn list_keeps_every_queued_transfer() {
        let repo = TransferRepository::new(test_pool().await);
        let total = LIST_LIMIT + 20;
        for i in 0..total {
            // The oldest ten are still queued, beyond the limit.
            let status = if i < 10 {
                TransferStatus::Queued
            } else {
                TransferStatus::Completed
            };
            repo.insert(&StoredTransfer {
                id: format!("t{i:04}"),
                connection_id: None,
                connection_name_snapshot: "S3".into(),
                direction: TransferDirection::Upload,
                bucket: "b".into(),
                object_key: "k".into(),
                local_path: "/tmp/k".into(),
                bytes_total: None,
                bytes_transferred: 0,
                status,
                retry_count: 0,
                error_code: None,
                error_message: None,
                multipart_upload_id: None,
                overwrite: false,
                resume_etag: None,
                resume_offset: 0,
                source: None,
                created_at: format!("2026-12-28T00:00:00.{i:04}Z"),
                started_at: None,
                completed_at: None,
            })
            .await
            .unwrap();
        }

        let listed = repo.list_recent().await.unwrap();
        assert_eq!(listed.len() as i64, LIST_LIMIT + 10);
        assert_eq!(listed[0].id, format!("t{:04}", total - 1));
        assert_eq!(listed.last().unwrap().id, "t0000");
    }
}
