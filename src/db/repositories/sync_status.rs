use crate::db::models::SyncStatusRow;
use crate::error::SpartaResult;
use crate::models::SyncStatus;
use sqlx::PgPool;

#[derive(Clone)]
pub struct SyncStatusRepository {
    pool: PgPool,
}

impl SyncStatusRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn upsert(
        &self,
        system_name: &str,
        status: &str,
        error_message: Option<&str>,
        records_synced: i32,
        records_failed: i32,
    ) -> SpartaResult<SyncStatus> {
        let row = sqlx::query_as::<_, SyncStatusRow>(
            r#"
            INSERT INTO sync_status (system_name, status, last_sync_at, error_message, records_synced, records_failed)
            VALUES ($1, $2, NOW(), $3, $4, $5)
            ON CONFLICT (system_name)
            DO UPDATE SET
                status = EXCLUDED.status,
                last_sync_at = NOW(),
                error_message = EXCLUDED.error_message,
                records_synced = EXCLUDED.records_synced,
                records_failed = EXCLUDED.records_failed
            RETURNING id, system_name, status, last_sync_at, error_message, records_synced, records_failed, created_at, updated_at
            "#,
        )
        .bind(system_name)
        .bind(status)
        .bind(error_message)
        .bind(records_synced)
        .bind(records_failed)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }

    pub async fn get_by_system(&self, system_name: &str) -> SpartaResult<Option<SyncStatus>> {
        let row = sqlx::query_as::<_, SyncStatusRow>(
            r#"
            SELECT id, system_name, status, last_sync_at, error_message, records_synced, records_failed, created_at, updated_at
            FROM sync_status WHERE system_name = $1
            "#,
        )
        .bind(system_name)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(Into::into))
    }

    pub async fn list_all(&self) -> SpartaResult<Vec<SyncStatus>> {
        let rows = sqlx::query_as::<_, SyncStatusRow>(
            r#"
            SELECT id, system_name, status, last_sync_at, error_message, records_synced, records_failed, created_at, updated_at
            FROM sync_status
            ORDER BY system_name ASC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    pub async fn update_status(
        &self,
        system_name: &str,
        status: &str,
    ) -> SpartaResult<SyncStatus> {
        let row = sqlx::query_as::<_, SyncStatusRow>(
            r#"
            UPDATE sync_status
            SET status = $2
            WHERE system_name = $1
            RETURNING id, system_name, status, last_sync_at, error_message, records_synced, records_failed, created_at, updated_at
            "#,
        )
        .bind(system_name)
        .bind(status)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }
}
