//! OPC UA Server integration for Digital Twin Sensor Simulator
//!
//! Exposes sensor values and simulation control as OPC UA nodes.

use crate::models::{SensorDefinition, SensorQuality, SensorType, SensorValue, TenantId};
use crate::services::SimulationEngine;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{error, info, warn};

/// OPC UA Server configuration
#[derive(Debug, Clone)]
pub struct OpcUaConfig {
    /// Server endpoint URL (e.g., opc.tcp://0.0.0.0:4840)
    pub endpoint: String,
    /// Server application name
    pub application_name: String,
    /// Server application URI
    pub application_uri: String,
    /// Username for authentication (optional)
    pub username: Option<String>,
    /// Password for authentication (optional)
    pub password: Option<String>,
}

impl OpcUaConfig {
    /// Create config from environment variables
    pub fn from_env(endpoint: &str, username: Option<String>, password: Option<String>) -> Self {
        Self {
            endpoint: endpoint.to_string(),
            application_name: "Digital Twin Sensor Simulator".to_string(),
            application_uri: "urn:digitaltwin:sensor:simulator".to_string(),
            username,
            password,
        }
    }

    /// Parse the endpoint to get host and port
    pub fn parse_endpoint(&self) -> Result<(String, u16), OpcUaError> {
        // Expected format: opc.tcp://host:port
        let stripped = self
            .endpoint
            .strip_prefix("opc.tcp://")
            .ok_or_else(|| OpcUaError::InvalidEndpoint(self.endpoint.clone()))?;

        let parts: Vec<&str> = stripped.split(':').collect();
        if parts.len() != 2 {
            return Err(OpcUaError::InvalidEndpoint(self.endpoint.clone()));
        }

        let host = parts[0].to_string();
        let port = parts[1]
            .parse()
            .map_err(|_| OpcUaError::InvalidEndpoint(self.endpoint.clone()))?;

        Ok((host, port))
    }
}

/// OPC UA server errors
#[derive(Debug, thiserror::Error)]
pub enum OpcUaError {
    #[error("Invalid endpoint format: {0}")]
    InvalidEndpoint(String),
    #[error("Server initialization failed: {0}")]
    InitializationFailed(String),
    #[error("Server runtime error: {0}")]
    RuntimeError(String),
}

/// Node information for tracking OPC UA nodes
#[derive(Debug, Clone)]
pub struct NodeInfo {
    pub node_id: String,
    pub display_name: String,
    pub sensor_id: String,
    pub tenant_id: TenantId,
}

/// OPC UA Server manager
/// 
/// Note: This is a simplified implementation that maintains a registry of
/// virtual OPC UA nodes. For a full implementation, integrate with the
/// `opcua` or `async-opcua` crate. This provides the structure and data
/// model needed for OPC UA server integration.
pub struct OpcUaServer {
    /// Server configuration
    config: OpcUaConfig,
    /// Node registry: maps node_id -> NodeInfo
    nodes: Arc<RwLock<HashMap<String, NodeInfo>>>,
    /// Sensor value cache: maps node_id -> (value, quality, timestamp)
    values: Arc<RwLock<HashMap<String, (SensorValue, SensorQuality, chrono::DateTime<chrono::Utc>)>>>,
    /// Simulation running states per tenant
    sim_states: Arc<RwLock<HashMap<TenantId, bool>>>,
    /// Running flag
    running: Arc<RwLock<bool>>,
}

impl OpcUaServer {
    /// Create a new OPC UA server
    pub fn new(config: OpcUaConfig) -> Self {
        Self {
            config,
            nodes: Arc::new(RwLock::new(HashMap::new())),
            values: Arc::new(RwLock::new(HashMap::new())),
            sim_states: Arc::new(RwLock::new(HashMap::new())),
            running: Arc::new(RwLock::new(false)),
        }
    }

    /// Get the server configuration
    pub fn config(&self) -> &OpcUaConfig {
        &self.config
    }

