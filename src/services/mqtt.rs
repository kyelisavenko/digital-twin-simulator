//! MQTT service for publishing sensor telemetry and subscribing to control messages
//!
//! Topic conventions (per PRD §7.5):
//! - Telemetry publish: `dtwin/{tenant_id}/sensors/{sensor_id}/telemetry`
//! - Events publish: `dtwin/{tenant_id}/events`
//! - Control subscribe: `dtwin/{tenant_id}/control/sim` (start/stop simulation)
//! - Control subscribe: `dtwin/{tenant_id}/control/scenario` (start/stop scenarios)

use crate::models::{SensorReading, SensorValue, SimEvent, TenantId};
use chrono::{DateTime, Utc};
use rumqttc::{AsyncClient, Event, EventLoop, MqttOptions, Packet, QoS};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{broadcast, mpsc, RwLock};
use tracing::{debug, info, warn};

/// MQTT client configuration
#[derive(Debug, Clone)]
pub struct MqttConfig {
    /// MQTT broker URL (e.g., "localhost:1883")
    pub broker_host: String,
    /// MQTT broker port
    pub broker_port: u16,
    /// Client ID
    pub client_id: String,
    /// Username (optional)
    pub username: Option<String>,
    /// Password (optional)
    pub password: Option<String>,
    /// Base topic prefix
    pub base_topic: String,
    /// Keep alive interval in seconds
    pub keep_alive_secs: u64,
}

impl MqttConfig {
    /// Create config from environment-style parameters
    pub fn new(
        mqtt_url: &str,
        username: Option<String>,
        password: Option<String>,
        base_topic: String,
    ) -> Result<Self, MqttError> {
        // Parse URL like "mqtt://localhost:1883" or "localhost:1883"
        let url = mqtt_url
            .strip_prefix("mqtt://")
            .unwrap_or(mqtt_url);
        
        let parts: Vec<&str> = url.split(':').collect();
        let (host, port) = match parts.len() {
            1 => (parts[0].to_string(), 1883),
            2 => {
                let port = parts[1]
                    .parse()
                    .map_err(|_| MqttError::InvalidConfig("Invalid port".to_string()))?;
                (parts[0].to_string(), port)
            }
            _ => return Err(MqttError::InvalidConfig("Invalid MQTT URL".to_string())),
        };

        Ok(Self {
            broker_host: host,
            broker_port: port,
            client_id: format!("digital-twin-{}", uuid::Uuid::new_v4()),
            username,
            password,
            base_topic,
            keep_alive_secs: 30,
        })
    }
}

/// MQTT client for publishing and subscribing
pub struct MqttClient {
    /// Async MQTT client
    client: AsyncClient,
    /// Configuration
    config: MqttConfig,
    /// Control message receiver channel
    control_rx: Arc<RwLock<Option<mpsc::Receiver<ControlMessage>>>>,
    /// Control message sender (for event loop to send received messages)
    control_tx: mpsc::Sender<ControlMessage>,
    /// Shutdown signal
    shutdown_tx: broadcast::Sender<()>,
}

/// Control message received from MQTT
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum ControlMessage {
    /// Start simulation
    StartSimulation {
        tenant_id: TenantId,
    },
    /// Stop simulation
    StopSimulation {
        tenant_id: TenantId,
    },
    /// Start scenario
    StartScenario {
        tenant_id: TenantId,
        scenario_id: String,
        #[serde(default)]
        targets: Option<ScenarioTargets>,
        #[serde(default)]
        params: Option<serde_json::Value>,
        #[serde(default)]
        duration_ms: Option<u64>,
    },
    /// Stop scenario
    StopScenario {
        tenant_id: TenantId,
        #[serde(default)]
        instance_id: Option<String>,
    },
}

/// Scenario targets from MQTT control message
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ScenarioTargets {
    All,
    BySensorIds { sensor_ids: Vec<String> },
    BySensorType { sensor_type: String },
}

/// Telemetry payload for MQTT publishing
#[derive(Debug, Clone, Serialize)]
pub struct TelemetryPayload {
    pub timestamp: DateTime<Utc>,
    pub sensor_id: String,
    pub sensor_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_f64: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_bool: Option<bool>,
    pub quality: i32,
    pub unit: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scenario_context: Option<String>,
}

