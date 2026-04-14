pub mod config;
pub mod db;
pub mod error;
pub mod events;
pub mod graphql;
pub mod handlers;
pub mod keto;
pub mod middleware;
pub mod models;
pub mod observability;
pub mod platform_events;
pub mod plugins;
pub mod search;
pub mod types;

use std::sync::Arc;

use db::DatabaseManager;
use db::repositories::RepositoryManager;
use events::EventPublisher;
use keto::KetoClient;
use plugins::registry::PluginRegistry;
use search::SearchClient;

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseManager,
    pub repos: RepositoryManager,
    pub config: config::AppConfig,
    pub events: EventPublisher,
    pub keto: KetoClient,
    pub search: SearchClient,
    pub plugins: Arc<PluginRegistry>,
}
