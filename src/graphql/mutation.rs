use async_graphql::*;
use regex::Regex;
use tracing::error;
use uuid::Uuid;

use crate::platform_events::{EventResource, PlatformEvent};
use crate::AppState;
use crate::middleware::SubjectContext;

use super::query::{
    load_spare_part_relations, GqlBulkOperation, GqlBundleComponent, GqlCompatibility,
    GqlLifecycle, GqlMediaMetadata, GqlModel, GqlSparePart, GqlSyncStatus,
};

pub struct MutationRoot;

// --- Input types ---

#[derive(InputObject)]
pub struct CreateSparePartInput {
    pub name: serde_json::Value,
    pub description: serde_json::Value,
    pub category: String,
    pub subcategory: Option<String>,
    #[graphql(default = false)]
    pub is_bundle: bool,
    pub weight_grams: Option<i32>,
    pub dimensions: Option<serde_json::Value>,
    pub hs_code: Option<String>,
    #[graphql(default)]
    pub tags: Vec<String>,
    pub software_requirements: Option<serde_json::Value>,
    #[graphql(default_with = "serde_json::json!({})")]
    pub metadata: serde_json::Value,
}

#[derive(InputObject)]
pub struct UpdateSparePartInput {
    pub id: Uuid,
    pub name: Option<serde_json::Value>,
    pub description: Option<serde_json::Value>,
    pub category: Option<String>,
    pub subcategory: Option<String>,
    pub weight_grams: Option<i32>,
    pub dimensions: Option<serde_json::Value>,
    pub tags: Option<Vec<String>>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(InputObject)]
pub struct CreateModelInput {
    pub name: String,
    pub manufacturer: String,
    pub revision: Option<i32>,
    pub category: Option<String>,
    #[graphql(default_with = "serde_json::json!({})")]
    pub metadata: serde_json::Value,
}

#[derive(InputObject)]
pub struct UpdateModelInput {
    pub id: Uuid,
    pub name: Option<String>,
    pub manufacturer: Option<String>,
    pub revision: Option<i32>,
    pub category: Option<String>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(InputObject)]
pub struct AddMediaInput {
    pub spare_part_id: Uuid,
    pub media_type: String,
    pub url: String,
    pub alt_text: Option<serde_json::Value>,
    #[graphql(default = 0)]
    pub sort_order: i32,
    #[graphql(default = false)]
    pub is_primary: bool,
    pub file_size: Option<i64>,
    pub mime_type: Option<String>,
}

// --- Helper ---

fn get_subject(ctx: &Context<'_>) -> Result<SubjectContext> {
    ctx.data::<SubjectContext>()
        .cloned()
        .map_err(|_| Error::new("Authentication required: X-Subject-Id header missing"))
}

fn validate_hs_code(hs_code: &str) -> Result<()> {
    let re = Regex::new(r"^\d{4}(\.\d{2}(\.\d{2,4})?)?$").unwrap();
    if !re.is_match(hs_code) {
        return Err(Error::new(format!(
            "Invalid HS code format: {}. Expected format: NNNN, NNNN.NN, or NNNN.NN.NNNN",
            hs_code
        )));
    }
    Ok(())
}

#[Object]
impl MutationRoot {
    // === Spare Part CRUD (5) ===

    /// Create a new spare part.
    async fn create_spare_part(
        &self,
        ctx: &Context<'_>,
        input: CreateSparePartInput,
    ) -> Result<GqlSparePart> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        state
            .keto
            .require_permission("spare_part", "*", "manage", &subject.subject_id)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        if let Some(ref hs) = input.hs_code {
            validate_hs_code(hs)?;
        }

        let part_number = state
            .repos
            .spare_parts()
            .generate_part_number(&input.category)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        let part = state
            .repos
            .spare_parts()
            .create(
                &part_number,
                &input.name,
                &input.description,
                &input.category,
                input.subcategory.as_deref(),
                input.is_bundle,
                input.weight_grams,
                input.dimensions.as_ref(),
                input.hs_code.as_deref(),
                &input.tags,
                input.software_requirements.as_ref(),
                &input.metadata,
                &subject.subject_id,
            )
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        state.search.index_spare_part(&part).await;

        if let Err(e) = state.repos.audit().create_audit_log(
            "spare_part", part.id, "created", &subject.subject_id,
            &serde_json::json!({"part_number": part.part_number}),
        ).await {
            error!("Failed to write audit log: {e}");
        }