impl From<&SensorReading> for TelemetryPayload {
    fn from(reading: &SensorReading) -> Self {
        let (value_f64, value_bool) = match reading.value {
            SensorValue::Numeric(v) => (Some(v), None),
            SensorValue::Boolean(v) => (None, Some(v)),
        };

        Self {
            timestamp: reading.timestamp,
            sensor_id: reading.sensor_id.clone(),
            sensor_type: reading.sensor_type.as_str().to_string(),
            value_f64,
            value_bool,
            quality: reading.quality.as_int(),
            unit: reading.unit.clone(),
            scenario_context: reading.scenario_context.clone(),
        }
    }
}

/// Event payload for MQTT publishing
#[derive(Debug, Clone, Serialize)]
pub struct EventPayload {
    pub timestamp: DateTime<Utc>,
    pub event_type: String,
    pub message: String,
    pub severity: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scenario_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sensor_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<serde_json::Value>,
}

impl EventPayload {
    pub fn from_event(event: &SimEvent) -> Self {
        Self {
            timestamp: event.timestamp,
            event_type: event.event_type.as_str().to_string(),
            message: event.message.clone(),
            severity: event.severity.as_int(),
            scenario_id: event.scenario_id.clone(),
            sensor_id: event.sensor_id.clone(),
            payload: event.payload.clone(),
        }
    }
}

/// MQTT errors
#[derive(Debug, thiserror::Error)]
pub enum MqttError {
    #[error("Invalid MQTT configuration: {0}")]
    InvalidConfig(String),
    #[error("Connection failed: {0}")]
    ConnectionFailed(String),
    #[error("Publish failed: {0}")]
    PublishFailed(String),
    #[error("Subscribe failed: {0}")]
    SubscribeFailed(String),
    #[error("Client not connected")]
    NotConnected,
}

impl MqttClient {
    /// Create a new MQTT client
    pub async fn new(config: MqttConfig) -> Result<Self, MqttError> {
        let mut mqtt_options = MqttOptions::new(
            &config.client_id,
            &config.broker_host,
            config.broker_port,
        );
        mqtt_options.set_keep_alive(Duration::from_secs(config.keep_alive_secs));

        if let (Some(username), Some(password)) = (&config.username, &config.password) {
            mqtt_options.set_credentials(username, password);
        }

        let (client, eventloop) = AsyncClient::new(mqtt_options, 100);
        let (control_tx, control_rx) = mpsc::channel(100);
        let (shutdown_tx, _) = broadcast::channel(1);

        let mqtt_client = Self {
            client,
            config: config.clone(),
            control_rx: Arc::new(RwLock::new(Some(control_rx))),
            control_tx,
            shutdown_tx,
        };

        // Spawn event loop handler
        mqtt_client.spawn_event_loop(eventloop, config.base_topic);

        Ok(mqtt_client)
    }

