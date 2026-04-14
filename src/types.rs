use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lifecycle {
    Development,
    Active,
    PhaseOut,
    Obsolete,
    Discontinued,
}

impl Lifecycle {
    pub fn can_transition_to(&self, target: &Lifecycle) -> bool {
        matches!(
            (self, target),
            (Lifecycle::Development, Lifecycle::Active)
                | (Lifecycle::Active, Lifecycle::PhaseOut)
                | (Lifecycle::PhaseOut, Lifecycle::Active)
                | (Lifecycle::PhaseOut, Lifecycle::Obsolete)
                | (Lifecycle::Obsolete, Lifecycle::Discontinued)
        )
    }

    pub fn valid_transitions(&self) -> Vec<Lifecycle> {
        match self {
            Lifecycle::Development => vec![Lifecycle::Active],
            Lifecycle::Active => vec![Lifecycle::PhaseOut],
            Lifecycle::PhaseOut => vec![Lifecycle::Active, Lifecycle::Obsolete],
            Lifecycle::Obsolete => vec![Lifecycle::Discontinued],
            Lifecycle::Discontinued => vec![],
        }
    }
}

impl std::fmt::Display for Lifecycle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Lifecycle::Development => write!(f, "development"),
            Lifecycle::Active => write!(f, "active"),
            Lifecycle::PhaseOut => write!(f, "phase_out"),
            Lifecycle::Obsolete => write!(f, "obsolete"),
            Lifecycle::Discontinued => write!(f, "discontinued"),
        }
    }
}

impl std::str::FromStr for Lifecycle {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "development" => Ok(Lifecycle::Development),
            "active" => Ok(Lifecycle::Active),
            "phase_out" => Ok(Lifecycle::PhaseOut),
            "obsolete" => Ok(Lifecycle::Obsolete),
            "discontinued" => Ok(Lifecycle::Discontinued),
            _ => Err(format!("unknown lifecycle state: {s}")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaType {
    Image,
    Video,
    Model3d,
}

impl std::fmt::Display for MediaType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MediaType::Image => write!(f, "image"),
            MediaType::Video => write!(f, "video"),
            MediaType::Model3d => write!(f, "model_3d"),
        }
    }
}

impl std::str::FromStr for MediaType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "image" => Ok(MediaType::Image),
            "video" => Ok(MediaType::Video),
            "model_3d" => Ok(MediaType::Model3d),
            _ => Err(format!("unknown media type: {s}")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditAction {
    Created,
    Updated,
    Deleted,
    Restored,
    BundleModified,
    MediaAdded,
    MediaRemoved,
    LifecycleChanged,
    CompatibilityAdded,
    CompatibilityRemoved,
    BulkOperation,
}

impl std::fmt::Display for AuditAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuditAction::Created => write!(f, "created"),
            AuditAction::Updated => write!(f, "updated"),
            AuditAction::Deleted => write!(f, "deleted"),
            AuditAction::Restored => write!(f, "restored"),
            AuditAction::BundleModified => write!(f, "bundle_modified"),
            AuditAction::MediaAdded => write!(f, "media_added"),
            AuditAction::MediaRemoved => write!(f, "media_removed"),
            AuditAction::LifecycleChanged => write!(f, "lifecycle_changed"),
            AuditAction::CompatibilityAdded => write!(f, "compatibility_added"),
            AuditAction::CompatibilityRemoved => write!(f, "compatibility_removed"),
            AuditAction::BulkOperation => write!(f, "bulk_operation"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncStatusState {
    Pending,
    InProgress,
    Success,
    Failed,
    PartialSuccess,
}

impl std::fmt::Display for SyncStatusState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SyncStatusState::Pending => write!(f, "pending"),
            SyncStatusState::InProgress => write!(f, "in_progress"),
            SyncStatusState::Success => write!(f, "success"),
            SyncStatusState::Failed => write!(f, "failed"),
            SyncStatusState::PartialSuccess => write!(f, "partial_success"),
        }
    }
}