        state.events.publish(&PlatformEvent::new(
            "sparta.part.created", &subject.subject_id,
            EventResource { resource_type: "spare_part".into(), resource_id: part.id.to_string(), resource_name: Some(part.part_number.clone()), resource_url: None },
            serde_json::json!({"part_number": part.part_number}), None,
        )).await;

        let gql: GqlSparePart = part.into();
        load_spare_part_relations(state, gql).await
    }

    /// Update an existing spare part.
    async fn update_spare_part(
        &self,
        ctx: &Context<'_>,
        input: UpdateSparePartInput,
    ) -> Result<GqlSparePart> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        state
            .keto
            .require_permission("spare_part", &input.id.to_string(), "edit", &subject.subject_id)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        let part = state
            .repos
            .spare_parts()
            .update(
                input.id,
                input.name.as_ref(),
                input.description.as_ref(),
                input.category.as_deref(),
                input.subcategory.as_deref(),
                input.weight_grams,
                input.dimensions.as_ref(),
                input.tags.as_deref(),
                input.metadata.as_ref(),
                &subject.subject_id,
            )
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        state.search.index_spare_part(&part).await;

        if let Err(e) = state.repos.audit().create_audit_log(
            "spare_part", part.id, "updated", &subject.subject_id,
            &serde_json::json!({"part_number": part.part_number}),
        ).await {
            error!("Failed to write audit log: {e}");
        }

        state.events.publish(&PlatformEvent::new(
            "sparta.part.updated", &subject.subject_id,
            EventResource { resource_type: "spare_part".into(), resource_id: part.id.to_string(), resource_name: Some(part.part_number.clone()), resource_url: None },
            serde_json::json!({"part_number": part.part_number}), None,
        )).await;

        let gql: GqlSparePart = part.into();
        load_spare_part_relations(state, gql).await
    }

    /// Soft-delete a spare part.
    async fn delete_spare_part(
        &self,
        ctx: &Context<'_>,
        id: Uuid,
    ) -> Result<GqlSparePart> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        state.keto.require_permission("spare_part", &id.to_string(), "edit", &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        let part = state.repos.spare_parts().soft_delete(id).await.map_err(|e| Error::new(e.to_string()))?;

        state.search.remove_spare_part(id).await;

        if let Err(e) = state.repos.audit().create_audit_log(
            "spare_part", id, "deleted", &subject.subject_id, &serde_json::json!({}),
        ).await {
            error!("Failed to write audit log: {e}");
        }

        state.events.publish(&PlatformEvent::new(
            "sparta.part.deleted", &subject.subject_id,
            EventResource { resource_type: "spare_part".into(), resource_id: id.to_string(), resource_name: Some(part.part_number.clone()), resource_url: None },
            serde_json::json!({}), None,
        )).await;

        Ok(part.into())
    }

    /// Restore a soft-deleted spare part.
    async fn restore_spare_part(
        &self,
        ctx: &Context<'_>,
        id: Uuid,
    ) -> Result<GqlSparePart> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        state.keto.require_permission("spare_part", &id.to_string(), "edit", &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        let part = state.repos.spare_parts().restore(id).await.map_err(|e| Error::new(e.to_string()))?;

        state.search.index_spare_part(&part).await;

        if let Err(e) = state.repos.audit().create_audit_log(
            "spare_part", id, "restored", &subject.subject_id, &serde_json::json!({}),
        ).await {
            error!("Failed to write audit log: {e}");
        }

        state.events.publish(&PlatformEvent::new(
            "sparta.part.restored", &subject.subject_id,
            EventResource { resource_type: "spare_part".into(), resource_id: id.to_string(), resource_name: Some(part.part_number.clone()), resource_url: None },
            serde_json::json!({}), None,
        )).await;

        let gql: GqlSparePart = part.into();
        load_spare_part_relations(state, gql).await
    }

    /// Transition a spare part's lifecycle state.
    async fn transition_lifecycle(
        &self,
        ctx: &Context<'_>,
        id: Uuid,
        new_lifecycle: GqlLifecycle,
    ) -> Result<GqlSparePart> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        state.keto.require_permission("spare_part", &id.to_string(), "edit", &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        let current = state.repos.spare_parts().get_by_id(id).await
            .map_err(|e| Error::new(e.to_string()))?
            .ok_or_else(|| Error::new("Spare part not found"))?;

        let target = new_lifecycle.to_domain();
        if !current.lifecycle.can_transition_to(&target) {
            return Err(Error::new(format!(
                "Invalid lifecycle transition from {} to {}",
                current.lifecycle, target
            )));
        }

        let part = state.repos.spare_parts().update_lifecycle(id, &target.to_string()).await
            .map_err(|e| Error::new(e.to_string()))?;

        state.search.index_spare_part(&part).await;

        if let Err(e) = state.repos.audit().create_audit_log(
            "spare_part", id, "lifecycle_changed", &subject.subject_id,
            &serde_json::json!({"from": current.lifecycle.to_string(), "to": target.to_string()}),
        ).await {
            error!("Failed to write audit log: {e}");
        }

        state.events.publish(&PlatformEvent::new(
            "sparta.part.lifecycle_changed", &subject.subject_id,
            EventResource { resource_type: "spare_part".into(), resource_id: id.to_string(), resource_name: Some(part.part_number.clone()), resource_url: None },
            serde_json::json!({"from": current.lifecycle.to_string(), "to": target.to_string()}), None,
        )).await;

        let gql: GqlSparePart = part.into();
        load_spare_part_relations(state, gql).await
    }

    // === Compatibility (2) ===

    /// Add a compatibility mapping between a spare part and a model.
    async fn add_compatibility(
        &self,
        ctx: &Context<'_>,
        spare_part_id: Uuid,
        model_id: Uuid,
        applicable_revisions: Option<Vec<String>>,
        notes: Option<String>,
    ) -> Result<GqlCompatibility> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        state.keto.require_permission("spare_part", &spare_part_id.to_string(), "edit", &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        let compat = state.repos.compatibility()
            .add(spare_part_id, model_id, applicable_revisions.as_deref(), notes.as_deref())
            .await.map_err(|e| Error::new(e.to_string()))?;

        if let Err(e) = state.repos.audit().create_audit_log(
            "compatibility", compat.id, "compatibility_added", &subject.subject_id,
            &serde_json::json!({"spare_part_id": spare_part_id.to_string(), "model_id": model_id.to_string()}),
        ).await {
            error!("Failed to write audit log: {e}");
        }

        state.events.publish(&PlatformEvent::new(
            "sparta.compatibility.added", &subject.subject_id,
            EventResource { resource_type: "compatibility".into(), resource_id: compat.id.to_string(), resource_name: None, resource_url: None },
            serde_json::json!({"spare_part_id": spare_part_id.to_string(), "model_id": model_id.to_string()}), None,
        )).await;

        Ok(compat.into())
    }

    /// Remove a compatibility mapping.
    async fn remove_compatibility(
        &self,
        ctx: &Context<'_>,
        id: Uuid,
    ) -> Result<bool> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        let compat = state.repos.compatibility().get_by_id(id).await
            .map_err(|e| Error::new(e.to_string()))?
            .ok_or_else(|| Error::new("Compatibility not found"))?;

        state.keto.require_permission("spare_part", &compat.spare_part_id.to_string(), "edit", &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        state.repos.compatibility().remove(id).await.map_err(|e| Error::new(e.to_string()))?;

        if let Err(e) = state.repos.audit().create_audit_log(
            "compatibility", id, "compatibility_removed", &subject.subject_id, &serde_json::json!({}),
        ).await {
            error!("Failed to write audit log: {e}");
        }

        state.events.publish(&PlatformEvent::new(
            "sparta.compatibility.removed", &subject.subject_id,
            EventResource { resource_type: "compatibility".into(), resource_id: id.to_string(), resource_name: None, resource_url: None },
            serde_json::json!({}), None,
        )).await;

        Ok(true)
    }

    // === Bundle Components (2) ===

    /// Add a component to a bundle.
    async fn add_bundle_component(
        &self,
        ctx: &Context<'_>,
        bundle_id: Uuid,
        component_id: Uuid,
        #[graphql(default = 1)] quantity: i32,
        #[graphql(default = false)] is_optional: bool,
        notes: Option<String>,
    ) -> Result<GqlBundleComponent> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        let bundle = state.repos.spare_parts().get_by_id(bundle_id).await
            .map_err(|e| Error::new(e.to_string()))?
            .ok_or_else(|| Error::new("Bundle not found"))?;

        if !bundle.is_bundle {
            return Err(Error::new(format!("Spare part {} is not a bundle", bundle_id)));
        }

        state.keto.require_permission("spare_part", &bundle_id.to_string(), "edit", &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        let comp = state.repos.bundles()
            .add(bundle_id, component_id, quantity, is_optional, notes.as_deref())
            .await.map_err(|e| Error::new(e.to_string()))?;

        if let Err(e) = state.repos.audit().create_audit_log(
            "bundle_component", comp.id, "bundle_modified", &subject.subject_id,
            &serde_json::json!({"bundle_id": bundle_id.to_string(), "component_id": component_id.to_string(), "action": "added"}),
        ).await {
            error!("Failed to write audit log: {e}");
        }

        state.events.publish(&PlatformEvent::new(
            "sparta.bundle.component_added", &subject.subject_id,
            EventResource { resource_type: "bundle_component".into(), resource_id: comp.id.to_string(), resource_name: None, resource_url: None },
            serde_json::json!({"bundle_id": bundle_id.to_string(), "component_id": component_id.to_string()}), None,
        )).await;

        Ok(comp.into())
    }

    /// Remove a component from a bundle.
    async fn remove_bundle_component(
        &self,
        ctx: &Context<'_>,
        id: Uuid,
    ) -> Result<bool> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        let comp = state.repos.bundles().get_by_id(id).await
            .map_err(|e| Error::new(e.to_string()))?
            .ok_or_else(|| Error::new("Bundle component not found"))?;

        state.keto.require_permission("spare_part", &comp.bundle_id.to_string(), "edit", &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        state.repos.bundles().remove(id).await.map_err(|e| Error::new(e.to_string()))?;

        if let Err(e) = state.repos.audit().create_audit_log(
            "bundle_component", id, "bundle_modified", &subject.subject_id,
            &serde_json::json!({"action": "removed"}),
        ).await {
            error!("Failed to write audit log: {e}");
        }

        state.events.publish(&PlatformEvent::new(
            "sparta.bundle.component_removed", &subject.subject_id,
            EventResource { resource_type: "bundle_component".into(), resource_id: id.to_string(), resource_name: None, resource_url: None },
            serde_json::json!({}), None,
        )).await;

        Ok(true)
    }

    // === Media (3) ===

    /// Add media metadata to a spare part.
    async fn add_media(
        &self,
        ctx: &Context<'_>,
        input: AddMediaInput,
    ) -> Result<GqlMediaMetadata> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        state.keto.require_permission("spare_part", &input.spare_part_id.to_string(), "edit", &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        let media = state.repos.media()
            .add(
                input.spare_part_id, &input.media_type, &input.url,
                input.alt_text.as_ref(), input.sort_order, input.is_primary,
                input.file_size, input.mime_type.as_deref(),
            )
            .await.map_err(|e| Error::new(e.to_string()))?;

        if let Err(e) = state.repos.audit().create_audit_log(
            "media", media.id, "media_added", &subject.subject_id,
            &serde_json::json!({"spare_part_id": input.spare_part_id.to_string(), "url": input.url}),
        ).await {
            error!("Failed to write audit log: {e}");
        }

        state.events.publish(&PlatformEvent::new(
            "sparta.media.added", &subject.subject_id,
            EventResource { resource_type: "media".into(), resource_id: media.id.to_string(), resource_name: None, resource_url: Some(input.url) },
            serde_json::json!({"spare_part_id": input.spare_part_id.to_string()}), None,
        )).await;

        Ok(media.into())
    }

    /// Remove media metadata.
    async fn remove_media(
        &self,
        ctx: &Context<'_>,
        id: Uuid,
    ) -> Result<bool> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        let media = state.repos.media().get_by_id(id).await
            .map_err(|e| Error::new(e.to_string()))?
            .ok_or_else(|| Error::new("Media not found"))?;

        state.keto.require_permission("spare_part", &media.spare_part_id.to_string(), "edit", &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        state.repos.media().remove(id).await.map_err(|e| Error::new(e.to_string()))?;

        if let Err(e) = state.repos.audit().create_audit_log(
            "media", id, "media_removed", &subject.subject_id, &serde_json::json!({}),
        ).await {
            error!("Failed to write audit log: {e}");
        }

        state.events.publish(&PlatformEvent::new(
            "sparta.media.removed", &subject.subject_id,
            EventResource { resource_type: "media".into(), resource_id: id.to_string(), resource_name: None, resource_url: None },
            serde_json::json!({}), None,
        )).await;

        Ok(true)
    }

    /// Set a media item as the primary image for its spare part.
    async fn set_primary_media(
        &self,
        ctx: &Context<'_>,
        id: Uuid,
    ) -> Result<GqlMediaMetadata> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        let existing = state.repos.media().get_by_id(id).await
            .map_err(|e| Error::new(e.to_string()))?
            .ok_or_else(|| Error::new("Media not found"))?;

        state.keto.require_permission("spare_part", &existing.spare_part_id.to_string(), "edit", &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        let media = state.repos.media().set_primary(id).await.map_err(|e| Error::new(e.to_string()))?;

        state.events.publish(&PlatformEvent::new(
            "sparta.media.primary_changed", &subject.subject_id,
            EventResource { resource_type: "media".into(), resource_id: id.to_string(), resource_name: None, resource_url: None },
            serde_json::json!({"spare_part_id": existing.spare_part_id.to_string()}), None,
        )).await;

        Ok(media.into())
    }

    // === Software / HS Code (2) ===

    /// Update software requirements for a spare part.
    async fn update_software_requirements(
        &self,
        ctx: &Context<'_>,
        spare_part_id: Uuid,
        requirements: serde_json::Value,
    ) -> Result<GqlSparePart> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        state.keto.require_permission("spare_part", &spare_part_id.to_string(), "edit", &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        let part = state.repos.spare_parts()
            .update_software_requirements(spare_part_id, &requirements)
            .await.map_err(|e| Error::new(e.to_string()))?;

        state.search.index_spare_part(&part).await;

        if let Err(e) = state.repos.audit().create_audit_log(
            "spare_part", spare_part_id, "updated", &subject.subject_id,
            &serde_json::json!({"software_requirements": requirements}),
        ).await {
            error!("Failed to write audit log: {e}");
        }

        state.events.publish(&PlatformEvent::new(
            "sparta.part.software_requirements_updated", &subject.subject_id,
            EventResource { resource_type: "spare_part".into(), resource_id: spare_part_id.to_string(), resource_name: None, resource_url: None },
            serde_json::json!({}), None,
        )).await;

        Ok(part.into())
    }

    /// Update HS code for a spare part.
    async fn update_hs_code(
        &self,
        ctx: &Context<'_>,
        spare_part_id: Uuid,
        hs_code: Option<String>,
    ) -> Result<GqlSparePart> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        if let Some(ref code) = hs_code {
            validate_hs_code(code)?;
        }

        state.keto.require_permission("spare_part", &spare_part_id.to_string(), "edit", &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        let part = state.repos.spare_parts()
            .update_hs_code(spare_part_id, hs_code.as_deref())
            .await.map_err(|e| Error::new(e.to_string()))?;

        if let Err(e) = state.repos.audit().create_audit_log(
            "spare_part", spare_part_id, "updated", &subject.subject_id,
            &serde_json::json!({"hs_code": hs_code}),
        ).await {
            error!("Failed to write audit log: {e}");
        }

        state.events.publish(&PlatformEvent::new(
            "sparta.part.hs_code_updated", &subject.subject_id,
            EventResource { resource_type: "spare_part".into(), resource_id: spare_part_id.to_string(), resource_name: None, resource_url: None },
            serde_json::json!({"hs_code": hs_code}), None,
        )).await;

        Ok(part.into())
    }

    // === Model CRUD (2) ===

    /// Create a new product model.
    async fn create_model(
        &self,
        ctx: &Context<'_>,
        input: CreateModelInput,
    ) -> Result<GqlModel> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        state.keto.require_permission("product_model", "*", "manage", &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        let model = state.repos.models()
            .create(&input.name, &input.manufacturer, input.revision, input.category.as_deref(), &input.metadata)
            .await.map_err(|e| Error::new(e.to_string()))?;

        if let Err(e) = state.repos.audit().create_audit_log(
            "model", model.id, "created", &subject.subject_id,
            &serde_json::json!({"name": model.name, "manufacturer": model.manufacturer}),
        ).await {
            error!("Failed to write audit log: {e}");
        }

        state.events.publish(&PlatformEvent::new(
            "sparta.model.created", &subject.subject_id,
            EventResource { resource_type: "model".into(), resource_id: model.id.to_string(), resource_name: Some(model.name.clone()), resource_url: None },
            serde_json::json!({"manufacturer": model.manufacturer}), None,
        )).await;

        Ok(model.into())
    }

    /// Update an existing product model.
    async fn update_model(
        &self,
        ctx: &Context<'_>,
        input: UpdateModelInput,
    ) -> Result<GqlModel> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        state.keto.require_permission("product_model", &input.id.to_string(), "edit", &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        let model = state.repos.models()
            .update(input.id, input.name.as_deref(), input.manufacturer.as_deref(), input.revision, input.category.as_deref(), input.metadata.as_ref())
            .await.map_err(|e| Error::new(e.to_string()))?;

        if let Err(e) = state.repos.audit().create_audit_log(
            "model", model.id, "updated", &subject.subject_id, &serde_json::json!({}),
        ).await {
            error!("Failed to write audit log: {e}");
        }

        state.events.publish(&PlatformEvent::new(
            "sparta.model.updated", &subject.subject_id,
            EventResource { resource_type: "model".into(), resource_id: model.id.to_string(), resource_name: Some(model.name.clone()), resource_url: None },
            serde_json::json!({}), None,
        )).await;

        Ok(model.into())
    }

    // === Bulk Operations (5) ===

    /// Bulk soft-delete spare parts.
    async fn bulk_delete_spare_parts(
        &self,
        ctx: &Context<'_>,
        ids: Vec<Uuid>,
    ) -> Result<GqlBulkOperation> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        state.keto.require_permission("spare_part", "*", "manage", &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        let bulk_op = state.repos.bulk_operations()
            .create("delete", &serde_json::json!({"ids": ids}), ids.len() as i32, &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        let (mut success, mut failure) = (0i32, 0i32);
        let mut errors = Vec::new();

        for id in &ids {
            match state.repos.spare_parts().soft_delete(*id).await {
                Ok(_) => {
                    state.search.remove_spare_part(*id).await;
                    success += 1;
                }
                Err(e) => {
                    failure += 1;
                    errors.push(serde_json::json!({"entity_id": id.to_string(), "error": e.to_string()}));
                }
            }
        }

        let result = state.repos.bulk_operations()
            .update(bulk_op.id, success, failure, &serde_json::Value::Array(errors))
            .await.map_err(|e| Error::new(e.to_string()))?;

        state.events.publish(&PlatformEvent::new(
            "sparta.bulk.delete", &subject.subject_id,
            EventResource { resource_type: "bulk_operation".into(), resource_id: result.id.to_string(), resource_name: None, resource_url: None },
            serde_json::json!({"total": result.total_count, "success": result.success_count, "failure": result.failure_count}), None,
        )).await;

        Ok(result.into())
    }

    /// Bulk restore soft-deleted spare parts.
    async fn bulk_restore_spare_parts(
        &self,
        ctx: &Context<'_>,
        ids: Vec<Uuid>,
    ) -> Result<GqlBulkOperation> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        state.keto.require_permission("spare_part", "*", "manage", &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        let bulk_op = state.repos.bulk_operations()
            .create("restore", &serde_json::json!({"ids": ids}), ids.len() as i32, &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        let (mut success, mut failure) = (0i32, 0i32);
        let mut errors = Vec::new();

        for id in &ids {
            match state.repos.spare_parts().restore(*id).await {
                Ok(part) => {
                    state.search.index_spare_part(&part).await;
                    success += 1;
                }
                Err(e) => {
                    failure += 1;
                    errors.push(serde_json::json!({"entity_id": id.to_string(), "error": e.to_string()}));
                }
            }
        }

        let result = state.repos.bulk_operations()
            .update(bulk_op.id, success, failure, &serde_json::Value::Array(errors))
            .await.map_err(|e| Error::new(e.to_string()))?;

        state.events.publish(&PlatformEvent::new(
            "sparta.bulk.restore", &subject.subject_id,
            EventResource { resource_type: "bulk_operation".into(), resource_id: result.id.to_string(), resource_name: None, resource_url: None },
            serde_json::json!({"total": result.total_count, "success": result.success_count, "failure": result.failure_count}), None,
        )).await;

        Ok(result.into())
    }

    /// Bulk transition lifecycle for spare parts.
    async fn bulk_transition_lifecycle(
        &self,
        ctx: &Context<'_>,
        ids: Vec<Uuid>,
        new_lifecycle: GqlLifecycle,
    ) -> Result<GqlBulkOperation> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        state.keto.require_permission("spare_part", "*", "manage", &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        let target = new_lifecycle.to_domain();
        let bulk_op = state.repos.bulk_operations()
            .create("lifecycle_change", &serde_json::json!({"ids": ids, "target": target.to_string()}), ids.len() as i32, &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        let (mut success, mut failure) = (0i32, 0i32);
        let mut errors = Vec::new();

        for id in &ids {
            let current = state.repos.spare_parts().get_by_id(*id).await;
            match current {
                Ok(Some(part)) if part.lifecycle.can_transition_to(&target) => {
                    match state.repos.spare_parts().update_lifecycle(*id, &target.to_string()).await {
                        Ok(updated) => {
                            state.search.index_spare_part(&updated).await;
                            success += 1;
                        }
                        Err(e) => {
                            failure += 1;
                            errors.push(serde_json::json!({"entity_id": id.to_string(), "error": e.to_string()}));
                        }
                    }
                }
                Ok(Some(part)) => {
                    failure += 1;
                    errors.push(serde_json::json!({"entity_id": id.to_string(), "error": format!("Invalid transition from {} to {}", part.lifecycle, target)}));
                }
                Ok(None) => {
                    failure += 1;
                    errors.push(serde_json::json!({"entity_id": id.to_string(), "error": "Not found"}));
                }
                Err(e) => {
                    failure += 1;
                    errors.push(serde_json::json!({"entity_id": id.to_string(), "error": e.to_string()}));
                }
            }
        }

        let result = state.repos.bulk_operations()
            .update(bulk_op.id, success, failure, &serde_json::Value::Array(errors))
            .await.map_err(|e| Error::new(e.to_string()))?;

        state.events.publish(&PlatformEvent::new(
            "sparta.bulk.lifecycle_change", &subject.subject_id,
            EventResource { resource_type: "bulk_operation".into(), resource_id: result.id.to_string(), resource_name: None, resource_url: None },
            serde_json::json!({"target": target.to_string(), "total": result.total_count, "success": result.success_count}), None,
        )).await;

        Ok(result.into())
    }

    /// Bulk add tags to spare parts.
    async fn bulk_add_tags(
        &self,
        ctx: &Context<'_>,
        ids: Vec<Uuid>,
        tags: Vec<String>,
    ) -> Result<GqlBulkOperation> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        state.keto.require_permission("spare_part", "*", "manage", &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        let bulk_op = state.repos.bulk_operations()
            .create("add_tags", &serde_json::json!({"ids": ids, "tags": tags}), ids.len() as i32, &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        let (mut success, mut failure) = (0i32, 0i32);
        let mut errors = Vec::new();

        for id in &ids {
            match state.repos.spare_parts().get_by_id(*id).await {
                Ok(Some(part)) => {
                    let mut new_tags = part.tags.clone();
                    for tag in &tags {
                        if !new_tags.contains(tag) {
                            new_tags.push(tag.clone());
                        }
                    }
                    match state.repos.spare_parts().update_tags(*id, &new_tags).await {
                        Ok(updated) => {
                            state.search.index_spare_part(&updated).await;
                            success += 1;
                        }
                        Err(e) => {
                            failure += 1;
                            errors.push(serde_json::json!({"entity_id": id.to_string(), "error": e.to_string()}));
                        }
                    }
                }
                Ok(None) => {
                    failure += 1;
                    errors.push(serde_json::json!({"entity_id": id.to_string(), "error": "Not found"}));
                }
                Err(e) => {
                    failure += 1;
                    errors.push(serde_json::json!({"entity_id": id.to_string(), "error": e.to_string()}));
                }
            }
        }

        let result = state.repos.bulk_operations()
            .update(bulk_op.id, success, failure, &serde_json::Value::Array(errors))
            .await.map_err(|e| Error::new(e.to_string()))?;

        state.events.publish(&PlatformEvent::new(
            "sparta.bulk.add_tags", &subject.subject_id,
            EventResource { resource_type: "bulk_operation".into(), resource_id: result.id.to_string(), resource_name: None, resource_url: None },
            serde_json::json!({"tags": tags, "total": result.total_count, "success": result.success_count}), None,
        )).await;

        Ok(result.into())
    }

    /// Bulk remove tags from spare parts.
    async fn bulk_remove_tags(
        &self,
        ctx: &Context<'_>,
        ids: Vec<Uuid>,
        tags: Vec<String>,
    ) -> Result<GqlBulkOperation> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        state.keto.require_permission("spare_part", "*", "manage", &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        let bulk_op = state.repos.bulk_operations()
            .create("remove_tags", &serde_json::json!({"ids": ids, "tags": tags}), ids.len() as i32, &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        let (mut success, mut failure) = (0i32, 0i32);
        let mut errors = Vec::new();

        for id in &ids {
            match state.repos.spare_parts().get_by_id(*id).await {
                Ok(Some(part)) => {
                    let new_tags: Vec<String> = part.tags.into_iter().filter(|t| !tags.contains(t)).collect();
                    match state.repos.spare_parts().update_tags(*id, &new_tags).await {
                        Ok(updated) => {
                            state.search.index_spare_part(&updated).await;
                            success += 1;
                        }
                        Err(e) => {
                            failure += 1;
                            errors.push(serde_json::json!({"entity_id": id.to_string(), "error": e.to_string()}));
                        }
                    }
                }
                Ok(None) => {
                    failure += 1;
                    errors.push(serde_json::json!({"entity_id": id.to_string(), "error": "Not found"}));
                }
                Err(e) => {
                    failure += 1;
                    errors.push(serde_json::json!({"entity_id": id.to_string(), "error": e.to_string()}));
                }
            }
        }

        let result = state.repos.bulk_operations()
            .update(bulk_op.id, success, failure, &serde_json::Value::Array(errors))
            .await.map_err(|e| Error::new(e.to_string()))?;

        state.events.publish(&PlatformEvent::new(
            "sparta.bulk.remove_tags", &subject.subject_id,
            EventResource { resource_type: "bulk_operation".into(), resource_id: result.id.to_string(), resource_name: None, resource_url: None },
            serde_json::json!({"tags": tags, "total": result.total_count, "success": result.success_count}), None,
        )).await;

        Ok(result.into())
    }

    // === Sync Trigger (1) ===

    /// Trigger a sync with an external system plugin.
    async fn trigger_sync(
        &self,
        ctx: &Context<'_>,
        system_name: String,
    ) -> Result<GqlSyncStatus> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        state.keto.require_permission("spare_part", "*", "manage", &subject.subject_id)
            .await.map_err(|e| Error::new(e.to_string()))?;

        let plugin = state.plugins.get(&system_name)
            .ok_or_else(|| Error::new(format!("Plugin not found: {}", system_name)))?
            .clone();

        // Update sync status to in_progress
        let _ = state.repos.sync_status()
            .upsert(&system_name, "in_progress", None, 0, 0)
            .await.map_err(|e| Error::new(e.to_string()))?;

        // Fetch all active spare parts
        let parts = state.repos.spare_parts().list_all_active().await
            .map_err(|e| Error::new(e.to_string()))?;

        // Run sync
        let sync_result = plugin.sync_parts(&parts).await;

        // Determine status
        let status = if sync_result.records_failed == 0 {
            "success"
        } else if sync_result.records_synced == 0 {
            "failed"
        } else {
            "partial_success"
        };

        let error_message = if sync_result.errors.is_empty() {
            None
        } else {
            Some(serde_json::to_string(&sync_result.errors).unwrap_or_default())
        };

        let sync_status = state.repos.sync_status()
            .upsert(&system_name, status, error_message.as_deref(), sync_result.records_synced, sync_result.records_failed)
            .await.map_err(|e| Error::new(e.to_string()))?;

        state.events.publish(&PlatformEvent::new(
            "sparta.sync.completed", &subject.subject_id,
            EventResource { resource_type: "sync_status".into(), resource_id: sync_status.id.to_string(), resource_name: Some(system_name), resource_url: None },
            serde_json::json!({"status": status, "synced": sync_result.records_synced, "failed": sync_result.records_failed}), None,
        )).await;

        Ok(sync_status.into())
    }
}