    /// Spawn the MQTT event loop handler
    fn spawn_event_loop(&self, mut eventloop: EventLoop, base_topic: String) {
        let control_tx = self.control_tx.clone();
        let mut shutdown_rx = self.shutdown_tx.subscribe();

        tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = shutdown_rx.recv() => {
                        info!("MQTT event loop shutting down");
                        break;
                    }
                    event = eventloop.poll() => {
                        match event {
                            Ok(Event::Incoming(Packet::Publish(publish))) => {
                                // Handle incoming control messages
                                let topic = publish.topic.clone();
                                debug!("MQTT received on topic: {}", topic);
                                
                                if let Err(e) = Self::handle_incoming_message(
                                    &topic,
                                    &publish.payload,
                                    &base_topic,
                                    &control_tx,
                                ).await {
                                    warn!("Failed to handle MQTT message: {}", e);
                                }
                            }
                            Ok(Event::Incoming(Packet::ConnAck(_))) => {
                                info!("MQTT connected to broker");
                            }
                            Ok(Event::Incoming(Packet::SubAck(_))) => {
                                debug!("MQTT subscription acknowledged");
                            }
                            Ok(_) => {}
                            Err(e) => {
                                warn!("MQTT event loop error: {}", e);
                                // Connection errors will trigger reconnection
                                tokio::time::sleep(Duration::from_secs(5)).await;
                            }
                        }
                    }
                }
            }
        });
    }

    /// Handle incoming MQTT message
    async fn handle_incoming_message(
        topic: &str,
        payload: &[u8],
        base_topic: &str,
        control_tx: &mpsc::Sender<ControlMessage>,
    ) -> Result<(), MqttError> {
        // Parse topic: dtwin/{tenant_id}/control/{type}
        let parts: Vec<&str> = topic.split('/').collect();
        
        if parts.len() < 4 {
            return Ok(()); // Not a control topic
        }

        if parts[0] != base_topic {
            return Ok(()); // Not our base topic
        }

        let tenant_id = parts[1].to_string();
        
        if parts[2] != "control" {
            return Ok(()); // Not a control topic
        }

        let control_type = parts[3];
        let payload_str = std::str::from_utf8(payload)
            .map_err(|e| MqttError::InvalidConfig(e.to_string()))?;

        let message = match control_type {
            "sim" => {
                // Parse sim control: {"action": "start"} or {"action": "stop"}
                let action: SimControlAction = serde_json::from_str(payload_str)
                    .map_err(|e| MqttError::InvalidConfig(e.to_string()))?;
                
                match action.action.as_str() {
                    "start" => ControlMessage::StartSimulation { tenant_id },
                    "stop" => ControlMessage::StopSimulation { tenant_id },
                    _ => return Ok(()),
                }
            }
            "scenario" => {
                // Parse scenario control
                let action: ScenarioControlAction = serde_json::from_str(payload_str)
                    .map_err(|e| MqttError::InvalidConfig(e.to_string()))?;
                
                match action.action.as_str() {
                    "start" => ControlMessage::StartScenario {
                        tenant_id,
                        scenario_id: action.scenario_id.unwrap_or_default(),
                        targets: action.targets,
                        params: action.params,
                        duration_ms: action.duration_ms,
                    },
                    "stop" => ControlMessage::StopScenario {
                        tenant_id,
                        instance_id: action.instance_id,
                    },
                    _ => return Ok(()),
                }
            }
            _ => return Ok(()),
        };

        control_tx
            .send(message)
            .await
            .map_err(|e| MqttError::PublishFailed(e.to_string()))?;

        Ok(())
    }

    /// Subscribe to control topics for a tenant
    pub async fn subscribe_control_topics(&self, tenant_id: &TenantId) -> Result<(), MqttError> {
        let sim_topic = format!("{}/{}/control/sim", self.config.base_topic, tenant_id);
        let scenario_topic = format!("{}/{}/control/scenario", self.config.base_topic, tenant_id);

        self.client
            .subscribe(&sim_topic, QoS::AtLeastOnce)
            .await
            .map_err(|e| MqttError::SubscribeFailed(e.to_string()))?;

        self.client
            .subscribe(&scenario_topic, QoS::AtLeastOnce)
            .await
            .map_err(|e| MqttError::SubscribeFailed(e.to_string()))?;

        info!("Subscribed to MQTT control topics for tenant: {}", tenant_id);
        Ok(())
    }

    /// Publish a sensor reading
    pub async fn publish_reading(
        &self,
        tenant_id: &TenantId,
        reading: &SensorReading,
    ) -> Result<(), MqttError> {
        let topic = format!(
            "{}/{}/sensors/{}/telemetry",
            self.config.base_topic, tenant_id, reading.sensor_id
        );

        let payload = TelemetryPayload::from(reading);
        let json = serde_json::to_string(&payload)
            .map_err(|e| MqttError::PublishFailed(e.to_string()))?;

        self.client
            .publish(&topic, QoS::AtMostOnce, false, json)
            .await
            .map_err(|e| MqttError::PublishFailed(e.to_string()))?;

        debug!("Published telemetry to MQTT: {}", topic);
        Ok(())
    }

    /// Publish multiple sensor readings in batch
    pub async fn publish_readings(
        &self,
        tenant_id: &TenantId,
        readings: &[SensorReading],
    ) -> Result<(), MqttError> {
        for reading in readings {
            self.publish_reading(tenant_id, reading).await?;
        }
        Ok(())
    }

    /// Publish a simulation event
    pub async fn publish_event(
        &self,
        tenant_id: &TenantId,
        event: &SimEvent,
    ) -> Result<(), MqttError> {
        let topic = format!("{}/{}/events", self.config.base_topic, tenant_id);

        let payload = EventPayload::from_event(event);
        let json = serde_json::to_string(&payload)
            .map_err(|e| MqttError::PublishFailed(e.to_string()))?;

        self.client
            .publish(&topic, QoS::AtLeastOnce, false, json)
            .await
            .map_err(|e| MqttError::PublishFailed(e.to_string()))?;

        info!("Published event to MQTT: {}", topic);
        Ok(())
    }

    /// Take the control message receiver (can only be called once)
    pub async fn take_control_receiver(&self) -> Option<mpsc::Receiver<ControlMessage>> {
        self.control_rx.write().await.take()
    }

    /// Get the configuration
    pub fn config(&self) -> &MqttConfig {
        &self.config
    }

    /// Shutdown the MQTT client
    pub async fn shutdown(&self) {
        let _ = self.shutdown_tx.send(());
        let _ = self.client.disconnect().await;
        info!("MQTT client shutdown");
    }
}

