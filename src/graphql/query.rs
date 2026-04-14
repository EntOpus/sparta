use async_graphql::*;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use uuid::Uuid;

use crate::models::{
    AuditLog, BulkOperation, Compatibility, BundleComponent, MediaMetadata, Model, SparePart,
    SyncStatus,
};
use crate::types::Lifecycle;
use crate::AppState;
use crate::middleware::SubjectContext;

pub struct QueryRoot;

// --- GQL Enums ---

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
pub enum GqlLifecycle {
    Development,
    Active,
    PhaseOut,
    Obsolete,
    Discontinued,
}

impl From<Lifecycle> for GqlLifecycle {
    fn from(lc: Lifecycle) -> Self {
        match lc {
            Lifecycle::Development => GqlLifecycle::Development,
            Lifecycle::Active => GqlLifecycle::Active,
            Lifecycle::PhaseOut => GqlLifecycle::PhaseOut,
            Lifecycle::Obsolete => GqlLifecycle::Obsolete,
            Lifecycle::Discontinued => GqlLifecycle::Discontinued,
        }
    }
}

impl GqlLifecycle {
    pub fn to_domain(&self) -> Lifecycle {
        match self {
            GqlLifecycle::Development => Lifecycle::Development,
            GqlLifecycle::Active => Lifecycle::Active,
            GqlLifecycle::PhaseOut => Lifecycle::PhaseOut,
            GqlLifecycle::Obsolete => Lifecycle::Obsolete,
            GqlLifecycle::Discontinued => Lifecycle::Discontinued,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
pub enum GqlMediaType {
    Image,
    Video,
    Model3d,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
pub enum GqlSortDirection {
    Asc,
    Desc,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
pub enum GqlSyncStatusState {
    Pending,
    InProgress,
    Success,
    Failed,
    PartialSuccess,
}

// --- GQL Output Types ---

#[derive(SimpleObject)]
pub struct GqlSparePart {
    pub id: Uuid,
    pub part_number: String,
    pub name: serde_json::Value,
    pub description: serde_json::Value,
    pub category: String,
    pub subcategory: Option<String>,
    pub lifecycle: GqlLifecycle,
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
    pub compatibility: Vec<GqlCompatibility>,
    pub bundle_components: Vec<GqlBundleComponent>,
    pub media: Vec<GqlMediaMetadata>,
}

#[derive(SimpleObject)]
pub struct GqlModel {
    pub id: Uuid,
    pub name: String,
    pub manufacturer: String,
    pub revision: Option<i32>,
    pub category: Option<String>,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(SimpleObject, Clone)]
pub struct GqlCompatibility {
    pub id: Uuid,
    pub spare_part_id: Uuid,
    pub model_id: Uuid,
    pub applicable_revisions: Option<Vec<String>>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(SimpleObject, Clone)]
pub struct GqlBundleComponent {
    pub id: Uuid,
    pub bundle_id: Uuid,
    pub component_id: Uuid,
    pub quantity: i32,
    pub is_optional: bool,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(SimpleObject)]
pub struct GqlMediaMetadata {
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

#[derive(SimpleObject)]
pub struct GqlAuditLog {
    pub id: Uuid,
    pub entity_type: String,
    pub entity_id: Uuid,
    pub action: String,
    pub user_id: String,
    pub changes: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[derive(SimpleObject)]
pub struct GqlBulkOperation {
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

#[derive(SimpleObject)]
pub struct GqlSyncStatus {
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

#[derive(SimpleObject)]
pub struct GqlPluginHealthResult {
    pub name: String,
    pub healthy: bool,
}

#[derive(SimpleObject)]
pub struct GqlSoftwareCompatibilityCheck {
    pub spare_part_id: Uuid,
    pub compatible: bool,
    pub results: Vec<GqlSoftwareCheckResult>,
}

#[derive(SimpleObject)]
pub struct GqlSoftwareCheckResult {
    pub component: String,
    pub required: String,
    pub provided: String,
    pub compatible: bool,
}

// --- Connection types ---

#[derive(SimpleObject)]
pub struct GqlSparePartConnection {
    pub items: Vec<GqlSparePart>,
    pub total_count: i64,
    pub has_more: bool,
}

#[derive(SimpleObject)]
pub struct GqlModelConnection {
    pub items: Vec<GqlModel>,
    pub total_count: i64,
    pub has_more: bool,
}

#[derive(SimpleObject)]
pub struct GqlAuditLogConnection {
    pub items: Vec<GqlAuditLog>,
    pub total_count: i64,
    pub has_more: bool,
}

#[derive(SimpleObject)]
pub struct GqlBulkOperationConnection {
    pub items: Vec<GqlBulkOperation>,
    pub total_count: i64,
    pub has_more: bool,
}

// --- Input types ---

#[derive(InputObject)]
pub struct PaginationInput {
    #[graphql(default = 50)]
    pub limit: i32,
    #[graphql(default = 0)]
    pub offset: i32,
}

#[derive(InputObject)]
pub struct SortInput {
    pub field: String,
    #[graphql(default_with = "GqlSortDirection::Desc")]
    pub direction: GqlSortDirection,
}

#[derive(InputObject)]
pub struct SparePartFilterInput {
    pub category: Option<String>,
    pub subcategory: Option<String>,
    pub lifecycle: Option<GqlLifecycle>,
    pub is_bundle: Option<bool>,
    pub tags: Option<Vec<String>>,
    pub include_deleted: Option<bool>,
}

#[derive(InputObject)]
pub struct ModelFilterInput {
    pub manufacturer: Option<String>,
    pub category: Option<String>,
    pub revision: Option<i32>,
}

#[derive(InputObject)]
pub struct SoftwareEnvironmentInput {
    pub versions: Vec<SoftwareVersionInput>,
}

#[derive(InputObject)]
pub struct SoftwareVersionInput {
    pub component: String,
    pub version: String,
}

// --- From impls ---

impl From<SparePart> for GqlSparePart {
    fn from(p: SparePart) -> Self {
        Self {
            id: p.id,
            part_number: p.part_number,
            name: serde_json::to_value(&p.name).unwrap_or_default(),
            description: serde_json::to_value(&p.description).unwrap_or_default(),
            category: p.category,
            subcategory: p.subcategory,
            lifecycle: p.lifecycle.into(),
            is_bundle: p.is_bundle,
            weight_grams: p.weight_grams,
            dimensions: p.dimensions,
            hs_code: p.hs_code,
            tags: p.tags,
            software_requirements: p.software_requirements,
            metadata: p.metadata,
            created_by: p.created_by,
            updated_by: p.updated_by,
            deleted_at: p.deleted_at,
            created_at: p.created_at,
            updated_at: p.updated_at,
            compatibility: vec![],
            bundle_components: vec![],
            media: vec![],
        }
    }
}

impl From<Model> for GqlModel {
    fn from(m: Model) -> Self {
        Self {
            id: m.id,
            name: m.name,
            manufacturer: m.manufacturer,
            revision: m.revision,
            category: m.category,
            metadata: m.metadata,
            created_at: m.created_at,
            updated_at: m.updated_at,
        }
    }
}

impl From<Compatibility> for GqlCompatibility {
    fn from(c: Compatibility) -> Self {
        Self {
            id: c.id,
            spare_part_id: c.spare_part_id,
            model_id: c.model_id,
            applicable_revisions: c.applicable_revisions,
            notes: c.notes,
            created_at: c.created_at,
            updated_at: c.updated_at,
        }
    }
}

impl From<BundleComponent> for GqlBundleComponent {
    fn from(b: BundleComponent) -> Self {
        Self {
            id: b.id,
            bundle_id: b.bundle_id,
            component_id: b.component_id,
            quantity: b.quantity,
            is_optional: b.is_optional,
            notes: b.notes,
            created_at: b.created_at,
            updated_at: b.updated_at,
        }
    }
}

impl From<MediaMetadata> for GqlMediaMetadata {
    fn from(m: MediaMetadata) -> Self {
        Self {
            id: m.id,
            spare_part_id: m.spare_part_id,
            media_type: m.media_type,
            url: m.url,
            alt_text: m.alt_text.map(|a| serde_json::to_value(a).unwrap_or_default()),
            sort_order: m.sort_order,
            is_primary: m.is_primary,
            file_size: m.file_size,
            mime_type: m.mime_type,
            created_at: m.created_at,
            updated_at: m.updated_at,
        }
    }
}

impl From<AuditLog> for GqlAuditLog {
    fn from(a: AuditLog) -> Self {
        Self {
            id: a.id,
            entity_type: a.entity_type,
            entity_id: a.entity_id,
            action: a.action,
            user_id: a.user_id,
            changes: a.changes,
            created_at: a.created_at,
        }
    }
}

impl From<BulkOperation> for GqlBulkOperation {
    fn from(b: BulkOperation) -> Self {
        Self {
            id: b.id,
            operation_type: b.operation_type,
            parameters: b.parameters,
            total_count: b.total_count,
            success_count: b.success_count,
            failure_count: b.failure_count,
            errors: b.errors,
            user_id: b.user_id,
            started_at: b.started_at,
            completed_at: b.completed_at,
        }
    }
}

impl From<SyncStatus> for GqlSyncStatus {
    fn from(s: SyncStatus) -> Self {
        Self {
            id: s.id,
            system_name: s.system_name,
            status: s.status,
            last_sync_at: s.last_sync_at,
            error_message: s.error_message,
            records_synced: s.records_synced,
            records_failed: s.records_failed,
            created_at: s.created_at,
            updated_at: s.updated_at,
        }
    }
}

// --- Helper: load relations for a spare part ---

pub(crate) async fn load_spare_part_relations(
    state: &AppState,
    mut gql_part: GqlSparePart,
) -> Result<GqlSparePart> {
    let compat = state
        .repos
        .compatibility()
        .get_by_spare_part(gql_part.id)
        .await
        .map_err(|e| Error::new(e.to_string()))?;
    gql_part.compatibility = compat.into_iter().map(Into::into).collect();

    if gql_part.is_bundle {
        let components = state
            .repos
            .bundles()
            .get_by_bundle(gql_part.id)
            .await
            .map_err(|e| Error::new(e.to_string()))?;
        gql_part.bundle_components = components.into_iter().map(Into::into).collect();
    }

    let media = state
        .repos
        .media()
        .get_by_spare_part(gql_part.id)
        .await
        .map_err(|e| Error::new(e.to_string()))?;
    gql_part.media = media.into_iter().map(Into::into).collect();

    Ok(gql_part)
}

// --- Helper: convert filter inputs ---

fn to_core_filter(filter: &SparePartFilterInput) -> crate::types::SparePartFilter {
    crate::types::SparePartFilter {
        category: filter.category.clone(),
        subcategory: filter.subcategory.clone(),
        lifecycle: filter.lifecycle.map(|l| l.to_domain()),
        is_bundle: filter.is_bundle,
        tags: filter.tags.clone(),
        include_deleted: filter.include_deleted,
        search_query: None,
    }
}

fn to_core_model_filter(filter: &ModelFilterInput) -> crate::types::ModelFilter {
    crate::types::ModelFilter {
        manufacturer: filter.manufacturer.clone(),
        category: filter.category.clone(),
        revision: filter.revision,
    }
}

fn to_core_sort(sort: &SortInput) -> crate::types::SortOptions {
    crate::types::SortOptions {
        field: sort.field.clone(),
        direction: match sort.direction {
            GqlSortDirection::Asc => crate::types::SortDirection::Asc,
            GqlSortDirection::Desc => crate::types::SortDirection::Desc,
        },
    }
}

// --- Query resolvers ---

#[Object]
impl QueryRoot {
    /// List spare parts with optional filtering, sorting, and pagination.
    async fn spare_parts(
        &self,
        ctx: &Context<'_>,
        #[graphql(default)] filter: Option<SparePartFilterInput>,
        #[graphql(default)] pagination: Option<PaginationInput>,
        #[graphql(default)] sort: Option<SortInput>,
    ) -> Result<GqlSparePartConnection> {
        let state = ctx.data::<AppState>()?;
        let filter = filter.unwrap_or(SparePartFilterInput {
            category: None,
            subcategory: None,
            lifecycle: None,
            is_bundle: None,
            tags: None,
            include_deleted: None,
        });
        let pagination = pagination.unwrap_or(PaginationInput { limit: 50, offset: 0 });
        let core_pagination = crate::types::Pagination {
            limit: pagination.limit,
            offset: pagination.offset,
        };
        let core_filter = to_core_filter(&filter);
        let core_sort = sort.as_ref().map(to_core_sort);

        let result = state
            .repos
            .spare_parts()
            .list(&core_filter, &core_pagination, core_sort.as_ref())
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        let items: Vec<GqlSparePart> = result
            .items
            .into_iter()
            .map(Into::into)
            .collect();

        Ok(GqlSparePartConnection {
            items,
            total_count: result.total_count,
            has_more: result.has_more,
        })
    }

    /// Get a single spare part by ID, with loaded relations.
    async fn spare_part(
        &self,
        ctx: &Context<'_>,
        id: Uuid,
    ) -> Result<Option<GqlSparePart>> {
        let state = ctx.data::<AppState>()?;
        let part = state
            .repos
            .spare_parts()
            .get_by_id(id)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        match part {
            None => Ok(None),
            Some(p) => {
                let gql: GqlSparePart = p.into();
                Ok(Some(load_spare_part_relations(state, gql).await?))
            }
        }
    }

    /// List models with optional filtering and pagination.
    async fn models(
        &self,
        ctx: &Context<'_>,
        #[graphql(default)] filter: Option<ModelFilterInput>,
        #[graphql(default)] pagination: Option<PaginationInput>,
    ) -> Result<GqlModelConnection> {
        let state = ctx.data::<AppState>()?;
        let filter = filter.unwrap_or(ModelFilterInput {
            manufacturer: None,
            category: None,
            revision: None,
        });
        let pagination = pagination.unwrap_or(PaginationInput { limit: 50, offset: 0 });
        let core_pagination = crate::types::Pagination {
            limit: pagination.limit,
            offset: pagination.offset,
        };
        let core_filter = to_core_model_filter(&filter);

        let result = state
            .repos
            .models()
            .list(&core_filter, &core_pagination)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        Ok(GqlModelConnection {
            items: result.items.into_iter().map(Into::into).collect(),
            total_count: result.total_count,
            has_more: result.has_more,
        })
    }

    /// Get a single model by ID.
    async fn model(
        &self,
        ctx: &Context<'_>,
        id: Uuid,
    ) -> Result<Option<GqlModel>> {
        let state = ctx.data::<AppState>()?;
        let model = state
            .repos
            .models()
            .get_by_id(id)
            .await
            .map_err(|e| Error::new(e.to_string()))?;
        Ok(model.map(Into::into))
    }

    /// Check software compatibility for a spare part against a given environment.
    async fn check_software_compatibility(
        &self,
        ctx: &Context<'_>,
        spare_part_id: Uuid,
        environment: SoftwareEnvironmentInput,
    ) -> Result<GqlSoftwareCompatibilityCheck> {
        let state = ctx.data::<AppState>()?;
        let part = state
            .repos
            .spare_parts()
            .get_by_id(spare_part_id)
            .await
            .map_err(|e| Error::new(e.to_string()))?
            .ok_or_else(|| Error::new("Spare part not found"))?;

        let requirements = part.software_requirements.clone().unwrap_or(serde_json::json!({}));

        let env_map: HashMap<String, String> = environment
            .versions
            .iter()
            .map(|v| (v.component.clone(), v.version.clone()))
            .collect();

        let mut results = Vec::new();
        let mut all_compatible = true;

        if let Some(reqs) = requirements.as_object() {
            for (component, constraint) in reqs {
                let provided = env_map.get(component).cloned().unwrap_or_default();
                let constraint_str = constraint.as_str().unwrap_or("any");
                let compatible = constraint_str == "any" || !provided.is_empty();

                if !compatible {
                    all_compatible = false;
                }

                results.push(GqlSoftwareCheckResult {
                    component: component.clone(),
                    required: constraint_str.to_string(),
                    provided,
                    compatible,
                });
            }
        }

        Ok(GqlSoftwareCompatibilityCheck {
            spare_part_id,
            compatible: all_compatible,
            results,
        })
    }

    /// Search spare parts using Meilisearch (with TSVECTOR fallback).
    async fn search_spare_parts(
        &self,
        ctx: &Context<'_>,
        query: String,
        #[graphql(default)] pagination: Option<PaginationInput>,
    ) -> Result<GqlSparePartConnection> {
        let state = ctx.data::<AppState>()?;
        let pagination = pagination.unwrap_or(PaginationInput { limit: 50, offset: 0 });
        let core_pagination = crate::types::Pagination {
            limit: pagination.limit,
            offset: pagination.offset,
        };

        // Try Meilisearch first
        if let Some((ids, total_hits)) = state
            .search
            .search_spare_parts(&query, pagination.limit as usize, pagination.offset as usize)
            .await
        {
            let parts_map = state
                .repos
                .spare_parts()
                .get_by_ids(&ids)
                .await
                .map_err(|e| Error::new(e.to_string()))?;

            // Maintain Meilisearch ordering
            let items: Vec<GqlSparePart> = ids
                .iter()
                .filter_map(|id| parts_map.get(id).cloned())
                .map(Into::into)
                .collect();

            let has_more = (pagination.offset as u64 + items.len() as u64) < total_hits;

            return Ok(GqlSparePartConnection {
                items,
                total_count: total_hits as i64,
                has_more,
            });
        }

        // Fallback to TSVECTOR search
        let result = state
            .repos
            .spare_parts()
            .search(&query, &core_pagination)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        Ok(GqlSparePartConnection {
            items: result.items.into_iter().map(Into::into).collect(),
            total_count: result.total_count,
            has_more: result.has_more,
        })
    }

    /// Query audit logs. Requires spare_part:*#manage permission.
    async fn audit_logs(
        &self,
        ctx: &Context<'_>,
        entity_type: Option<String>,
        entity_id: Option<Uuid>,
        #[graphql(default)] pagination: Option<PaginationInput>,
    ) -> Result<GqlAuditLogConnection> {
        let state = ctx.data::<AppState>()?;
        let subject = ctx
            .data::<SubjectContext>()
            .map_err(|_| Error::new("Authentication required"))?;

        state
            .keto
            .require_permission("spare_part", "*", "manage", &subject.subject_id)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        let pagination = pagination.unwrap_or(PaginationInput { limit: 50, offset: 0 });
        let core_pagination = crate::types::Pagination {
            limit: pagination.limit,
            offset: pagination.offset,
        };

        let result = state
            .repos
            .audit()
            .get_audit_logs(entity_type.as_deref(), entity_id, &core_pagination)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        Ok(GqlAuditLogConnection {
            items: result.items.into_iter().map(Into::into).collect(),
            total_count: result.total_count,
            has_more: result.has_more,
        })
    }

    /// Get a bulk operation by ID.
    async fn bulk_operation(
        &self,
        ctx: &Context<'_>,
        id: Uuid,
    ) -> Result<Option<GqlBulkOperation>> {
        let state = ctx.data::<AppState>()?;
        let op = state
            .repos
            .bulk_operations()
            .get_by_id(id)
            .await
            .map_err(|e| Error::new(e.to_string()))?;
        Ok(op.map(Into::into))
    }

    /// List all sync statuses. Requires spare_part:*#manage permission.
    async fn sync_statuses(
        &self,
        ctx: &Context<'_>,
    ) -> Result<Vec<GqlSyncStatus>> {
        let state = ctx.data::<AppState>()?;
        let subject = ctx
            .data::<SubjectContext>()
            .map_err(|_| Error::new("Authentication required"))?;

        state
            .keto
            .require_permission("spare_part", "*", "manage", &subject.subject_id)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        let statuses = state
            .repos
            .sync_status()
            .list_all()
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        Ok(statuses.into_iter().map(Into::into).collect())
    }

    /// Check health of all registered plugins. Requires spare_part:*#manage permission.
    async fn plugin_health(
        &self,
        ctx: &Context<'_>,
    ) -> Result<Vec<GqlPluginHealthResult>> {
        let state = ctx.data::<AppState>()?;
        let subject = ctx
            .data::<SubjectContext>()
            .map_err(|_| Error::new("Authentication required"))?;

        state
            .keto
            .require_permission("spare_part", "*", "manage", &subject.subject_id)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        let health = state.plugins.health_check_all().await;

        Ok(health
            .into_iter()
            .map(|(name, healthy)| GqlPluginHealthResult { name, healthy })
            .collect())
    }
}
