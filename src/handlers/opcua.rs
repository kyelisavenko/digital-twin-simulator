//! OPC UA API handlers

use crate::state::AppState;
use axum::{extract::State, http::StatusCode, Json};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// OPC UA server status response
#[derive(Debug, Serialize)]
pub struct OpcUaStatusResponse {
    pub enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<OpcUaStatus>,
}

#[derive(Debug, Serialize)]
pub struct OpcUaStatus {
    pub running: bool,
    pub endpoint: String,
    pub node_count: usize,
    pub tenant_count: usize,
}

/// Get OPC UA server status
pub async fn get_opcua_status(
    State(state): State<Arc<AppState>>,
) -> Result<Json<OpcUaStatusResponse>, StatusCode> {
    if let Some(server) = &state.opcua_server {
        let status = server.status().await;
        Ok(Json(OpcUaStatusResponse {
            enabled: true,
            status: Some(OpcUaStatus {
                running: status.running,
                endpoint: status.endpoint,
                node_count: status.node_count,
                tenant_count: status.tenant_count,
            }),
        }))
    } else {
        Ok(Json(OpcUaStatusResponse {
            enabled: false,
            status: None,
        }))
    }
}

/// OPC UA node info response
#[derive(Debug, Serialize)]
pub struct OpcUaNodeResponse {
    pub node_id: String,
    pub display_name: String,
    pub sensor_id: String,
}

/// List OPC UA nodes for the current tenant
pub async fn list_opcua_nodes(
    State(state): State<Arc<AppState>>,
    axum::Extension(tenant_id): axum::Extension<crate::models::TenantId>,
) -> Result<Json<Vec<OpcUaNodeResponse>>, StatusCode> {
    if let Some(server) = &state.opcua_server {
        let nodes = server.get_tenant_nodes(&tenant_id).await;
        let response: Vec<OpcUaNodeResponse> = nodes
            .into_iter()
            .map(|n| OpcUaNodeResponse {
                node_id: n.node_id,
                display_name: n.display_name,
                sensor_id: n.sensor_id,
            })
            .collect();
        Ok(Json(response))
    } else {
        Err(StatusCode::SERVICE_UNAVAILABLE)
    }
}

/// OPC UA sensor value response
#[derive(Debug, Serialize)]
pub struct OpcUaSensorValueResponse {
    pub sensor_id: String,
    pub value: serde_json::Value,
    pub quality: i32,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Get OPC UA sensor values for the current tenant
pub async fn get_opcua_values(
    State(state): State<Arc<AppState>>,
    axum::Extension(tenant_id): axum::Extension<crate::models::TenantId>,
) -> Result<Json<Vec<OpcUaSensorValueResponse>>, StatusCode> {
    if let Some(server) = &state.opcua_server {
        let values = server.get_tenant_values(&tenant_id).await;
        let response: Vec<OpcUaSensorValueResponse> = values
            .into_iter()
            .map(|(sensor_id, value, quality, timestamp)| {
                let json_value = match value {
                    crate::models::SensorValue::Numeric(v) => serde_json::json!(v),
                    crate::models::SensorValue::Boolean(v) => serde_json::json!(v),
                };
                OpcUaSensorValueResponse {
                    sensor_id,
                    value: json_value,
                    quality: quality.as_int(),
                    timestamp,
                }
            })
            .collect();
        Ok(Json(response))
    } else {
        Err(StatusCode::SERVICE_UNAVAILABLE)
    }
}