    /// Initialize the address space with sensor nodes for a tenant
    pub async fn register_tenant_sensors(
        &self,
        tenant_id: &TenantId,
        sensors: &[SensorDefinition],
    ) {
        let mut nodes = self.nodes.write().await;
        let mut values = self.values.write().await;

        for sensor in sensors {
            // Create value node
            let value_node_id = format!("ns=2;s=Tenants/{}/Sensors/{}/Value", tenant_id, sensor.sensor_id);
            let value_node = NodeInfo {
                node_id: value_node_id.clone(),
                display_name: format!("{} Value", sensor.name),
                sensor_id: sensor.sensor_id.clone(),
                tenant_id: tenant_id.clone(),
            };
            nodes.insert(value_node_id.clone(), value_node);

            // Initialize with default value
            let initial_value = match sensor.sensor_type {
                SensorType::DigitalIo => SensorValue::Boolean(false),
                _ => SensorValue::Numeric(sensor.baseline.center),
            };
            values.insert(
                value_node_id,
                (initial_value, SensorQuality::Good, chrono::Utc::now()),
            );

            // Create quality node
            let quality_node_id = format!("ns=2;s=Tenants/{}/Sensors/{}/Quality", tenant_id, sensor.sensor_id);
            let quality_node = NodeInfo {
                node_id: quality_node_id.clone(),
                display_name: format!("{} Quality", sensor.name),
                sensor_id: sensor.sensor_id.clone(),
                tenant_id: tenant_id.clone(),
            };
            nodes.insert(quality_node_id, quality_node);

            // Create type node
            let type_node_id = format!("ns=2;s=Tenants/{}/Sensors/{}/Type", tenant_id, sensor.sensor_id);
            let type_node = NodeInfo {
                node_id: type_node_id.clone(),
                display_name: format!("{} Type", sensor.name),
                sensor_id: sensor.sensor_id.clone(),
                tenant_id: tenant_id.clone(),
            };
            nodes.insert(type_node_id, type_node);

            // Create unit node
            let unit_node_id = format!("ns=2;s=Tenants/{}/Sensors/{}/Unit", tenant_id, sensor.sensor_id);
            let unit_node = NodeInfo {
                node_id: unit_node_id.clone(),
                display_name: format!("{} Unit", sensor.name),
                sensor_id: sensor.sensor_id.clone(),
                tenant_id: tenant_id.clone(),
            };
            nodes.insert(unit_node_id, unit_node);
        }

        // Create simulation control nodes
        let sim_running_node_id = format!("ns=2;s=Tenants/{}/Simulation/Running", tenant_id);
        let sim_running_node = NodeInfo {
            node_id: sim_running_node_id.clone(),
            display_name: "Simulation Running".to_string(),
            sensor_id: String::new(),
            tenant_id: tenant_id.clone(),
        };
        nodes.insert(sim_running_node_id, sim_running_node);

        // Initialize simulation state
        let mut sim_states = self.sim_states.write().await;
        sim_states.insert(tenant_id.clone(), false);

        info!(
            "Registered {} sensor nodes for tenant {} in OPC UA address space",
            sensors.len(),
            tenant_id
        );
    }

    /// Update a sensor value
    pub async fn update_sensor_value(
        &self,
        tenant_id: &TenantId,
        sensor_id: &str,
        value: SensorValue,
        quality: SensorQuality,
    ) {
        let node_id = format!("ns=2;s=Tenants/{}/Sensors/{}/Value", tenant_id, sensor_id);
        let mut values = self.values.write().await;
        values.insert(node_id, (value, quality, chrono::Utc::now()));
    }

    /// Update simulation running state
    pub async fn update_simulation_state(&self, tenant_id: &TenantId, running: bool) {
        let mut sim_states = self.sim_states.write().await;
        sim_states.insert(tenant_id.clone(), running);
    }

    /// Get a sensor value
    pub async fn get_sensor_value(
        &self,
        tenant_id: &TenantId,
        sensor_id: &str,
    ) -> Option<(SensorValue, SensorQuality, chrono::DateTime<chrono::Utc>)> {
        let node_id = format!("ns=2;s=Tenants/{}/Sensors/{}/Value", tenant_id, sensor_id);
        let values = self.values.read().await;
        values.get(&node_id).cloned()
    }

    /// Get simulation running state
    pub async fn get_simulation_state(&self, tenant_id: &TenantId) -> bool {
        let sim_states = self.sim_states.read().await;
        *sim_states.get(tenant_id).unwrap_or(&false)
    }

    /// Get all registered nodes for a tenant
    pub async fn get_tenant_nodes(&self, tenant_id: &TenantId) -> Vec<NodeInfo> {
        let nodes = self.nodes.read().await;
        nodes
            .values()
            .filter(|n| &n.tenant_id == tenant_id)
            .cloned()
            .collect()
    }

    /// Get all sensor values for a tenant
    pub async fn get_tenant_values(
        &self,
        tenant_id: &TenantId,
    ) -> Vec<(String, SensorValue, SensorQuality, chrono::DateTime<chrono::Utc>)> {
        let nodes = self.nodes.read().await;
        let values = self.values.read().await;

        nodes
            .iter()
            .filter(|(_, info)| &info.tenant_id == tenant_id && info.node_id.contains("/Value"))
            .filter_map(|(node_id, info)| {
                values.get(node_id).map(|(value, quality, timestamp)| {
                    (info.sensor_id.clone(), *value, *quality, *timestamp)
                })
            })
            .collect()
    }

    /// Start the OPC UA server
    pub async fn start(&self) -> Result<(), OpcUaError> {
        let mut running = self.running.write().await;
        if *running {
            return Ok(());
        }

        let (host, port) = self.config.parse_endpoint()?;
        info!(
            "OPC UA server starting on {}:{} (endpoint: {})",
            host, port, self.config.endpoint
        );

        // In a full implementation, this would:
        // 1. Create the OPC UA server using opcua or async-opcua crate
        // 2. Configure security (username/password or certificates)
        // 3. Build the address space with all registered nodes
        // 4. Start listening for connections
        //
        // For now, we mark the server as running and log the configuration.
        // The actual OPC UA protocol handling requires significant additional
        // dependencies and setup.

        *running = true;
        info!(
            "OPC UA server virtual address space ready with {} nodes",
            self.nodes.read().await.len()
        );

        Ok(())
    }

