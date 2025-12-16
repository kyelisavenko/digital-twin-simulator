//! Application state management

use crate::config::{AppConfig, TenantRegistry};
use crate::models::{SensorDefinition, TenantId};
use crate::services::{
    InfluxBatchWriter, InfluxConfig, InfluxDbClient, MqttClient, MqttConfig, MqttPublisher,
    OpcUaConfig, OpcUaPublisher, OpcUaServer, SimulationEngine,
};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn};

/// Shared application state
pub struct AppState {
    /// Application configuration
    pub config: AppConfig,
    /// Tenant registry
    pub tenant_registry: TenantRegistry,
    /// InfluxDB client
    pub influx_client: Arc<InfluxDbClient>,
    /// InfluxDB batch writer
    pub influx_writer: Arc<InfluxBatchWriter>,
    /// MQTT client (optional)
    pub mqtt_client: Option<Arc<MqttClient>>,
    /// MQTT publisher
    pub mqtt_publisher: MqttPublisher,
    /// OPC UA server (optional)
    pub opcua_server: Option<Arc<OpcUaServer>>,
    /// OPC UA publisher
    pub opcua_publisher: OpcUaPublisher,
    /// Simulation engines per tenant
    engines: RwLock<HashMap<TenantId, Arc<SimulationEngine>>>,
    /// Sensor definitions (shared across tenants for simplicity)
    sensor_definitions: Vec<SensorDefinition>,
}

impl AppState {
    /// Create a new application state
    pub async fn new(
        config: AppConfig,
        tenant_registry: TenantRegistry,
        sensor_definitions: Vec<SensorDefinition>,
    ) -> Self {
        let influx_config = InfluxConfig {
            url: config.influx_url.clone(),
            token: config.influx_token.clone(),
            org: config.influx_org.clone(),
            bucket: config.influx_bucket.clone(),
        };

        let influx_client = Arc::new(InfluxDbClient::new(influx_config));
        let influx_writer = Arc::new(InfluxBatchWriter::new(
            (*influx_client).clone(),
            100,    // batch size
            500,    // flush interval ms
        ));

        // Initialize MQTT client if configured
        let (mqtt_client, mqtt_publisher) = if let Some(mqtt_url) = &config.mqtt_url {
            match MqttConfig::new(
                mqtt_url,
                config.mqtt_username.clone(),
                config.mqtt_password.clone(),
                config.mqtt_base_topic.clone(),
            ) {
                Ok(mqtt_config) => {
                    match MqttClient::new(mqtt_config).await {
                        Ok(client) => {
                            info!("MQTT client connected to {}", mqtt_url);
                            let client = Arc::new(client);
                            let publisher = MqttPublisher::new(client.clone());
                            (Some(client), publisher)
                        }
                        Err(e) => {
                            warn!("Failed to initialize MQTT client: {}. MQTT publishing disabled.", e);
                            (None, MqttPublisher::disabled())
                        }
                    }
                }
                Err(e) => {
                    warn!("Invalid MQTT configuration: {}. MQTT publishing disabled.", e);
                    (None, MqttPublisher::disabled())
                }
            }
        } else {
            info!("MQTT not configured. MQTT publishing disabled.");
            (None, MqttPublisher::disabled())
        };

        // Initialize OPC UA server if configured
        let (opcua_server, opcua_publisher) = if let Some(opcua_endpoint) = &config.opcua_endpoint {
            let opcua_config = OpcUaConfig::from_env(
                opcua_endpoint,
                config.opcua_username.clone(),
                config.opcua_password.clone(),
            );
            let server = Arc::new(OpcUaServer::new(opcua_config));

            // Register sensors for all tenants
            for tenant in tenant_registry.list_tenants() {
                server
                    .register_tenant_sensors(&tenant.tenant_id, &sensor_definitions)
                    .await;
            }

            // Start the server
            if let Err(e) = server.start().await {
                warn!("Failed to start OPC UA server: {}. OPC UA disabled.", e);
                (None, OpcUaPublisher::disabled())
            } else {
                info!("OPC UA server started on {}", opcua_endpoint);
                let publisher = OpcUaPublisher::new(server.clone());
                (Some(server), publisher)
            }
        } else {
            info!("OPC UA not configured. OPC UA server disabled.");
            (None, OpcUaPublisher::disabled())
        };

        Self {
            config,
            tenant_registry,
            influx_client,
            influx_writer,
            mqtt_client,
            mqtt_publisher,
            opcua_server,
            opcua_publisher,
            engines: RwLock::new(HashMap::new()),
            sensor_definitions,
        }
    }

    /// Get or create a simulation engine for a tenant
    pub async fn get_engine(&self, tenant_id: &TenantId) -> Option<Arc<SimulationEngine>> {
        // First, try to get existing engine
        {
            let engines = self.engines.read().await;
            if let Some(engine) = engines.get(tenant_id) {
                return Some(engine.clone());
            }
        }

        // Check if tenant exists
        if self.tenant_registry.get_tenant(tenant_id).is_none() {
            return None;
        }

        // Create new engine
        let tick_ms = self
            .tenant_registry
            .get_tenant(tenant_id)
            .and_then(|t| t.tick_interval_ms)
            .unwrap_or(self.config.sim_tick_ms);

        let engine = Arc::new(SimulationEngine::new(
            tenant_id.clone(),
            self.sensor_definitions.clone(),
            tick_ms,
            self.influx_writer.clone(),
            self.influx_client.clone(),
            self.mqtt_publisher.clone(),
            self.opcua_publisher.clone(),
        ));

        // Subscribe to MQTT control topics for this tenant (if MQTT enabled)
        if let Some(mqtt_client) = &self.mqtt_client {
            if let Err(e) = mqtt_client.subscribe_control_topics(tenant_id).await {
                warn!("Failed to subscribe to MQTT control topics for tenant {}: {}", tenant_id, e);
            }
        }

        // Store and return
        let mut engines = self.engines.write().await;
        engines.insert(tenant_id.clone(), engine.clone());
        Some(engine)
    }

    /// Get all active tenant engines
    pub async fn get_all_engines(&self) -> Vec<(TenantId, Arc<SimulationEngine>)> {
        let engines = self.engines.read().await;
        engines
            .iter()
            .map(|(id, engine)| (id.clone(), engine.clone()))
            .collect()
    }
}
