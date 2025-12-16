//! Scenario API handlers

use crate::models::*;
use crate::services::{get_scenario_definitions, ScenarioError};
use crate::state::AppState;
use axum::{extract::State, http::StatusCode, Extension, Json};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// List available scenario definitions
/// GET /api/scenarios
pub async fn list_scenarios() -> Json<Vec<ScenarioDefinition>> {
    Json(get_scenario_definitions())
}

/// Start a scenario
/// POST /api/scenarios/start
pub async fn start_scenario(
    State(state): State<Arc<AppState>>,
    Extension(tenant): Extension<TenantContext>,
    Json(request): Json<StartScenarioRequest>,
) -> Result<Json<ScenarioStartResponse>, (StatusCode, String)> {
    if !tenant.role.can_control() {
        return Err((StatusCode::FORBIDDEN, "Insufficient permissions".to_string()));
    }

    let engine = state.get_engine(&tenant.tenant_id).await.ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            "Tenant not found or simulation not configured".to_string(),
        )
    })?;

    // Get sensor list for target resolution
    let sensors: Vec<(String, SensorType)> = engine
        .get_sensor_definitions()
        .await
        .into_iter()
        .map(|d| (d.sensor_id, d.sensor_type))
        .collect();

    let scenario_manager = engine.scenario_manager();
    let scenario = scenario_manager
        .start_scenario(request, &sensors)
        .await
        .map_err(|e| match e {
            ScenarioError::NoTargetsMatched => (StatusCode::BAD_REQUEST, e.to_string()),
            ScenarioError::InvalidParams(msg) => (StatusCode::BAD_REQUEST, msg),
            _ => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
        })?;

    // Write event to InfluxDB
    let event = SimEvent::info(
        SimEventType::ScenarioStarted,
        format!("Scenario {:?} started", scenario.scenario_type),
    )
    .with_scenario(&scenario.instance_id);

    if let Err(e) = state.influx_client.write_event(&tenant.tenant_id, &event).await {
        tracing::warn!("Failed to write scenario start event: {}", e);
    }

    Ok(Json(ScenarioStartResponse {
        success: true,
        instance_id: scenario.instance_id,
        affected_sensor_count: scenario.affected_sensors.len(),
        ends_at: scenario.ends_at,
    }))
}

/// Stop a running scenario
/// POST /api/scenarios/stop
pub async fn stop_scenario(
    State(state): State<Arc<AppState>>,
    Extension(tenant): Extension<TenantContext>,
    Json(request): Json<StopScenarioRequest>,
) -> Result<Json<ScenarioStopResponse>, (StatusCode, String)> {
    if !tenant.role.can_control() {
        return Err((StatusCode::FORBIDDEN, "Insufficient permissions".to_string()));
    }

    let engine = state.get_engine(&tenant.tenant_id).await.ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            "Tenant not found or simulation not configured".to_string(),
        )
    })?;

    let scenario_manager = engine.scenario_manager();
    scenario_manager
        .stop_scenario(&request.instance_id)
        .await
        .map_err(|e| match e {
            ScenarioError::NotFound(_) => (StatusCode::NOT_FOUND, e.to_string()),
            _ => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
        })?;

    // Write event to InfluxDB
    let event = SimEvent::info(SimEventType::ScenarioStopped, "Scenario stopped")
        .with_scenario(&request.instance_id);

    if let Err(e) = state.influx_client.write_event(&tenant.tenant_id, &event).await {
        tracing::warn!("Failed to write scenario stop event: {}", e);
    }

    Ok(Json(ScenarioStopResponse {
        success: true,
        message: format!("Scenario {} stopped", request.instance_id),
    }))
}

/// List running scenarios
/// GET /api/scenarios/running
pub async fn list_running_scenarios(
    State(state): State<Arc<AppState>>,
    Extension(tenant): Extension<TenantContext>,
) -> Result<Json<Vec<RunningScenarioInfo>>, (StatusCode, String)> {
    let engine = state.get_engine(&tenant.tenant_id).await.ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            "Tenant not found or simulation not configured".to_string(),
        )
    })?;

    let scenario_manager = engine.scenario_manager();
    let running = scenario_manager.get_running().await;

    Ok(Json(running))
}

/// Request to stop a scenario
#[derive(Debug, Deserialize)]
pub struct StopScenarioRequest {
    pub instance_id: String,
}

/// Response for scenario start
#[derive(Debug, Serialize)]
pub struct ScenarioStartResponse {
    pub success: bool,
    pub instance_id: String,
    pub affected_sensor_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Response for scenario stop
#[derive(Debug, Serialize)]
pub struct ScenarioStopResponse {
    pub success: bool,
    pub message: String,
}
