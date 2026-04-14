pub mod registry;
pub mod stub;

use async_trait::async_trait;

use crate::models::SparePart;

#[async_trait]
pub trait SyncPlugin: Send + Sync {
    fn name(&self) -> &str;
    fn system_name(&self) -> &str;

    async fn health_check(&self) -> Result<bool, String>;

    async fn sync_parts(&self, parts: &[SparePart]) -> SyncResult;

    async fn fetch_external_references(
        &self,
        external_id: &str,
    ) -> Result<Option<serde_json::Value>, String>;
}

#[derive(Debug, Clone)]
pub struct SyncResult {
    pub records_synced: i32,
    pub records_failed: i32,
    pub errors: Vec<SyncError>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct SyncError {
    pub entity_id: String,
    pub message: String,
}
