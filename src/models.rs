use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::types::Lifecycle;

pub type MultiLangText = HashMap<String, String>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SparePart {
    pub id: Uuid,
    pub part_number: String,
    pub name: MultiLangText,
    pub description: MultiLangText,
    pub category: String,
    pub subcategory: Option<String>,
    pub lifecycle: Lifecycle,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Model {
    pub id: Uuid,
    pub name: String,
    pub manufacturer: String,
    pub revision: Option<i32>,
    pub category: Option<String>,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Compatibility {
    pub id: Uuid,
    pub spare_part_id: Uuid,
    pub model_id: Uuid,
    pub applicable_revisions: Option<Vec<String>>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BundleComponent {
    pub id: Uuid,
    pub bundle_id: Uuid,
    pub component_id: Uuid,
    pub quantity: i32,
    pub is_optional: bool,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaMetadata {
    pub id: Uuid,
    pub spare_part_id: Uuid,
    pub media_type: String,
    pub url: String,
    pub alt_text: Option<MultiLangText>,
    pub sort_order: i32,
    pub is_primary: bool,
    pub file_size: Option<i64>,
    pub mime_type: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLog {
    pub id: Uuid,
    pub entity_type: String,
    pub entity_id: Uuid,
    pub action: String,
    pub user_id: String,
    pub changes: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkOperation {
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncStatus {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_spare_part() -> SparePart {
        let mut name = HashMap::new();
        name.insert("en".to_string(), "Brake Pad".to_string());
        name.insert("de".to_string(), "Bremsbelag".to_string());

        let mut desc = HashMap::new();
        desc.insert("en".to_string(), "High performance brake pad".to_string());

        SparePart {
            id: Uuid::new_v4(),
            part_number: "SP-BRK-001".to_string(),
            name,
            description: desc,
            category: "braking".to_string(),
            subcategory: Some("pads".to_string()),
            lifecycle: Lifecycle::Active,
            is_bundle: false,
            weight_grams: Some(450),
            dimensions: Some(serde_json::json!({"length": 15.0, "width": 6.0, "height": 1.5})),
            hs_code: Some("8708.30".to_string()),
            tags: vec!["performance".to_string(), "ceramic".to_string()],
            software_requirements: None,
            metadata: serde_json::json!({}),
            created_by: "admin".to_string(),
            updated_by: "admin".to_string(),
            deleted_at: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn test_spare_part_serde_roundtrip() {
        let part = sample_spare_part();
        let json = serde_json::to_string(&part).unwrap();
        let deserialized: SparePart = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.part_number, part.part_number);
        assert_eq!(deserialized.name.get("en").unwrap(), "Brake Pad");
        assert_eq!(deserialized.tags.len(), 2);
        assert_eq!(deserialized.lifecycle, Lifecycle::Active);
    }

    #[test]
    fn test_model_serde_roundtrip() {
        let model = Model {
            id: Uuid::new_v4(),
            name: "Model S".to_string(),
            manufacturer: "Tesla".to_string(),
            revision: Some(2024),
            category: Some("sedan".to_string()),
            metadata: serde_json::json!({"platform": "S/X"}),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let json = serde_json::to_string(&model).unwrap();
        let deserialized: Model = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.name, model.name);
        assert_eq!(deserialized.manufacturer, model.manufacturer);
        assert_eq!(deserialized.revision, Some(2024));
    }

    #[test]
    fn test_compatibility_serde_roundtrip() {
        let compat = Compatibility {
            id: Uuid::new_v4(),
            spare_part_id: Uuid::new_v4(),
            model_id: Uuid::new_v4(),
            applicable_revisions: Some(vec!["rev-a".to_string(), "rev-b".to_string()]),
            notes: Some("Fits 2020+ models".to_string()),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let json = serde_json::to_string(&compat).unwrap();
        let deserialized: Compatibility = serde_json::from_str(&json).unwrap();
        assert_eq!(
            deserialized.applicable_revisions.as_ref().unwrap().len(),
            2
        );
        assert_eq!(deserialized.notes, compat.notes);
    }

    #[test]
    fn test_bundle_component_serde_roundtrip() {
        let comp = BundleComponent {
            id: Uuid::new_v4(),
            bundle_id: Uuid::new_v4(),
            component_id: Uuid::new_v4(),
            quantity: 4,
            is_optional: false,
            notes: Some("Standard set".to_string()),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let json = serde_json::to_string(&comp).unwrap();
        let deserialized: BundleComponent = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.quantity, 4);
        assert!(!deserialized.is_optional);
    }

    #[test]
    fn test_media_metadata_serde_roundtrip() {
        let mut alt_text = HashMap::new();
        alt_text.insert("en".to_string(), "Front view of brake pad".to_string());

        let media = MediaMetadata {
            id: Uuid::new_v4(),
            spare_part_id: Uuid::new_v4(),
            media_type: "image".to_string(),
            url: "https://cdn.example.com/images/brake-pad-front.jpg".to_string(),
            alt_text: Some(alt_text),
            sort_order: 1,
            is_primary: true,
            file_size: Some(245_000),
            mime_type: Some("image/jpeg".to_string()),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let json = serde_json::to_string(&media).unwrap();
        let deserialized: MediaMetadata = serde_json::from_str(&json).unwrap();
        assert!(deserialized.is_primary);
        assert_eq!(deserialized.sort_order, 1);
        assert_eq!(deserialized.file_size, Some(245_000));
    }

    #[test]
    fn test_audit_log_serde_roundtrip() {
        let log = AuditLog {
            id: Uuid::new_v4(),
            entity_type: "spare_part".to_string(),
            entity_id: Uuid::new_v4(),
            action: "created".to_string(),
            user_id: "admin".to_string(),
            changes: serde_json::json!({"part_number": "SP-BRK-001"}),
            created_at: Utc::now(),
        };
        let json = serde_json::to_string(&log).unwrap();
        let deserialized: AuditLog = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.entity_type, log.entity_type);
        assert_eq!(deserialized.action, log.action);
    }

    #[test]
    fn test_bulk_operation_serde_roundtrip() {
        let op = BulkOperation {
            id: Uuid::new_v4(),
            operation_type: "delete".to_string(),
            parameters: serde_json::json!({"ids": ["a", "b", "c"]}),
            total_count: 3,
            success_count: 2,
            failure_count: 1,
            errors: serde_json::json!([{"entity_id": "c", "error": "not found"}]),
            user_id: "admin".to_string(),
            started_at: Utc::now(),
            completed_at: Some(Utc::now()),
        };
        let json = serde_json::to_string(&op).unwrap();
        let deserialized: BulkOperation = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.total_count, 3);
        assert_eq!(deserialized.success_count, 2);
        assert_eq!(deserialized.failure_count, 1);
    }

    #[test]
    fn test_sync_status_serde_roundtrip() {
        let status = SyncStatus {
            id: Uuid::new_v4(),
            system_name: "erp-sap".to_string(),
            status: "success".to_string(),
            last_sync_at: Some(Utc::now()),
            error_message: None,
            records_synced: 150,
            records_failed: 0,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let json = serde_json::to_string(&status).unwrap();
        let deserialized: SyncStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.system_name, "erp-sap");
        assert_eq!(deserialized.records_synced, 150);
        assert_eq!(deserialized.records_failed, 0);
    }

    #[test]
    fn test_multi_lang_text() {
        let mut text: MultiLangText = HashMap::new();
        text.insert("en".to_string(), "Brake Pad".to_string());
        text.insert("de".to_string(), "Bremsbelag".to_string());
        text.insert("fr".to_string(), "Plaquette de frein".to_string());

        let json = serde_json::to_string(&text).unwrap();
        let deserialized: MultiLangText = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.len(), 3);
        assert_eq!(deserialized.get("de").unwrap(), "Bremsbelag");
    }
}
