use std::collections::HashMap;

use crate::db::models::SparePartRow;
use crate::error::{SpartaError, SpartaResult};
use crate::models::SparePart;
use crate::types::{PaginatedResponse, Pagination, SparePartFilter, SortOptions, SortDirection};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
pub struct SparePartRepository {
    pool: PgPool,
}

impl SparePartRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn create(
        &self,
        part_number: &str,
        name: &serde_json::Value,
        description: &serde_json::Value,
        category: &str,
        subcategory: Option<&str>,
        is_bundle: bool,
        weight_grams: Option<i32>,
        dimensions: Option<&serde_json::Value>,
        hs_code: Option<&str>,
        tags: &[String],
        software_requirements: Option<&serde_json::Value>,
        metadata: &serde_json::Value,
        created_by: &str,
    ) -> SpartaResult<SparePart> {
        let row = sqlx::query_as::<_, SparePartRow>(
            r#"
            INSERT INTO spare_parts (
                part_number, name, description, category, subcategory,
                is_bundle, weight_grams, dimensions, hs_code, tags,
                software_requirements, metadata, created_by, updated_by
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $13)
            RETURNING id, part_number, name, description, category, subcategory,
                      lifecycle, is_bundle, weight_grams, dimensions, hs_code, tags,
                      software_requirements, metadata, created_by, updated_by,
                      deleted_at, created_at, updated_at
            "#,
        )
        .bind(part_number)
        .bind(name)
        .bind(description)
        .bind(category)
        .bind(subcategory)
        .bind(is_bundle)
        .bind(weight_grams)
        .bind(dimensions)
        .bind(hs_code)
        .bind(tags)
        .bind(software_requirements)
        .bind(metadata)
        .bind(created_by)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match &e {
            sqlx::Error::Database(db_err)
                if db_err.constraint() == Some("spare_parts_part_number_key") =>
            {
                SpartaError::ValidationError {
                    message: format!("Part number already exists: {}", part_number),
                }
            }
            _ => SpartaError::from(e),
        })?;

        Ok(row.into())
    }

    pub async fn get_by_id(&self, id: Uuid) -> SpartaResult<Option<SparePart>> {
        let row = sqlx::query_as::<_, SparePartRow>(
            r#"
            SELECT id, part_number, name, description, category, subcategory,
                   lifecycle, is_bundle, weight_grams, dimensions, hs_code, tags,
                   software_requirements, metadata, created_by, updated_by,
                   deleted_at, created_at, updated_at
            FROM spare_parts WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(Into::into))
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn update(
        &self,
        id: Uuid,
        name: Option<&serde_json::Value>,
        description: Option<&serde_json::Value>,
        category: Option<&str>,
        subcategory: Option<&str>,
        weight_grams: Option<i32>,
        dimensions: Option<&serde_json::Value>,
        tags: Option<&[String]>,
        metadata: Option<&serde_json::Value>,
        updated_by: &str,
    ) -> SpartaResult<SparePart> {
        let row = sqlx::query_as::<_, SparePartRow>(
            r#"
            UPDATE spare_parts
            SET name = COALESCE($2, name),
                description = COALESCE($3, description),
                category = COALESCE($4, category),
                subcategory = COALESCE($5, subcategory),
                weight_grams = COALESCE($6, weight_grams),
                dimensions = COALESCE($7, dimensions),
                tags = COALESCE($8, tags),
                metadata = COALESCE($9, metadata),
                updated_by = $10
            WHERE id = $1
            RETURNING id, part_number, name, description, category, subcategory,
                      lifecycle, is_bundle, weight_grams, dimensions, hs_code, tags,
                      software_requirements, metadata, created_by, updated_by,
                      deleted_at, created_at, updated_at
            "#,
        )
        .bind(id)
        .bind(name)
        .bind(description)
        .bind(category)
        .bind(subcategory)
        .bind(weight_grams)
        .bind(dimensions)
        .bind(tags)
        .bind(metadata)
        .bind(updated_by)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }

    pub async fn soft_delete(&self, id: Uuid) -> SpartaResult<SparePart> {
        let row = sqlx::query_as::<_, SparePartRow>(
            r#"
            UPDATE spare_parts
            SET deleted_at = NOW()
            WHERE id = $1 AND deleted_at IS NULL
            RETURNING id, part_number, name, description, category, subcategory,
                      lifecycle, is_bundle, weight_grams, dimensions, hs_code, tags,
                      software_requirements, metadata, created_by, updated_by,
                      deleted_at, created_at, updated_at
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| SpartaError::SparePartNotFound {
            id: id.to_string(),
        })?;

        Ok(row.into())
    }

    pub async fn restore(&self, id: Uuid) -> SpartaResult<SparePart> {
        let row = sqlx::query_as::<_, SparePartRow>(
            r#"
            UPDATE spare_parts
            SET deleted_at = NULL
            WHERE id = $1 AND deleted_at IS NOT NULL
            RETURNING id, part_number, name, description, category, subcategory,
                      lifecycle, is_bundle, weight_grams, dimensions, hs_code, tags,
                      software_requirements, metadata, created_by, updated_by,
                      deleted_at, created_at, updated_at
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| SpartaError::NotDeleted {
            id: id.to_string(),
        })?;

        Ok(row.into())
    }

    pub async fn update_lifecycle(
        &self,
        id: Uuid,
        lifecycle: &str,
    ) -> SpartaResult<SparePart> {
        let row = sqlx::query_as::<_, SparePartRow>(
            r#"
            UPDATE spare_parts
            SET lifecycle = $2
            WHERE id = $1
            RETURNING id, part_number, name, description, category, subcategory,
                      lifecycle, is_bundle, weight_grams, dimensions, hs_code, tags,
                      software_requirements, metadata, created_by, updated_by,
                      deleted_at, created_at, updated_at
            "#,
        )
        .bind(id)
        .bind(lifecycle)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }

    pub async fn update_software_requirements(
        &self,
        id: Uuid,
        requirements: &serde_json::Value,
    ) -> SpartaResult<SparePart> {
        let row = sqlx::query_as::<_, SparePartRow>(
            r#"
            UPDATE spare_parts
            SET software_requirements = $2
            WHERE id = $1
            RETURNING id, part_number, name, description, category, subcategory,
                      lifecycle, is_bundle, weight_grams, dimensions, hs_code, tags,
                      software_requirements, metadata, created_by, updated_by,
                      deleted_at, created_at, updated_at
            "#,
        )
        .bind(id)
        .bind(requirements)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }

    pub async fn update_hs_code(
        &self,
        id: Uuid,
        hs_code: Option<&str>,
    ) -> SpartaResult<SparePart> {
        let row = sqlx::query_as::<_, SparePartRow>(
            r#"
            UPDATE spare_parts
            SET hs_code = $2
            WHERE id = $1
            RETURNING id, part_number, name, description, category, subcategory,
                      lifecycle, is_bundle, weight_grams, dimensions, hs_code, tags,
                      software_requirements, metadata, created_by, updated_by,
                      deleted_at, created_at, updated_at
            "#,
        )
        .bind(id)
        .bind(hs_code)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }

    pub async fn list(
        &self,
        filter: &SparePartFilter,
        pagination: &Pagination,
        sort: Option<&SortOptions>,
    ) -> SpartaResult<PaginatedResponse<SparePart>> {
        let mut conditions = vec![];
        let include_deleted = filter.include_deleted.unwrap_or(false);
        if !include_deleted {
            conditions.push("deleted_at IS NULL".to_string());
        }
        if let Some(ref cat) = filter.category {
            conditions.push(format!("category = '{}'", cat.replace('\'', "''")));
        }
        if let Some(ref sub) = filter.subcategory {
            conditions.push(format!("subcategory = '{}'", sub.replace('\'', "''")));
        }
        if let Some(ref lc) = filter.lifecycle {
            conditions.push(format!("lifecycle = '{}'", lc.to_string().replace('\'', "''")));
        }
        if let Some(ib) = filter.is_bundle {
            conditions.push(format!("is_bundle = {}", ib));
        }
        if let Some(ref tags) = filter.tags {
            let tag_conditions: Vec<String> = tags
                .iter()
                .map(|t| format!("'{}' = ANY(tags)", t.replace('\'', "''")))
                .collect();
            if !tag_conditions.is_empty() {
                conditions.push(format!("({})", tag_conditions.join(" AND ")));
            }
        }

        let where_clause = if conditions.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", conditions.join(" AND "))
        };

        let order_clause = if let Some(sort) = sort {
            let dir = match sort.direction {
                SortDirection::Asc => "ASC",
                SortDirection::Desc => "DESC",
            };
            let field = match sort.field.as_str() {
                "part_number" | "category" | "lifecycle" | "created_at" | "updated_at" => {
                    &sort.field
                }
                _ => "created_at",
            };
            format!("ORDER BY {} {}", field, dir)
        } else {
            "ORDER BY created_at DESC".to_string()
        };

        let count_query = format!("SELECT COUNT(*) FROM spare_parts {}", where_clause);
        let total_count: i64 = sqlx::query_scalar(&count_query)
            .fetch_one(&self.pool)
            .await?;

        let data_query = format!(
            r#"
            SELECT id, part_number, name, description, category, subcategory,
                   lifecycle, is_bundle, weight_grams, dimensions, hs_code, tags,
                   software_requirements, metadata, created_by, updated_by,
                   deleted_at, created_at, updated_at
            FROM spare_parts
            {}
            {}
            LIMIT $1 OFFSET $2
            "#,
            where_clause, order_clause
        );

        let rows = sqlx::query_as::<_, SparePartRow>(&data_query)
            .bind(pagination.limit as i64)
            .bind(pagination.offset as i64)
            .fetch_all(&self.pool)
            .await?;

        let items: Vec<SparePart> = rows.into_iter().map(Into::into).collect();
        let has_more = (pagination.offset as i64 + items.len() as i64) < total_count;

        Ok(PaginatedResponse {
            items,
            total_count,
            has_more,
        })
    }

    pub async fn search(
        &self,
        query: &str,
        pagination: &Pagination,
    ) -> SpartaResult<PaginatedResponse<SparePart>> {
        let total_count: i64 = sqlx::query_scalar(
            r#"
            SELECT COUNT(*) FROM spare_parts
            WHERE deleted_at IS NULL AND search_vector @@ plainto_tsquery('english', $1)
            "#,
        )
        .bind(query)
        .fetch_one(&self.pool)
        .await?;

        let rows = sqlx::query_as::<_, SparePartRow>(
            r#"
            SELECT id, part_number, name, description, category, subcategory,
                   lifecycle, is_bundle, weight_grams, dimensions, hs_code, tags,
                   software_requirements, metadata, created_by, updated_by,
                   deleted_at, created_at, updated_at
            FROM spare_parts
            WHERE deleted_at IS NULL AND search_vector @@ plainto_tsquery('english', $1)
            ORDER BY ts_rank(search_vector, plainto_tsquery('english', $1)) DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(query)
        .bind(pagination.limit as i64)
        .bind(pagination.offset as i64)
        .fetch_all(&self.pool)
        .await?;

        let items: Vec<SparePart> = rows.into_iter().map(Into::into).collect();
        let has_more = (pagination.offset as i64 + items.len() as i64) < total_count;

        Ok(PaginatedResponse {
            items,
            total_count,
            has_more,
        })
    }

    pub async fn generate_part_number(&self, category: &str) -> SpartaResult<String> {
        let prefix = category
            .chars()
            .filter(|c| c.is_ascii_alphabetic())
            .take(3)
            .collect::<String>()
            .to_uppercase();

        let prefix = if prefix.is_empty() {
            "GEN".to_string()
        } else {
            prefix
        };

        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM spare_parts WHERE part_number LIKE $1",
        )
        .bind(format!("SP-{}-%%", prefix))
        .fetch_one(&self.pool)
        .await?;

        Ok(format!("SP-{}-{:04}", prefix, count + 1))
    }

    pub async fn list_all_active(&self) -> SpartaResult<Vec<SparePart>> {
        let rows = sqlx::query_as::<_, SparePartRow>(
            r#"
            SELECT id, part_number, name, description, category, subcategory,
                   lifecycle, is_bundle, weight_grams, dimensions, hs_code, tags,
                   software_requirements, metadata, created_by, updated_by,
                   deleted_at, created_at, updated_at
            FROM spare_parts
            WHERE deleted_at IS NULL
            ORDER BY created_at DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    pub async fn get_by_ids(&self, ids: &[Uuid]) -> SpartaResult<HashMap<Uuid, SparePart>> {
        if ids.is_empty() {
            return Ok(HashMap::new());
        }

        let rows = sqlx::query_as::<_, SparePartRow>(
            r#"
            SELECT id, part_number, name, description, category, subcategory,
                   lifecycle, is_bundle, weight_grams, dimensions, hs_code, tags,
                   software_requirements, metadata, created_by, updated_by,
                   deleted_at, created_at, updated_at
            FROM spare_parts
            WHERE id = ANY($1)
            "#,
        )
        .bind(ids)
        .fetch_all(&self.pool)
        .await?;

        let mut map = HashMap::new();
        for row in rows {
            let part: SparePart = row.into();
            map.insert(part.id, part);
        }

        Ok(map)
    }

    pub async fn update_tags(
        &self,
        id: Uuid,
        tags: &[String],
    ) -> SpartaResult<SparePart> {
        let row = sqlx::query_as::<_, SparePartRow>(
            r#"
            UPDATE spare_parts
            SET tags = $2
            WHERE id = $1
            RETURNING id, part_number, name, description, category, subcategory,
                      lifecycle, is_bundle, weight_grams, dimensions, hs_code, tags,
                      software_requirements, metadata, created_by, updated_by,
                      deleted_at, created_at, updated_at
            "#,
        )
        .bind(id)
        .bind(tags)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }
}
