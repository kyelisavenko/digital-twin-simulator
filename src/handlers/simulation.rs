//! Simulation control handlers

use crate::models::TenantContext;
use crate::services::SimulationStatus;
use crate::state::AppState;
use axum::{extract::State, http::StatusCode, Extension, Json};
use serde::Serialize;
use std::sync::Arc;

/// Start simulation
/// POST /api/sim/start
pub async fn start_simulation(
    State(state): State<Arc<AppState>>,
    Extension(tenant): Extension<TenantContext>,
) -> Result<Json<SimControlResponse>, (StatusCode, String)> {
    if !tenant.role.can_control() {
        return Err((StatusCode::FORBIDDEN, "Insufficient permissions".to_string()));
    }

    let engine = state.get_engine(&tenant.tenant_id).await.ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            "Tenant not found or simulation not configured".to_string(),
        )
    })?;

    engine
        .start()
        .await
        .map_err(|e| (StatusCode::CONFLICT, e.to_string()))?;

    Ok(Json(SimControlResponse {
        success: true,
        message: "Simulation started".to_string(),
    }))
}

/// Stop simulation
/// POST /api/sim/stop
pub async fn stop_simulation(
    State(state): State<Arc<AppState>>,
    Extension(tenant): Extension<TenantContext>,
) -> Result<Json<SimControlResponse>, (StatusCode, String)> {
    if !tenant.role.can_control() {
        return Err((StatusCode::FORBIDDEN, "Insufficient permissions".to_string()));
    }

    let engine = state.get_engine(&tenant.tenant_id).await.ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            "Tenant not found or simulation not configured".to_string(),
        )
    })?;

    engine
        .stop()
        .await
        .map_err(|e| (StatusCode::CONFLICT, e.to_string()))?;

    Ok(Json(SimControlResponse {
        success: true,
        message: "Simulation stopped".to_string(),
    }))
}

/// Get simulation status
/// GET /api/sim/status
pub async fn get_simulation_status(
    State(state): State<Arc<AppState>>,
    Extension(tenant): Extension<TenantContext>,
) -> Result<Json<SimulationStatus>, (StatusCode, String)> {
    let engine = state.get_engine(&tenant.tenant_id).await.ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            "Tenant not found or simulation not configured".to_string(),
        )
    })?;

    let status = engine.get_status().await;
    Ok(Json(status))
}

/// Simulation control response
#[derive(Debug, Serialize)]
pub struct SimControlResponse {
    pub success: bool,
    pub message: String,
}
