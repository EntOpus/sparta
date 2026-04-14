use std::collections::HashMap;
use std::sync::Arc;

use super::SyncPlugin;

pub struct PluginRegistry {
    plugins: HashMap<String, Arc<dyn SyncPlugin>>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        Self {
            plugins: HashMap::new(),
        }
    }

    pub fn register(&mut self, plugin: Arc<dyn SyncPlugin>) {
        let name = plugin.name().to_string();
        self.plugins.insert(name, plugin);
    }

    pub fn get(&self, name: &str) -> Option<&Arc<dyn SyncPlugin>> {
        self.plugins.get(name)
    }

    pub fn all(&self) -> Vec<&Arc<dyn SyncPlugin>> {
        self.plugins.values().collect()
    }

    pub async fn health_check_all(&self) -> HashMap<String, bool> {
        let mut results = HashMap::new();
        for (name, plugin) in &self.plugins {
            let healthy = plugin.health_check().await.unwrap_or_default();
            results.insert(name.clone(), healthy);
        }
        results
    }
}

impl Default for PluginRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::stub::StubErpPlugin;
    use crate::config::ExternalSystemConfig;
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
    fn test_registry_new() {
        let registry = PluginRegistry::new();
        assert!(registry.all().is_empty());
    }

    #[test]
    fn test_registry_register_and_get() {
        let mut registry = PluginRegistry::new();
        let plugin = Arc::new(StubErpPlugin::new(&test_config()));
        registry.register(plugin);
        assert_eq!(registry.all().len(), 1);
        assert!(registry.get("test-erp").is_some());
        assert!(registry.get("nonexistent").is_none());
    }

    #[tokio::test]
    async fn test_registry_health_check_all() {
        let mut registry = PluginRegistry::new();
        let plugin = Arc::new(StubErpPlugin::new(&test_config()));
        registry.register(plugin);
        let results = registry.health_check_all().await;
        assert_eq!(results.len(), 1);
        // StubErpPlugin always returns Ok(true) for health_check
        assert_eq!(results.get("test-erp"), Some(&true));
    }
}
