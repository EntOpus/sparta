use crate::db::models::BundleComponentRow;
use crate::error::{SpartaError, SpartaResult};
use crate::models::BundleComponent;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
pub struct BundleRepository {
    pool: PgPool,
}

impl BundleRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn add(
        &self,
        bundle_id: Uuid,
        component_id: Uuid,
        quantity: i32,
        is_optional: bool,
        notes: Option<&str>,
    ) -> SpartaResult<BundleComponent> {
        let row = sqlx::query_as::<_, BundleComponentRow>(
            r#"
            INSERT INTO bundle_components (bundle_id, component_id, quantity, is_optional, notes)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id, bundle_id, component_id, quantity, is_optional, notes, created_at, updated_at
            "#,
        )
        .bind(bundle_id)
        .bind(component_id)
        .bind(quantity)
        .bind(is_optional)
        .bind(notes)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match &e {
            sqlx::Error::Database(db_err) => {
                let constraint = db_err.constraint();
                if constraint == Some("bundle_components_bundle_id_component_id_key") {
                    SpartaError::DuplicateBundleComponent {
                        bundle_id: bundle_id.to_string(),
                        component_id: component_id.to_string(),
                    }
                } else if db_err.message().contains("Circular dependency") {
                    SpartaError::CircularDependency {
                        bundle_id: bundle_id.to_string(),
                    }
                } else if constraint == Some("bundle_components_check") {
                    SpartaError::ValidationError {
                        message: "Bundle cannot contain itself as a component".to_string(),
                    }
                } else {
                    SpartaError::from(e)
                }
            }
            _ => SpartaError::from(e),
        })?;

        Ok(row.into())
    }

    pub async fn remove(&self, id: Uuid) -> SpartaResult<()> {
        let result = sqlx::query("DELETE FROM bundle_components WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(SpartaError::BundleComponentNotFound {
                id: id.to_string(),
            });
        }

        Ok(())
    }

    pub async fn get_by_id(&self, id: Uuid) -> SpartaResult<Option<BundleComponent>> {
        let row = sqlx::query_as::<_, BundleComponentRow>(
            r#"
            SELECT id, bundle_id, component_id, quantity, is_optional, notes, created_at, updated_at
            FROM bundle_components WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(Into::into))
    }

    pub async fn get_by_bundle(&self, bundle_id: Uuid) -> SpartaResult<Vec<BundleComponent>> {
        let rows = sqlx::query_as::<_, BundleComponentRow>(
            r#"
            SELECT id, bundle_id, component_id, quantity, is_optional, notes, created_at, updated_at
            FROM bundle_components WHERE bundle_id = $1
            ORDER BY created_at ASC
            "#,
        )
        .bind(bundle_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }
}
