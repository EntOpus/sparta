use std::collections::HashMap;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use sqlx::FromRow;
use uuid::Uuid;

use crate::types::Lifecycle;

#[derive(Debug, Clone, FromRow)]
pub struct SparePartRow {
    pub id: Uuid,
    pub part_number: String,
    pub name: serde_json::Value,
    pub description: serde_json::Value,
    pub category: String,
    pub subcategory: Option<String>,
    pub lifecycle: String,
    pub is_bundle: bool,
    pub weight_grams: Option<i32>,
    pub dimensions: Option<serde_json::Value>,
    pub hs_code: Option<String>,
    pub tags: Vec<String>,
    pub software_requirements: Option<serde_json::Value>,
    pub metadata: serde_json::Value,
    pub created_by: String,
    pub updated_by: String,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<SparePartRow> for crate::models::SparePart {
    fn from(row: SparePartRow) -> Self {
        Self {
            id: row.id,
            part_number: row.part_number,
            name: serde_json::from_value(row.name).unwrap_or_default(),
            description: serde_json::from_value(row.description).unwrap_or_default(),
            category: row.category,
            subcategory: row.subcategory,
            lifecycle: Lifecycle::from_str(&row.lifecycle).unwrap_or(Lifecycle::Development),
            is_bundle: row.is_bundle,
            weight_grams: row.weight_grams,
            dimensions: row.dimensions,
            hs_code: row.hs_code,
            tags: row.tags,
            software_requirements: row.software_requirements,
            metadata: row.metadata,
            created_by: row.created_by,
            updated_by: row.updated_by,
            deleted_at: row.deleted_at,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct ModelRow {
    pub id: Uuid,
    pub name: String,
    pub manufacturer: String,
    pub revision: Option<i32>,
    pub category: Option<String>,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<ModelRow> for crate::models::Model {
    fn from(row: ModelRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            manufacturer: row.manufacturer,
            revision: row.revision,
            category: row.category,
            metadata: row.metadata,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct CompatibilityRow {
    pub id: Uuid,
    pub spare_part_id: Uuid,
    pub model_id: Uuid,
    pub applicable_revisions: Option<Vec<String>>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<CompatibilityRow> for crate::models::Compatibility {
    fn from(row: CompatibilityRow) -> Self {
        Self {
            id: row.id,
            spare_part_id: row.spare_part_id,
            model_id: row.model_id,
            applicable_revisions: row.applicable_revisions,
            notes: row.notes,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct BundleComponentRow {
    pub id: Uuid,
    pub bundle_id: Uuid,
    pub component_id: Uuid,
    pub quantity: i32,
    pub is_optional: bool,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<BundleComponentRow> for crate::models::BundleComponent {
    fn from(row: BundleComponentRow) -> Self {
        Self {
            id: row.id,
            bundle_id: row.bundle_id,
            component_id: row.component_id,
            quantity: row.quantity,
            is_optional: row.is_optional,
            notes: row.notes,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct MediaMetadataRow {
    pub id: Uuid,
    pub spare_part_id: Uuid,
    pub media_type: String,
    pub url: String,
    pub alt_text: Option<serde_json::Value>,
    pub sort_order: i32,
    pub is_primary: bool,
    pub file_size: Option<i64>,
    pub mime_type: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<MediaMetadataRow> for crate::models::MediaMetadata {
    fn from(row: MediaMetadataRow) -> Self {
        Self {
            id: row.id,
            spare_part_id: row.spare_part_id,
            media_type: row.media_type,
            url: row.url,
            alt_text: row.alt_text.and_then(|v| serde_json::from_value(v).ok()),
            sort_order: row.sort_order,
            is_primary: row.is_primary,
            file_size: row.file_size,
            mime_type: row.mime_type,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct AuditLogRow {
    pub id: Uuid,
    pub entity_type: String,
    pub entity_id: Uuid,
    pub action: String,
    pub user_id: String,
    pub changes: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

impl From<AuditLogRow> for crate::models::AuditLog {
    fn from(row: AuditLogRow) -> Self {
        Self {
            id: row.id,
            entity_type: row.entity_type,
            entity_id: row.entity_id,
            action: row.action,
            user_id: row.user_id,
            changes: row.changes,
            created_at: row.created_at,
        }
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct BulkOperationRow {
    pub id: Uuid,
    pub operation_type: String,
    pub parameters: serde_json::Value,
    pub total_count: i32,
    pub success_count: i32,
    pub failure_count: i32,
    pub errors: serde_json::Value,
    pub user_id: String,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

impl From<BulkOperationRow> for crate::models::BulkOperation {
    fn from(row: BulkOperationRow) -> Self {
        Self {
            id: row.id,
            operation_type: row.operation_type,
            parameters: row.parameters,
            total_count: row.total_count,
            success_count: row.success_count,
            failure_count: row.failure_count,
            errors: row.errors,
            user_id: row.user_id,
            started_at: row.started_at,
            completed_at: row.completed_at,
        }
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct SyncStatusRow {
    pub id: Uuid,
    pub system_name: String,
    pub status: String,
    pub last_sync_at: Option<DateTime<Utc>>,
    pub error_message: Option<String>,
    pub records_synced: i32,
    pub records_failed: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<SyncStatusRow> for crate::models::SyncStatus {
    fn from(row: SyncStatusRow) -> Self {
        Self {
            id: row.id,
            system_name: row.system_name,
            status: row.status,
            last_sync_at: row.last_sync_at,
            error_message: row.error_message,
            records_synced: row.records_synced,
            records_failed: row.records_failed,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

// HashMap used for MultiLangText deserialization in SparePartRow
fn _type_check() {
    let _: HashMap<String, String> = HashMap::new();
}
