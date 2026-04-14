use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub nats: NatsConfig,
    pub keto: KetoConfig,
    pub rate_limiting: RateLimitConfig,
    pub observability: ObservabilityConfig,
    pub uploads: UploadConfig,
    pub search: SearchConfig,
    #[serde(default)]
    pub external_systems: HashMap<String, ExternalSystemConfig>,
    pub plugins: PluginConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub timeout_seconds: u64,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: "0.0.0.0".to_string(),
            port: 3001,
            timeout_seconds: 30,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
    pub min_connections: u32,
    pub run_migrations: bool,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            url: "postgresql://sparta:password@localhost:5432/sparta".to_string(),
            max_connections: 20,
            min_connections: 5,
            run_migrations: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NatsConfig {
    pub url: Option<String>,
    pub stream_name: String,
    pub max_age_days: u64,
}

impl Default for NatsConfig {
    fn default() -> Self {
        Self {
            url: None,
            stream_name: "SPARTA_EVENTS".to_string(),
            max_age_days: 30,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KetoConfig {
    pub read_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimitConfig {
    pub enabled: bool,
    pub global_limit: u32,
    pub per_user_limit: u32,
    pub per_ip_limit: u32,
    pub burst_size: u32,
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            global_limit: 10000,
            per_user_limit: 1000,
            per_ip_limit: 100,
            burst_size: 10,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ObservabilityConfig {
    pub logging: LoggingConfig,
    pub tracing: TracingConfig,
    pub metrics: MetricsConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    pub format: String,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            format: "pretty".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TracingConfig {
    pub enabled: bool,
    pub otlp_endpoint: String,
    pub sampling_ratio: f64,
}

impl Default for TracingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            otlp_endpoint: "http://localhost:4317".to_string(),
            sampling_ratio: 0.1,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsConfig {
    pub enabled: bool,
}

impl Default for MetricsConfig {
    fn default() -> Self {
        Self { enabled: true }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadConfig {
    pub max_file_size: u64,
    pub allowed_types: Vec<String>,
    pub upload_dir: String,
}

impl Default for UploadConfig {
    fn default() -> Self {
        Self {
            max_file_size: 10_485_760,
            allowed_types: vec![
                "image/jpeg".to_string(),
                "image/png".to_string(),
                "image/webp".to_string(),
                "video/mp4".to_string(),
                "model/gltf-binary".to_string(),
                "model/gltf+json".to_string(),
            ],
            upload_dir: "uploads".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchConfig {
    pub meilisearch_url: Option<String>,
    pub meilisearch_api_key: Option<String>,
    pub index_prefix: String,
    pub sync_on_startup: bool,
}

impl Default for SearchConfig {
    fn default() -> Self {
        Self {
            meilisearch_url: None,
            meilisearch_api_key: None,
            index_prefix: "sparta".to_string(),
            sync_on_startup: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalSystemConfig {
    pub name: String,
    pub base_url: String,
    pub api_key: Option<String>,
    pub timeout: u64,
    pub sync_enabled: bool,
    pub sync_interval: u64,
    pub retry: RetryConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryConfig {
    pub max_retries: u32,
    pub initial_delay_ms: u64,
    pub max_delay_ms: u64,
    pub backoff_multiplier: f64,
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            max_retries: 3,
            initial_delay_ms: 1000,
            max_delay_ms: 30000,
            backoff_multiplier: 2.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginConfig {
    pub plugin_dir: String,
    pub enabled_plugins: Vec<String>,
}

impl Default for PluginConfig {
    fn default() -> Self {
        Self {
            plugin_dir: "plugins".to_string(),
            enabled_plugins: vec![],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_server_config_default() {
        let config = ServerConfig::default();
        assert_eq!(config.host, "0.0.0.0");
        assert_eq!(config.port, 3001);
        assert_eq!(config.timeout_seconds, 30);
    }

    #[test]
    fn test_database_config_default() {
        let config = DatabaseConfig::default();
        assert!(config.url.contains("sparta"));
        assert_eq!(config.max_connections, 20);
        assert_eq!(config.min_connections, 5);
        assert!(config.run_migrations);
    }

    #[test]
    fn test_nats_config_default() {
        let config = NatsConfig::default();
        assert!(config.url.is_none());
        assert_eq!(config.stream_name, "SPARTA_EVENTS");
        assert_eq!(config.max_age_days, 30);
    }

    #[test]
    fn test_keto_config_default() {
        let config = KetoConfig::default();
        assert!(config.read_url.is_none());
    }

    #[test]
    fn test_rate_limit_config_default() {
        let config = RateLimitConfig::default();
        assert!(config.enabled);
        assert_eq!(config.global_limit, 10000);
        assert_eq!(config.per_user_limit, 1000);
        assert_eq!(config.per_ip_limit, 100);
        assert_eq!(config.burst_size, 10);
    }

    #[test]
    fn test_observability_config_default() {
        let config = ObservabilityConfig::default();
        assert_eq!(config.logging.level, "info");
        assert_eq!(config.logging.format, "pretty");
        assert!(!config.tracing.enabled);
        assert_eq!(config.tracing.otlp_endpoint, "http://localhost:4317");
        assert_eq!(config.tracing.sampling_ratio, 0.1);
        assert!(config.metrics.enabled);
    }

    #[test]
    fn test_upload_config_default() {
        let config = UploadConfig::default();
        assert_eq!(config.max_file_size, 10_485_760);
        assert_eq!(config.allowed_types.len(), 6);
        assert_eq!(config.upload_dir, "uploads");
    }

    #[test]
    fn test_search_config_default() {
        let config = SearchConfig::default();
        assert!(config.meilisearch_url.is_none());
        assert!(config.meilisearch_api_key.is_none());
        assert_eq!(config.index_prefix, "sparta");
        assert!(config.sync_on_startup);
    }

    #[test]
    fn test_retry_config_default() {
        let config = RetryConfig::default();
        assert_eq!(config.max_retries, 3);
        assert_eq!(config.initial_delay_ms, 1000);
        assert_eq!(config.max_delay_ms, 30000);
        assert_eq!(config.backoff_multiplier, 2.0);
    }

    #[test]
    fn test_plugin_config_default() {
        let config = PluginConfig::default();
        assert_eq!(config.plugin_dir, "plugins");
        assert!(config.enabled_plugins.is_empty());
    }

    #[test]
    fn test_config_serde_roundtrip() {
        let config = AppConfig {
            server: ServerConfig::default(),
            database: DatabaseConfig::default(),
            nats: NatsConfig::default(),
            keto: KetoConfig::default(),
            rate_limiting: RateLimitConfig::default(),
            observability: ObservabilityConfig::default(),
            uploads: UploadConfig::default(),
            search: SearchConfig::default(),
            external_systems: HashMap::new(),
            plugins: PluginConfig::default(),
        };
        let json = serde_json::to_string(&config).unwrap();
        let deserialized: AppConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.server.port, config.server.port);
        assert_eq!(deserialized.nats.stream_name, config.nats.stream_name);
        assert_eq!(
            deserialized.rate_limiting.global_limit,
            config.rate_limiting.global_limit
        );
        assert_eq!(deserialized.search.index_prefix, "sparta");
        assert_eq!(deserialized.uploads.max_file_size, 10_485_760);
    }
}
