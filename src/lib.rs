//! Digital Twin Sensor Simulator
//! 
//! A Rust-based simulator for generating realistic sensor data streams
//! with fault injection capabilities and InfluxDB persistence.

pub mod config;
pub mod handlers;
pub mod middleware;
pub mod models;
pub mod services;
pub mod state;

use axum::{
    middleware as axum_middleware,
    routing::{get, post},
    Router,
};
use config::{load_sensors_config, load_tenants_config, AppConfig, TenantRegistry};
use state::AppState;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

/// Build the application router
pub fn build_router(state: Arc<AppState>) -> Router {
    let tenant_registry = state.tenant_registry.clone();
    let default_tenant_id = state.config.default_tenant_id.clone();

    // API routes
    let api_routes = Router::new()
        // Health
        .route("/health", get(handlers::health_check))
        // Sensors
        .route("/sensors", get(handlers::list_sensors))
        .route("/sensors/:sensor_id", get(handlers::get_sensor))
        .route("/sensors/:sensor_id/latest", get(handlers::get_sensor_latest))
        .route("/sensors/:sensor_id/series", get(handlers::get_sensor_series))
        // Simulation control
        .route("/sim/start", post(handlers::start_simulation))
        .route("/sim/stop", post(handlers::stop_simulation))
        .route("/sim/status", get(handlers::get_simulation_status))
        // Scenarios
        .route("/scenarios", get(handlers::list_scenarios))
        .route("/scenarios/start", post(handlers::start_scenario))
        .route("/scenarios/stop", post(handlers::stop_scenario))
        .route("/scenarios/running", get(handlers::list_running_scenarios))
        // SSE stream
        .route("/stream/latest", get(handlers::stream_latest))
        // OPC UA
        .route("/opcua/status", get(handlers::get_opcua_status))
        .route("/opcua/nodes", get(handlers::list_opcua_nodes))
        .route("/opcua/values", get(handlers::get_opcua_values))
        // Add auth middleware
        .layer(axum_middleware::from_fn(move |req, next| {
            middleware::auth_middleware(
                tenant_registry.clone(),
                default_tenant_id.clone(),
                req,
                next,
            )
        }));

    // Main router
    Router::new()
        .nest("/api", api_routes)
        .with_state(state)
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .layer(TraceLayer::new_for_http())
}

/// Initialize the application
pub async fn init() -> Result<Arc<AppState>, Box<dyn std::error::Error>> {
    // Initialize tracing
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    // Load configuration
    let config = AppConfig::from_env()?;
    info!("Configuration loaded");

    // Load tenants config
    let tenants_config = load_tenants_config(&config.tenants_config_path)?;
    let tenant_registry = TenantRegistry::new(tenants_config);
    info!("Tenant registry initialized");

    // Load sensors config
    let sensors = load_sensors_config(&config.sensors_config_path)?;
    info!("Loaded {} sensor definitions", sensors.len());

    // Create app state (now async due to MQTT initialization)
    let state = Arc::new(AppState::new(config, tenant_registry, sensors).await);

    Ok(state)
}

/// Run the server
pub async fn run(state: Arc<AppState>) -> Result<(), Box<dyn std::error::Error>> {
    let addr = state.config.server_addr();
    let router = build_router(state);

    info!("Starting server on {}", addr);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, router).await?;

    Ok(())
}

#[cfg(test)]
mod tests;
