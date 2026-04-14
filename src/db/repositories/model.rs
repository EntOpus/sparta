use crate::db::models::ModelRow;
use crate::error::SpartaResult;
use crate::models::Model;
use crate::types::{ModelFilter, PaginatedResponse, Pagination};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
pub struct ModelRepository {
    pool: PgPool,
}

impl ModelRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(
        &self,
        name: &str,
        manufacturer: &str,
        revision: Option<i32>,
        category: Option<&str>,
        metadata: &serde_json::Value,
    ) -> SpartaResult<Model> {
        let row = sqlx::query_as::<_, ModelRow>(
            r#"
            INSERT INTO models (name, manufacturer, revision, category, metadata)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id, name, manufacturer, revision, category, metadata, created_at, updated_at
            "#,
        )
        .bind(name)
        .bind(manufacturer)
        .bind(revision)
        .bind(category)
        .bind(metadata)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }

    pub async fn get_by_id(&self, id: Uuid) -> SpartaResult<Option<Model>> {
        let row = sqlx::query_as::<_, ModelRow>(
            "SELECT id, name, manufacturer, revision, category, metadata, created_at, updated_at FROM models WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(Into::into))
    }

    pub async fn update(
        &self,
        id: Uuid,
        name: Option<&str>,
        manufacturer: Option<&str>,
        revision: Option<i32>,
        category: Option<&str>,
        metadata: Option<&serde_json::Value>,
    ) -> SpartaResult<Model> {
        let row = sqlx::query_as::<_, ModelRow>(
            r#"
            UPDATE models
            SET name = COALESCE($2, name),
                manufacturer = COALESCE($3, manufacturer),
                revision = COALESCE($4, revision),
                category = COALESCE($5, category),
                metadata = COALESCE($6, metadata)
            WHERE id = $1
            RETURNING id, name, manufacturer, revision, category, metadata, created_at, updated_at
            "#,
        )
        .bind(id)
        .bind(name)
        .bind(manufacturer)
        .bind(revision)
        .bind(category)
        .bind(metadata)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }

    pub async fn list(
        &self,
        filter: &ModelFilter,
        pagination: &Pagination,
    ) -> SpartaResult<PaginatedResponse<Model>> {
        let mut conditions = vec![];
        if let Some(ref mfr) = filter.manufacturer {
            conditions.push(format!(
                "manufacturer = '{}'",
                mfr.replace('\'', "''")
            ));
        }
        if let Some(ref cat) = filter.category {
            conditions.push(format!("category = '{}'", cat.replace('\'', "''")));
        }
        if let Some(year) = filter.revision {
            conditions.push(format!("revision = {}", year));
        }

        let where_clause = if conditions.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", conditions.join(" AND "))
        };

        let count_query = format!("SELECT COUNT(*) FROM models {}", where_clause);
        let total_count: i64 = sqlx::query_scalar(&count_query)
            .fetch_one(&self.pool)
            .await?;

        let data_query = format!(
            r#"
            SELECT id, name, manufacturer, revision, category, metadata, created_at, updated_at
            FROM models
            {}
            ORDER BY name ASC
            LIMIT $1 OFFSET $2
            "#,
            where_clause
        );

        let rows = sqlx::query_as::<_, ModelRow>(&data_query)
            .bind(pagination.limit as i64)
            .bind(pagination.offset as i64)
            .fetch_all(&self.pool)
            .await?;

        let items: Vec<Model> = rows.into_iter().map(Into::into).collect();
        let has_more = (pagination.offset as i64 + items.len() as i64) < total_count;

        Ok(PaginatedResponse {
            items,
            total_count,
            has_more,
        })
    }
}
