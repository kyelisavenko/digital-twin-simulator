//! Sensor API handlers

use crate::models::*;
use crate::state::AppState;
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Extension, Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Query parameters for time series
#[derive(Debug, Deserialize)]
pub struct SeriesQueryParams {
    /// Time range (e.g., "15m", "1h", "24h")
    #[serde(default = "default_range")]
    pub range: String,
    /// Aggregation interval (e.g., "5s", "1m")
    pub interval: Option<String>,
}

fn default_range() -> String {
    "15m".to_string()
}

/// List all sensors
/// GET /api/sensors
pub async fn list_sensors(
    State(state): State<Arc<AppState>>,
    Extension(tenant): Extension<TenantContext>,
) -> Result<Json<Vec<SensorLatestValue>>, (StatusCode, String)> {
    let engine = state.get_engine(&tenant.tenant_id).await.ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            "Tenant not found or simulation not configured".to_string(),
        )
    })?;

    let sensors = engine.get_latest_values().await;
    Ok(Json(sensors))
}

/// Get sensor details
/// GET /api/sensors/{sensor_id}
pub async fn get_sensor(
    State(state): State<Arc<AppState>>,
    Extension(tenant): Extension<TenantContext>,
    Path(sensor_id): Path<String>,
) -> Result<Json<SensorDetailResponse>, (StatusCode, String)> {
    let engine = state.get_engine(&tenant.tenant_id).await.ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            "Tenant not found or simulation not configured".to_string(),
        )
    })?;

    let definitions = engine.get_sensor_definitions().await;
    let definition = definitions
        .into_iter()
        .find(|d| d.sensor_id == sensor_id)
        .ok_or_else(|| (StatusCode::NOT_FOUND, "Sensor not found".to_string()))?;

    let latest = engine.get_sensor_latest(&sensor_id).await;

    Ok(Json(SensorDetailResponse {
        sensor_id: definition.sensor_id.clone(),
        name: definition.name.clone(),
        sensor_type: definition.sensor_type,
        unit: definition.effective_unit().to_string(),
        site: definition.site.clone(),
        area: definition.area.clone(),
        baseline: definition.baseline.clone(),
        noise: definition.noise.clone(),
        sampling_interval_ms: definition.sampling_interval_ms,
        latest,
    }))
}

/// Get latest value for a sensor
/// GET /api/sensors/{sensor_id}/latest
pub async fn get_sensor_latest(
    State(state): State<Arc<AppState>>,
    Extension(tenant): Extension<TenantContext>,
    Path(sensor_id): Path<String>,
) -> Result<Json<SensorLatestValue>, (StatusCode, String)> {
    let engine = state.get_engine(&tenant.tenant_id).await.ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            "Tenant not found or simulation not configured".to_string(),
        )
    })?;

    let latest = engine
        .get_sensor_latest(&sensor_id)
        .await
        .ok_or_else(|| (StatusCode::NOT_FOUND, "Sensor not found".to_string()))?;

    Ok(Json(latest))
}

/// Get time series for a sensor
/// GET /api/sensors/{sensor_id}/series
pub async fn get_sensor_series(
    State(state): State<Arc<AppState>>,
    Extension(tenant): Extension<TenantContext>,
    Path(sensor_id): Path<String>,
    Query(params): Query<SeriesQueryParams>,
) -> Result<Json<TimeSeriesResponse>, (StatusCode, String)> {
    let engine = state.get_engine(&tenant.tenant_id).await.ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            "Tenant not found or simulation not configured".to_string(),
        )
    })?;

    // Get sensor definition
    let definitions = engine.get_sensor_definitions().await;
    let definition = definitions
        .into_iter()
        .find(|d| d.sensor_id == sensor_id)
        .ok_or_else(|| (StatusCode::NOT_FOUND, "Sensor not found".to_string()))?;

    // Query InfluxDB
    let points = state
        .influx_client
        .query_sensor_series(
            &tenant.tenant_id,
            &sensor_id,
            &params.range,
            params.interval.as_deref(),
        )
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Query failed: {}", e)))?;

    // Convert to TimeSeriesPoint
    let points = points
        .into_iter()
        .map(|p| TimeSeriesPoint {
            timestamp: p.timestamp,
            value: SensorValue::Numeric(p.value),
            quality: SensorQuality::Good,
        })
        .collect();

    Ok(Json(TimeSeriesResponse {
        sensor_id,
        sensor_type: definition.sensor_type,
        unit: definition.effective_unit().to_string(),
        points,
    }))
}

/// Sensor detail response
#[derive(Debug, Serialize)]
pub struct SensorDetailResponse {
    pub sensor_id: String,
    pub name: String,
    pub sensor_type: SensorType,
    pub unit: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub area: Option<String>,
    pub baseline: SensorBaseline,
    pub noise: SensorNoise,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampling_interval_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest: Option<SensorLatestValue>,
}
