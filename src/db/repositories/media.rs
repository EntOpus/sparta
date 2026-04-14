use crate::db::models::MediaMetadataRow;
use crate::error::{SpartaError, SpartaResult};
use crate::models::MediaMetadata;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
pub struct MediaRepository {
    pool: PgPool,
}

impl MediaRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn add(
        &self,
        spare_part_id: Uuid,
        media_type: &str,
        url: &str,
        alt_text: Option<&serde_json::Value>,
        sort_order: i32,
        is_primary: bool,
        file_size: Option<i64>,
        mime_type: Option<&str>,
    ) -> SpartaResult<MediaMetadata> {
        let row = sqlx::query_as::<_, MediaMetadataRow>(
            r#"
            INSERT INTO media_metadata (spare_part_id, media_type, url, alt_text, sort_order, is_primary, file_size, mime_type)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING id, spare_part_id, media_type, url, alt_text, sort_order, is_primary, file_size, mime_type, created_at, updated_at
            "#,
        )
        .bind(spare_part_id)
        .bind(media_type)
        .bind(url)
        .bind(alt_text)
        .bind(sort_order)
        .bind(is_primary)
        .bind(file_size)
        .bind(mime_type)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }

    pub async fn remove(&self, id: Uuid) -> SpartaResult<()> {
        let result = sqlx::query("DELETE FROM media_metadata WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(SpartaError::MediaNotFound {
                id: id.to_string(),
            });
        }

        Ok(())
    }

    pub async fn get_by_id(&self, id: Uuid) -> SpartaResult<Option<MediaMetadata>> {
        let row = sqlx::query_as::<_, MediaMetadataRow>(
            r#"
            SELECT id, spare_part_id, media_type, url, alt_text, sort_order, is_primary, file_size, mime_type, created_at, updated_at
            FROM media_metadata WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(Into::into))
    }

    pub async fn get_by_spare_part(
        &self,
        spare_part_id: Uuid,
    ) -> SpartaResult<Vec<MediaMetadata>> {
        let rows = sqlx::query_as::<_, MediaMetadataRow>(
            r#"
            SELECT id, spare_part_id, media_type, url, alt_text, sort_order, is_primary, file_size, mime_type, created_at, updated_at
            FROM media_metadata WHERE spare_part_id = $1
            ORDER BY sort_order ASC, created_at ASC
            "#,
        )
        .bind(spare_part_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    pub async fn set_primary(&self, id: Uuid) -> SpartaResult<MediaMetadata> {
        // Get the media to find its spare_part_id
        let media = self
            .get_by_id(id)
            .await?
            .ok_or_else(|| SpartaError::MediaNotFound {
                id: id.to_string(),
            })?;

        // Transaction: unset current primary, set new primary
        let mut tx = self.pool.begin().await?;

        sqlx::query(
            "UPDATE media_metadata SET is_primary = FALSE WHERE spare_part_id = $1 AND is_primary = TRUE",
        )
        .bind(media.spare_part_id)
        .execute(&mut *tx)
        .await?;

        let row = sqlx::query_as::<_, MediaMetadataRow>(
            r#"
            UPDATE media_metadata SET is_primary = TRUE WHERE id = $1
            RETURNING id, spare_part_id, media_type, url, alt_text, sort_order, is_primary, file_size, mime_type, created_at, updated_at
            "#,
        )
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(row.into())
    }
}
