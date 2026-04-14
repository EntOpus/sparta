use crate::config::SearchConfig;
use crate::models::SparePart;
use meilisearch_sdk::client::Client as MeiliClient;
use tracing::{debug, error, info};
use uuid::Uuid;

#[derive(Clone)]
pub struct SearchClient {
    client: Option<MeiliClient>,
    index_prefix: String,
}

impl SearchClient {
    pub fn new(config: &SearchConfig) -> Self {
        match &config.meilisearch_url {
            Some(url) => {
                let api_key = config.meilisearch_api_key.as_deref().unwrap_or("");
                let client = MeiliClient::new(url, Some(api_key)).unwrap();
                info!(url = %url, prefix = %config.index_prefix, "Meilisearch client configured");
                Self {
                    client: Some(client),
                    index_prefix: config.index_prefix.clone(),
                }
            }
            None => {
                info!("Meilisearch not configured — using TSVECTOR fallback");
                Self {
                    client: None,
                    index_prefix: config.index_prefix.clone(),
                }
            }
        }
    }

    pub async fn index_spare_part(&self, part: &SparePart) {
        let Some(ref client) = self.client else {
            return;
        };

        let index_name = format!("{}_spare_parts", self.index_prefix);
        let index = client.index(index_name);

        let doc = serde_json::json!({
            "id": part.id.to_string(),
            "part_number": part.part_number,
            "name_en": part.name.get("en").cloned().unwrap_or_default(),
            "name_de": part.name.get("de").cloned().unwrap_or_default(),
            "description_en": part.description.get("en").cloned().unwrap_or_default(),
            "category": part.category,
            "subcategory": part.subcategory,
            "lifecycle": part.lifecycle.to_string(),
            "tags": part.tags,
            "hs_code": part.hs_code,
        });

        match index.add_documents(&[doc], Some("id")).await {
            Ok(_) => {
                debug!(part_id = %part.id, "Spare part indexed in Meilisearch");
            }
            Err(e) => {
                error!(part_id = %part.id, "Failed to index spare part in Meilisearch: {e}");
            }
        }
    }

    pub async fn remove_spare_part(&self, id: Uuid) {
        let Some(ref client) = self.client else {
            return;
        };

        let index_name = format!("{}_spare_parts", self.index_prefix);
        let index = client.index(index_name);

        match index.delete_document(&id.to_string()).await {
            Ok(_) => {
                debug!(part_id = %id, "Spare part removed from Meilisearch index");
            }
            Err(e) => {
                error!(part_id = %id, "Failed to remove spare part from Meilisearch: {e}");
            }
        }
    }

    pub async fn search_spare_parts(
        &self,
        query: &str,
        limit: usize,
        offset: usize,
    ) -> Option<(Vec<Uuid>, u64)> {
        let client = self.client.as_ref()?;

        let index_name = format!("{}_spare_parts", self.index_prefix);
        let index = client.index(index_name);

        match index
            .search()
            .with_query(query)
            .with_limit(limit)
            .with_offset(offset)
            .execute::<serde_json::Value>()
            .await
        {
            Ok(results) => {
                let total = results.estimated_total_hits.unwrap_or(0) as u64;
                let ids: Vec<Uuid> = results
                    .hits
                    .iter()
                    .filter_map(|hit| {
                        hit.result
                            .get("id")
                            .and_then(|v: &serde_json::Value| v.as_str())
                            .and_then(|s: &str| s.parse::<Uuid>().ok())
                    })
                    .collect();
                Some((ids, total))
            }
            Err(e) => {
                error!("Meilisearch search failed: {e}");
                None
            }
        }
    }

    pub async fn sync_all(&self, parts: &[SparePart]) {
        let Some(ref client) = self.client else {
            return;
        };

        let index_name = format!("{}_spare_parts", self.index_prefix);
        let index = client.index(index_name);

        let docs: Vec<serde_json::Value> = parts
            .iter()
            .map(|part| {
                serde_json::json!({
                    "id": part.id.to_string(),
                    "part_number": part.part_number,
                    "name_en": part.name.get("en").cloned().unwrap_or_default(),
                    "name_de": part.name.get("de").cloned().unwrap_or_default(),
                    "description_en": part.description.get("en").cloned().unwrap_or_default(),
                    "category": part.category,
                    "subcategory": part.subcategory,
                    "lifecycle": part.lifecycle.to_string(),
                    "tags": part.tags,
                    "hs_code": part.hs_code,
                })
            })
            .collect();

        match index.add_documents(&docs, Some("id")).await {
            Ok(_) => {
                info!(count = parts.len(), "Meilisearch index synced");
            }
            Err(e) => {
                error!("Failed to sync Meilisearch index: {e}");
            }
        }
    }

    pub fn is_configured(&self) -> bool {
        self.client.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_without_meilisearch() {
        let config = SearchConfig {
            meilisearch_url: None,
            meilisearch_api_key: None,
            index_prefix: "test".to_string(),
            sync_on_startup: false,
        };
        let client = SearchClient::new(&config);
        assert!(!client.is_configured());
    }

    #[test]
    fn test_new_with_meilisearch() {
        let config = SearchConfig {
            meilisearch_url: Some("http://localhost:7700".to_string()),
            meilisearch_api_key: Some("test-key".to_string()),
            index_prefix: "sparta".to_string(),
            sync_on_startup: true,
        };
        let client = SearchClient::new(&config);
        assert!(client.is_configured());
        assert_eq!(client.index_prefix, "sparta");
    }

    #[tokio::test]
    async fn test_index_spare_part_without_meilisearch() {
        let config = SearchConfig {
            meilisearch_url: None,
            meilisearch_api_key: None,
            index_prefix: "test".to_string(),
            sync_on_startup: false,
        };
        let client = SearchClient::new(&config);

        let part = crate::models::SparePart {
            id: Uuid::new_v4(),
            part_number: "SP-TEST-001".to_string(),
            name: [("en".to_string(), "Test Part".to_string())]
                .into_iter()
                .collect(),
            description: std::collections::HashMap::new(),
            category: "test".to_string(),
            subcategory: None,
            lifecycle: crate::types::Lifecycle::Active,
            is_bundle: false,
            weight_grams: None,
            dimensions: None,
            hs_code: None,
            tags: vec![],
            software_requirements: None,
            metadata: serde_json::json!({}),
            created_by: "test".to_string(),
            updated_by: "test".to_string(),
            deleted_at: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };

        // Should not panic
        client.index_spare_part(&part).await;
    }

    #[tokio::test]
    async fn test_search_without_meilisearch_returns_none() {
        let config = SearchConfig {
            meilisearch_url: None,
            meilisearch_api_key: None,
            index_prefix: "test".to_string(),
            sync_on_startup: false,
        };
        let client = SearchClient::new(&config);

        let result = client.search_spare_parts("brake", 10, 0).await;
        assert!(result.is_none());
    }
}
