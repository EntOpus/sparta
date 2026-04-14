use anyhow::Result;
use axum::{
    middleware as axum_middleware,
    routing::get,
    Router,
};
use axum::http::StatusCode;
use config::{Config, Environment, File};
use std::{net::SocketAddr, sync::Arc, time::Duration};
use tokio::signal;
use tower_http::{
    cors::CorsLayer,
    timeout::TimeoutLayer,
    trace::{DefaultMakeSpan, TraceLayer},
};
use tracing::{error, info};

use sparta::config::AppConfig;
use sparta::db::DatabaseManager;
use sparta::db::repositories::RepositoryManager;
use sparta::events::EventPublisher;
use sparta::graphql::schema::{build_schema, graphql_handler, graphql_playground};
use sparta::handlers::health;
use sparta::keto::KetoClient;
use sparta::middleware::{auth, rate_limit};
use sparta::observability;
use sparta::plugins::registry::PluginRegistry;
use sparta::plugins::stub::StubErpPlugin;
use sparta::search::SearchClient;
use sparta::AppState;

fn load_config() -> Result<AppConfig> {
    let config = Config::builder()
        .add_source(File::with_name("config/default").required(false))
        .add_source(File::with_name("config/local").required(false))
        .add_source(Environment::with_prefix("SPARTA").separator("__"))
        .set_default("server.host", "0.0.0.0")?
        .set_default("server.port", 3001)?
        .set_default("server.timeout_seconds", 30)?
        .set_default("database.max_connections", 20)?
        .set_default("database.min_connections", 5)?
        .set_default("database.run_migrations", true)?
        .set_default("nats.stream_name", "SPARTA_EVENTS")?
        .set_default("nats.max_age_days", 30_i64)?
        .set_default("rate_limiting.enabled", true)?
        .set_default("rate_limiting.global_limit", 10000)?
        .set_default("rate_limiting.per_user_limit", 1000)?
        .set_default("rate_limiting.per_ip_limit", 100)?
        .set_default("rate_limiting.burst_size", 10)?
        .set_default("observability.logging.level", "info")?
        .set_default("observability.logging.format", "pretty")?
        .set_default("observability.tracing.enabled", false)?
        .set_default("observability.tracing.otlp_endpoint", "http://localhost:4317")?
        .set_default("observability.tracing.sampling_ratio", 0.1)?
        .set_default("observability.metrics.enabled", true)?
        .set_default("search.index_prefix", "sparta")?
        .set_default("search.sync_on_startup", true)?
        .set_default("uploads.max_file_size", 10_485_760_i64)?
        .set_default("uploads.upload_dir", "uploads")?
        .set_default("plugins.plugin_dir", "plugins")?
        .build()?;

    let app_config: AppConfig = config.try_deserialize()?;
    Ok(app_config)
}

async fn init_app_with_config(config: AppConfig) -> Result<AppState> {
    info!("Initializing Sparta application");

    let db = DatabaseManager::new(
        &config.database.url,
        config.database.max_connections,
        config.database.min_connections,
    )
    .await?;

    if config.database.run_migrations {
        info!("Running database migrations");
        db.run_migrations().await?;
        info!("Database migrations completed");
    }

    let repos = RepositoryManager::new(db.pool().clone());

    let events = EventPublisher::new(
        config.nats.url.as_deref(),
        config.nats.stream_name.clone(),
        config.nats.max_age_days,
    )
    .await?;

    let keto = KetoClient::new(config.keto.read_url.clone());

    let search = SearchClient::new(&config.search);

    let mut plugin_registry = PluginRegistry::new();

    for (name, ext_config) in &config.external_systems {
        if ext_config.sync_enabled {
            let plugin = Arc::new(StubErpPlugin::new(ext_config));
            plugin_registry.register(plugin);
            info!(system = %name, "Registered sync plugin");
        }
    }

    // Sync Meilisearch index on startup if configured
    if config.search.sync_on_startup && search.is_configured() {
        match repos.spare_parts().list_all_active().await {
            Ok(parts) => {
                search.sync_all(&parts).await;
                info!(count = parts.len(), "Meilisearch index synced on startup");
            }
            Err(e) => {
                error!("Failed to load spare parts for Meilisearch sync: {}", e);
            }
        }
    }

    Ok(AppState {
        db,
        repos,
        config,
        events,
        keto,
        search,
        plugins: Arc::new(plugin_registry),
    })
}

fn create_router(state: AppState, prometheus_registry: prometheus::Registry) -> Router {
    let schema = build_schema(state.clone());
    let rate_limit_state = rate_limit::RateLimitState::new(&state.config.rate_limiting);
    let timeout_seconds = state.config.server.timeout_seconds;

    let health_routes = Router::new()
        .route("/health", get(health::health_check))
        .route("/ready", get(health::readiness_check))
        .route("/live", get(health::liveness_check))
        .with_state(state);

    let graphql_routes = Router::new()
        .route("/graphql", get(graphql_playground).post(graphql_handler))
        .with_state(schema);

    let metrics_routes = Router::new()
        .route("/metrics", get(metrics_handler))
        .with_state(prometheus_registry);

    health_routes
        .merge(graphql_routes)
        .merge(metrics_routes)
        .layer(axum_middleware::from_fn_with_state(
            rate_limit_state,
            rate_limit::rate_limit_middleware,
        ))
        .layer(axum_middleware::from_fn(auth::extract_subject))
        .layer(TimeoutLayer::with_status_code(StatusCode::REQUEST_TIMEOUT, Duration::from_secs(timeout_seconds)))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http().make_span_with(DefaultMakeSpan::default()))
}

async fn metrics_handler(
    axum::extract::State(registry): axum::extract::State<prometheus::Registry>,
) -> Result<String, StatusCode> {
    use prometheus::Encoder;
    let encoder = prometheus::TextEncoder::new();
    let metric_families = registry.gather();
    let mut buffer = Vec::new();
    encoder
        .encode(&metric_families, &mut buffer)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    String::from_utf8(buffer).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    info!("Shutdown signal received");
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let config = load_config()?;
    let obs = observability::init(&config.observability)?;

    info!("Starting Sparta v{}", env!("CARGO_PKG_VERSION"));

    let state = match init_app_with_config(config).await {
        Ok(state) => state,
        Err(e) => {
            error!("Failed to initialize application: {}", e);
            std::process::exit(1);
        }
    };

    let addr = SocketAddr::new(
        state.config.server.host.parse()?,
        state.config.server.port,
    );

    let app = create_router(state, obs.prometheus_registry.clone());

    info!("Server starting on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(|e| {
            error!("Server error: {}", e);
            e
        })?;

    observability::shutdown(&obs);
    info!("Server shutdown complete");
    Ok(())
}