/// Simulation control action payload
#[derive(Debug, Deserialize)]
struct SimControlAction {
    action: String,
}

/// Scenario control action payload
#[derive(Debug, Deserialize)]
struct ScenarioControlAction {
    action: String,
    #[serde(default)]
    scenario_id: Option<String>,
    #[serde(default)]
    targets: Option<ScenarioTargets>,
    #[serde(default)]
    params: Option<serde_json::Value>,
    #[serde(default)]
    duration_ms: Option<u64>,
    #[serde(default)]
    instance_id: Option<String>,
}

/// MQTT publisher service - wraps MqttClient for easy use in simulation
#[derive(Clone)]
pub struct MqttPublisher {
    client: Option<Arc<MqttClient>>,
}

impl MqttPublisher {
    /// Create a new publisher with a client
    pub fn new(client: Arc<MqttClient>) -> Self {
        Self {
            client: Some(client),
        }
    }

    /// Create a disabled (no-op) publisher
    pub fn disabled() -> Self {
        Self { client: None }
    }

    /// Check if MQTT publishing is enabled
    pub fn is_enabled(&self) -> bool {
        self.client.is_some()
    }

    /// Publish a sensor reading (no-op if disabled)
    pub async fn publish_reading(
        &self,
        tenant_id: &TenantId,
        reading: &SensorReading,
    ) -> Result<(), MqttError> {
        if let Some(client) = &self.client {
            client.publish_reading(tenant_id, reading).await
        } else {
            Ok(())
        }
    }

    /// Publish multiple readings (no-op if disabled)
    pub async fn publish_readings(
        &self,
        tenant_id: &TenantId,
        readings: &[SensorReading],
    ) -> Result<(), MqttError> {
        if let Some(client) = &self.client {
            client.publish_readings(tenant_id, readings).await
        } else {
            Ok(())
        }
    }

    /// Publish an event (no-op if disabled)
    pub async fn publish_event(
        &self,
        tenant_id: &TenantId,
        event: &SimEvent,
    ) -> Result<(), MqttError> {
        if let Some(client) = &self.client {
            client.publish_event(tenant_id, event).await
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mqtt_config_parsing() {
        let config = MqttConfig::new(
            "mqtt://localhost:1883",
            None,
            None,
            "dtwin".to_string(),
        ).unwrap();
        
        assert_eq!(config.broker_host, "localhost");
        assert_eq!(config.broker_port, 1883);
    }

    #[test]
    fn test_mqtt_config_without_scheme() {
        let config = MqttConfig::new(
            "broker.example.com:1883",
            None,
            None,
            "dtwin".to_string(),
        ).unwrap();
        
        assert_eq!(config.broker_host, "broker.example.com");
        assert_eq!(config.broker_port, 1883);
    }

    #[test]
    fn test_mqtt_config_default_port() {
        let config = MqttConfig::new(
            "localhost",
            None,
            None,
            "dtwin".to_string(),
        ).unwrap();
        
        assert_eq!(config.broker_host, "localhost");
        assert_eq!(config.broker_port, 1883);
    }
}