impl std::str::FromStr for SyncStatusState {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "pending" => Ok(SyncStatusState::Pending),
            "in_progress" => Ok(SyncStatusState::InProgress),
            "success" => Ok(SyncStatusState::Success),
            "failed" => Ok(SyncStatusState::Failed),
            "partial_success" => Ok(SyncStatusState::PartialSuccess),
            _ => Err(format!("unknown sync status state: {s}")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BulkOperationType {
    Delete,
    Restore,
    LifecycleChange,
    AddTags,
    RemoveTags,
}

impl std::fmt::Display for BulkOperationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BulkOperationType::Delete => write!(f, "delete"),
            BulkOperationType::Restore => write!(f, "restore"),
            BulkOperationType::LifecycleChange => write!(f, "lifecycle_change"),
            BulkOperationType::AddTags => write!(f, "add_tags"),
            BulkOperationType::RemoveTags => write!(f, "remove_tags"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortDirection {
    Asc,
    Desc,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SortOptions {
    pub field: String,
    pub direction: SortDirection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pagination {
    pub limit: i32,
    pub offset: i32,
}

impl Default for Pagination {
    fn default() -> Self {
        Self {
            limit: 50,
            offset: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedResponse<T> {
    pub items: Vec<T>,
    pub total_count: i64,
    pub has_more: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SparePartFilter {
    pub category: Option<String>,
    pub subcategory: Option<String>,
    pub lifecycle: Option<Lifecycle>,
    pub is_bundle: Option<bool>,
    pub tags: Option<Vec<String>>,
    pub include_deleted: Option<bool>,
    pub search_query: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ModelFilter {
    pub manufacturer: Option<String>,
    pub category: Option<String>,
    pub revision: Option<i32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lifecycle_display() {
        assert_eq!(Lifecycle::Development.to_string(), "development");
        assert_eq!(Lifecycle::Active.to_string(), "active");
        assert_eq!(Lifecycle::PhaseOut.to_string(), "phase_out");
        assert_eq!(Lifecycle::Obsolete.to_string(), "obsolete");
        assert_eq!(Lifecycle::Discontinued.to_string(), "discontinued");
    }

    #[test]
    fn test_lifecycle_from_str() {
        assert_eq!(
            "development".parse::<Lifecycle>().unwrap(),
            Lifecycle::Development
        );
        assert_eq!("active".parse::<Lifecycle>().unwrap(), Lifecycle::Active);
        assert_eq!(
            "phase_out".parse::<Lifecycle>().unwrap(),
            Lifecycle::PhaseOut
        );
        assert_eq!(
            "obsolete".parse::<Lifecycle>().unwrap(),
            Lifecycle::Obsolete
        );
        assert_eq!(
            "discontinued".parse::<Lifecycle>().unwrap(),
            Lifecycle::Discontinued
        );
    }

    #[test]
    fn test_lifecycle_from_str_invalid() {
        assert!("unknown".parse::<Lifecycle>().is_err());
        assert!("".parse::<Lifecycle>().is_err());
        assert!("ACTIVE".parse::<Lifecycle>().is_err());
    }

    #[test]
    fn test_lifecycle_roundtrip() {
        let variants = [
            Lifecycle::Development,
            Lifecycle::Active,
            Lifecycle::PhaseOut,
            Lifecycle::Obsolete,
            Lifecycle::Discontinued,
        ];
        for variant in &variants {
            let s = variant.to_string();
            assert_eq!(&s.parse::<Lifecycle>().unwrap(), variant);
        }
    }

    #[test]
    fn test_lifecycle_valid_transitions() {
        assert!(Lifecycle::Development.can_transition_to(&Lifecycle::Active));
        assert!(!Lifecycle::Development.can_transition_to(&Lifecycle::PhaseOut));
        assert!(!Lifecycle::Development.can_transition_to(&Lifecycle::Obsolete));

        assert!(Lifecycle::Active.can_transition_to(&Lifecycle::PhaseOut));
        assert!(!Lifecycle::Active.can_transition_to(&Lifecycle::Development));
        assert!(!Lifecycle::Active.can_transition_to(&Lifecycle::Obsolete));

        assert!(Lifecycle::PhaseOut.can_transition_to(&Lifecycle::Active));
        assert!(Lifecycle::PhaseOut.can_transition_to(&Lifecycle::Obsolete));
        assert!(!Lifecycle::PhaseOut.can_transition_to(&Lifecycle::Development));

        assert!(Lifecycle::Obsolete.can_transition_to(&Lifecycle::Discontinued));
        assert!(!Lifecycle::Obsolete.can_transition_to(&Lifecycle::Active));

        assert!(!Lifecycle::Discontinued.can_transition_to(&Lifecycle::Active));
        assert!(!Lifecycle::Discontinued.can_transition_to(&Lifecycle::Development));
    }

    #[test]
    fn test_lifecycle_valid_transitions_list() {
        assert_eq!(
            Lifecycle::Development.valid_transitions(),
            vec![Lifecycle::Active]
        );
        assert_eq!(
            Lifecycle::Active.valid_transitions(),
            vec![Lifecycle::PhaseOut]
        );
        assert_eq!(
            Lifecycle::PhaseOut.valid_transitions(),
            vec![Lifecycle::Active, Lifecycle::Obsolete]
        );
        assert_eq!(
            Lifecycle::Obsolete.valid_transitions(),
            vec![Lifecycle::Discontinued]
        );
        assert!(Lifecycle::Discontinued.valid_transitions().is_empty());
    }

    #[test]
    fn test_media_type_display_and_parse() {
        assert_eq!(MediaType::Image.to_string(), "image");
        assert_eq!(MediaType::Video.to_string(), "video");
        assert_eq!(MediaType::Model3d.to_string(), "model_3d");

        assert_eq!("image".parse::<MediaType>().unwrap(), MediaType::Image);
        assert_eq!("video".parse::<MediaType>().unwrap(), MediaType::Video);
        assert_eq!("model_3d".parse::<MediaType>().unwrap(), MediaType::Model3d);
        assert!("unknown".parse::<MediaType>().is_err());
    }

    #[test]
    fn test_audit_action_display() {
        assert_eq!(AuditAction::Created.to_string(), "created");
        assert_eq!(AuditAction::Updated.to_string(), "updated");
        assert_eq!(AuditAction::Deleted.to_string(), "deleted");
        assert_eq!(AuditAction::Restored.to_string(), "restored");
        assert_eq!(AuditAction::BundleModified.to_string(), "bundle_modified");
        assert_eq!(AuditAction::MediaAdded.to_string(), "media_added");
        assert_eq!(AuditAction::MediaRemoved.to_string(), "media_removed");
        assert_eq!(
            AuditAction::LifecycleChanged.to_string(),
            "lifecycle_changed"
        );
        assert_eq!(
            AuditAction::CompatibilityAdded.to_string(),
            "compatibility_added"
        );
        assert_eq!(
            AuditAction::CompatibilityRemoved.to_string(),
            "compatibility_removed"
        );
        assert_eq!(AuditAction::BulkOperation.to_string(), "bulk_operation");
    }

    #[test]
    fn test_sync_status_state_display_and_parse() {
        assert_eq!(SyncStatusState::Pending.to_string(), "pending");
        assert_eq!(SyncStatusState::InProgress.to_string(), "in_progress");
        assert_eq!(SyncStatusState::Success.to_string(), "success");
        assert_eq!(SyncStatusState::Failed.to_string(), "failed");
        assert_eq!(
            SyncStatusState::PartialSuccess.to_string(),
            "partial_success"
        );

        assert_eq!(
            "pending".parse::<SyncStatusState>().unwrap(),
            SyncStatusState::Pending
        );
        assert_eq!(
            "in_progress".parse::<SyncStatusState>().unwrap(),
            SyncStatusState::InProgress
        );
        assert_eq!(
            "partial_success".parse::<SyncStatusState>().unwrap(),
            SyncStatusState::PartialSuccess
        );
        assert!("unknown".parse::<SyncStatusState>().is_err());
    }

    #[test]
    fn test_bulk_operation_type_display() {
        assert_eq!(BulkOperationType::Delete.to_string(), "delete");
        assert_eq!(BulkOperationType::Restore.to_string(), "restore");
        assert_eq!(
            BulkOperationType::LifecycleChange.to_string(),
            "lifecycle_change"
        );
        assert_eq!(BulkOperationType::AddTags.to_string(), "add_tags");
        assert_eq!(BulkOperationType::RemoveTags.to_string(), "remove_tags");
    }

    #[test]
    fn test_pagination_default() {
        let p = Pagination::default();
        assert_eq!(p.limit, 50);
        assert_eq!(p.offset, 0);
    }

    #[test]
    fn test_sort_direction_serde_roundtrip() {
        let asc = SortDirection::Asc;
        let json = serde_json::to_string(&asc).unwrap();
        let deserialized: SortDirection = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, SortDirection::Asc);
    }

    #[test]
    fn test_paginated_response() {
        let resp = PaginatedResponse {
            items: vec![1, 2, 3],
            total_count: 10,
            has_more: true,
        };
        assert_eq!(resp.items.len(), 3);
        assert_eq!(resp.total_count, 10);
        assert!(resp.has_more);
    }

    #[test]
    fn test_spare_part_filter_default() {
        let filter = SparePartFilter::default();
        assert!(filter.category.is_none());
        assert!(filter.subcategory.is_none());
        assert!(filter.lifecycle.is_none());
        assert!(filter.is_bundle.is_none());
        assert!(filter.tags.is_none());
        assert!(filter.include_deleted.is_none());
        assert!(filter.search_query.is_none());
    }

    #[test]
    fn test_model_filter_default() {
        let filter = ModelFilter::default();
        assert!(filter.manufacturer.is_none());
        assert!(filter.category.is_none());
        assert!(filter.revision.is_none());
    }

    #[test]
    fn test_lifecycle_serde_roundtrip() {
        let lc = Lifecycle::PhaseOut;
        let json = serde_json::to_string(&lc).unwrap();
        let deserialized: Lifecycle = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, Lifecycle::PhaseOut);
    }
}