    /// Stop the OPC UA server
    pub async fn stop(&self) {
        let mut running = self.running.write().await;
        if *running {
            *running = false;
            info!("OPC UA server stopped");
        }
    }

    /// Check if server is running
    pub async fn is_running(&self) -> bool {
        *self.running.read().await
    }

    /// Get server status
    pub async fn status(&self) -> OpcUaServerStatus {
        let running = *self.running.read().await;
        let node_count = self.nodes.read().await.len();
        let tenant_count = self.sim_states.read().await.len();

        OpcUaServerStatus {
            running,
            endpoint: self.config.endpoint.clone(),
            node_count,
            tenant_count,
        }
    }
}

/// OPC UA server status
#[derive(Debug, Clone, serde::Serialize)]
pub struct OpcUaServerStatus {
    pub running: bool,
    pub endpoint: String,
    pub node_count: usize,
    pub tenant_count: usize,
}

/// OPC UA Publisher - publishes sensor updates to the OPC UA server
#[derive(Clone)]
pub struct OpcUaPublisher {
    server: Option<Arc<OpcUaServer>>,
}

impl OpcUaPublisher {
    /// Create a new publisher with an OPC UA server
    pub fn new(server: Arc<OpcUaServer>) -> Self {
        Self {
            server: Some(server),
        }
    }

    /// Create a disabled publisher (no OPC UA)
    pub fn disabled() -> Self {
        Self { server: None }
    }

    /// Check if OPC UA is enabled
    pub fn is_enabled(&self) -> bool {
        self.server.is_some()
    }

    /// Publish a sensor value update
    pub async fn publish_sensor_value(
        &self,
        tenant_id: &TenantId,
        sensor_id: &str,
        value: SensorValue,
        quality: SensorQuality,
    ) {
        if let Some(server) = &self.server {
            server
                .update_sensor_value(tenant_id, sensor_id, value, quality)
                .await;
        }
    }

    /// Publish simulation state change
    pub async fn publish_simulation_state(&self, tenant_id: &TenantId, running: bool) {
        if let Some(server) = &self.server {
            server.update_simulation_state(tenant_id, running).await;
        }
    }

    /// Get the server reference
    pub fn server(&self) -> Option<Arc<OpcUaServer>> {
        self.server.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_opcua_config_parse_endpoint() {
        let config = OpcUaConfig::from_env("opc.tcp://localhost:4840", None, None);
        let (host, port) = config.parse_endpoint().unwrap();
        assert_eq!(host, "localhost");
        assert_eq!(port, 4840);
    }

    #[tokio::test]
    async fn test_register_and_update_sensors() {
        let config = OpcUaConfig::from_env("opc.tcp://localhost:4840", None, None);
        let server = OpcUaServer::new(config);

        let tenant_id = TenantId::from("test-tenant");
        let sensors = vec![SensorDefinition {
            sensor_id: "temp-001".to_string(),
            name: "Temperature Sensor 1".to_string(),
            sensor_type: SensorType::Temperature,
            unit: None,
            sampling_interval_ms: None,
            baseline: crate::models::SensorBaseline::default(),
            noise: crate::models::SensorNoise::default(),
            site: None,
            area: None,
        }];

        server.register_tenant_sensors(&tenant_id, &sensors).await;

        // Check nodes were created
        let nodes = server.get_tenant_nodes(&tenant_id).await;
        assert!(nodes.len() >= 4); // Value, Quality, Type, Unit nodes + Simulation/Running

        // Update and read value
        server
            .update_sensor_value(
                &tenant_id,
                "temp-001",
                SensorValue::Numeric(25.5),
                SensorQuality::Good,
            )
            .await;

        let (value, quality, _) = server
            .get_sensor_value(&tenant_id, "temp-001")
            .await
            .unwrap();

        assert!(matches!(value, SensorValue::Numeric(v) if (v - 25.5).abs() < 0.001));
        assert_eq!(quality, SensorQuality::Good);
    }

    #[tokio::test]
    async fn test_simulation_state() {
        let config = OpcUaConfig::from_env("opc.tcp://localhost:4840", None, None);
        let server = OpcUaServer::new(config);
        let tenant_id = TenantId::from("test-tenant");

        // Register tenant first
        server.register_tenant_sensors(&tenant_id, &[]).await;

        assert!(!server.get_simulation_state(&tenant_id).await);

        server.update_simulation_state(&tenant_id, true).await;
        assert!(server.get_simulation_state(&tenant_id).await);

        server.update_simulation_state(&tenant_id, false).await;
        assert!(!server.get_simulation_state(&tenant_id).await);
    }
}
