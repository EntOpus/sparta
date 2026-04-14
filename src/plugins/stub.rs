use async_trait::async_trait;
use tracing::info;

use crate::config::ExternalSystemConfig;
use crate::models::SparePart;
use crate::plugins::{SyncPlugin, SyncResult};

pub struct StubErpPlugin {
    name: String,
    system_name: String,
    #[allow(dead_code)]
    base_url: String,
}

impl StubErpPlugin {
    pub fn new(config: &ExternalSystemConfig) -> Self {
        Self {
            name: config.name.clone(),
            system_name: config.name.clone(),
            base_url: config.base_url.clone(),
        }
    }
}

#[async_trait]
impl SyncPlugin for StubErpPlugin {
    fn name(&self) -> &str {
        &self.name
    }

    fn system_name(&self) -> &str {
        &self.system_name
    }

    async fn health_check(&self) -> Result<bool, String> {
        Ok(true)
    }

    async fn sync_parts(&self, parts: &[SparePart]) -> SyncResult {
        info!(
            count = parts.len(),
            system = %self.system_name,
            "Stub sync: would sync parts"
        );
        SyncResult {
            records_synced: parts.len() as i32,
            records_failed: 0,
            errors: vec![],
        }
    }

    async fn fetch_external_references(
        &self,
        _external_id: &str,
    ) -> Result<Option<serde_json::Value>, String> {
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::RetryConfig;

    fn test_config() -> ExternalSystemConfig {
        ExternalSystemConfig {
            name: "test-erp".to_string(),
            base_url: "http://erp.example.com".to_string(),
            api_key: None,
            timeout: 30,
            sync_enabled: true,
            sync_interval: 3600,
            retry: RetryConfig::default(),
        }
    }

    #[test]
    fn test_stub_name_and_system_name() {
        let plugin = StubErpPlugin::new(&test_config());
        assert_eq!(plugin.name(), "test-erp");
        assert_eq!(plugin.system_name(), "test-erp");
    }

    #[tokio::test]
    async fn test_stub_health_check() {
        let plugin = StubErpPlugin::new(&test_config());
        let result = plugin.health_check().await;
        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[tokio::test]
    async fn test_stub_sync_parts() {
        let plugin = StubErpPlugin::new(&test_config());
        let parts = vec![];
        let result = plugin.sync_parts(&parts).await;
        assert_eq!(result.records_synced, 0);
        assert_eq!(result.records_failed, 0);
        assert!(result.errors.is_empty());
    }

    #[tokio::test]
    async fn test_stub_fetch_external_references() {
        let plugin = StubErpPlugin::new(&test_config());
        let result = plugin.fetch_external_references("ext-123").await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }
}
