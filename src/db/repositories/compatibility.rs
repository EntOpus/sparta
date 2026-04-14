use crate::db::models::CompatibilityRow;
use crate::error::{SpartaError, SpartaResult};
use crate::models::Compatibility;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
pub struct CompatibilityRepository {
    pool: PgPool,
}

impl CompatibilityRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn add(
        &self,
        spare_part_id: Uuid,
        model_id: Uuid,
        applicable_revisions: Option<&[String]>,
        notes: Option<&str>,
    ) -> SpartaResult<Compatibility> {
        let row = sqlx::query_as::<_, CompatibilityRow>(
            r#"
            INSERT INTO spare_part_compatibility (spare_part_id, model_id, applicable_revisions, notes)
            VALUES ($1, $2, $3, $4)
            RETURNING id, spare_part_id, model_id, applicable_revisions, notes, created_at, updated_at
            "#,
        )
        .bind(spare_part_id)
        .bind(model_id)
        .bind(applicable_revisions)
        .bind(notes)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match &e {
            sqlx::Error::Database(db_err)
                if db_err.constraint()
                    == Some("spare_part_compatibility_spare_part_id_model_id_key") =>
            {
                SpartaError::DuplicateCompatibility {
                    spare_part_id: spare_part_id.to_string(),
                    model_id: model_id.to_string(),
                }
            }
            _ => SpartaError::from(e),
        })?;

        Ok(row.into())
    }

    pub async fn remove(&self, id: Uuid) -> SpartaResult<()> {
        let result = sqlx::query("DELETE FROM spare_part_compatibility WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(SpartaError::CompatibilityNotFound {
                id: id.to_string(),
            });
        }

        Ok(())
    }

    pub async fn get_by_id(&self, id: Uuid) -> SpartaResult<Option<Compatibility>> {
        let row = sqlx::query_as::<_, CompatibilityRow>(
            r#"
            SELECT id, spare_part_id, model_id, applicable_revisions, notes, created_at, updated_at
            FROM spare_part_compatibility WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(Into::into))
    }

    pub async fn get_by_spare_part(&self, spare_part_id: Uuid) -> SpartaResult<Vec<Compatibility>> {
        let rows = sqlx::query_as::<_, CompatibilityRow>(
            r#"
            SELECT id, spare_part_id, model_id, applicable_revisions, notes, created_at, updated_at
            FROM spare_part_compatibility WHERE spare_part_id = $1
            ORDER BY created_at ASC
            "#,
        )
        .bind(spare_part_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    pub async fn get_by_model(&self, model_id: Uuid) -> SpartaResult<Vec<Compatibility>> {
        let rows = sqlx::query_as::<_, CompatibilityRow>(
            r#"
            SELECT id, spare_part_id, model_id, applicable_revisions, notes, created_at, updated_at
            FROM spare_part_compatibility WHERE model_id = $1
            ORDER BY created_at ASC
            "#,
        )
        .bind(model_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }
}
