use crate::db::models::BulkOperationRow;
use crate::error::SpartaResult;
use crate::models::BulkOperation;
use crate::types::{PaginatedResponse, Pagination};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
pub struct BulkOperationRepository {
    pool: PgPool,
}

impl BulkOperationRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(
        &self,
        operation_type: &str,
        parameters: &serde_json::Value,
        total_count: i32,
        user_id: &str,
    ) -> SpartaResult<BulkOperation> {
        let row = sqlx::query_as::<_, BulkOperationRow>(
            r#"
            INSERT INTO bulk_operations (operation_type, parameters, total_count, user_id)
            VALUES ($1, $2, $3, $4)
            RETURNING id, operation_type, parameters, total_count, success_count, failure_count, errors, user_id, started_at, completed_at
            "#,
        )
        .bind(operation_type)
        .bind(parameters)
        .bind(total_count)
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }

    pub async fn update(
        &self,
        id: Uuid,
        success_count: i32,
        failure_count: i32,
        errors: &serde_json::Value,
    ) -> SpartaResult<BulkOperation> {
        let row = sqlx::query_as::<_, BulkOperationRow>(
            r#"
            UPDATE bulk_operations
            SET success_count = $2,
                failure_count = $3,
                errors = $4,
                completed_at = NOW()
            WHERE id = $1
            RETURNING id, operation_type, parameters, total_count, success_count, failure_count, errors, user_id, started_at, completed_at
            "#,
        )
        .bind(id)
        .bind(success_count)
        .bind(failure_count)
        .bind(errors)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }

    pub async fn get_by_id(&self, id: Uuid) -> SpartaResult<Option<BulkOperation>> {
        let row = sqlx::query_as::<_, BulkOperationRow>(
            r#"
            SELECT id, operation_type, parameters, total_count, success_count, failure_count, errors, user_id, started_at, completed_at
            FROM bulk_operations WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(Into::into))
    }

    pub async fn list(
        &self,
        pagination: &Pagination,
    ) -> SpartaResult<PaginatedResponse<BulkOperation>> {
        let total_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM bulk_operations")
            .fetch_one(&self.pool)
            .await?;

        let rows = sqlx::query_as::<_, BulkOperationRow>(
            r#"
            SELECT id, operation_type, parameters, total_count, success_count, failure_count, errors, user_id, started_at, completed_at
            FROM bulk_operations
            ORDER BY started_at DESC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(pagination.limit as i64)
        .bind(pagination.offset as i64)
        .fetch_all(&self.pool)
        .await?;

        let items: Vec<BulkOperation> = rows.into_iter().map(Into::into).collect();
        let has_more = (pagination.offset as i64 + items.len() as i64) < total_count;

        Ok(PaginatedResponse {
            items,
            total_count,
            has_more,
        })
    }
}
