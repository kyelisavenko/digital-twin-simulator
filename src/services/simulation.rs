//! Simulation engine for generating sensor readings

use crate::models::*;
use crate::services::{InfluxBatchWriter, InfluxDbClient, MqttPublisher, OpcUaPublisher, ScenarioManager};
use chrono::Utc;
use rand::prelude::*;
use rand::rngs::StdRng;
use rand_distr::{Distribution, Normal};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{broadcast, mpsc, RwLock};
use tokio::time::{interval, Duration};
use tracing::{error, info, warn};

/// Simulation engine state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimulationState {
    Stopped,
    Running,
    Stopping,
}

/// Simulation engine for a tenant
pub struct SimulationEngine {
    /// Tenant ID
    tenant_id: TenantId,
    /// Current state
    state: Arc<RwLock<SimulationState>>,
    /// Sensor states
    sensors: Arc<RwLock<HashMap<String, SensorState>>>,
    /// Latest values cache (for fast reads)
    latest_values: Arc<RwLock<HashMap<String, SensorLatestValue>>>,
    /// Scenario manager
    scenario_manager: Arc<ScenarioManager>,
    /// InfluxDB batch writer
    influx_writer: Arc<InfluxBatchWriter>,
    /// Direct InfluxDB client for events
    influx_client: Arc<InfluxDbClient>,
    /// MQTT publisher (optional)
    mqtt_publisher: MqttPublisher,
    /// OPC UA publisher (optional)
    opcua_publisher: OpcUaPublisher,
    /// Tick interval in milliseconds
    tick_ms: u64,
    /// Channel to stop simulation
    stop_tx: Arc<RwLock<Option<mpsc::Sender<()>>>>,
    /// Broadcast channel for SSE updates
    update_tx: broadcast::Sender<SensorUpdate>,
    /// Start time
    started_at: Arc<RwLock<Option<chrono::DateTime<chrono::Utc>>>>,
    /// Tick counter
    tick_count: Arc<RwLock<u64>>,
}

/// Update message for SSE
#[derive(Debug, Clone, serde::Serialize)]
pub struct SensorUpdate {
    pub sensor_id: String,
    pub value: SensorValue,
    pub quality: SensorQuality,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl SimulationEngine {
    /// Create a new simulation engine
    pub fn new(
        tenant_id: TenantId,
        sensor_definitions: Vec<SensorDefinition>,
        tick_ms: u64,
        influx_writer: Arc<InfluxBatchWriter>,
        influx_client: Arc<InfluxDbClient>,
        mqtt_publisher: MqttPublisher,
        opcua_publisher: OpcUaPublisher,
    ) -> Self {
        let (update_tx, _) = broadcast::channel(1000);
        
        // Initialize sensor states
        let mut sensors = HashMap::new();
        let mut latest_values = HashMap::new();
        
        for def in sensor_definitions {
            let initial_value = match def.sensor_type {
                SensorType::DigitalIo => SensorValue::Boolean(def.baseline.center > 0.5),
                _ => SensorValue::Numeric(def.baseline.center),
            };
            
            let now = Utc::now();
            let state = SensorState {
                definition: def.clone(),
                random_walk_offset: 0.0,
                last_value: initial_value,
                quality: SensorQuality::Good,
                last_update: now,
            };
            
            let latest = SensorLatestValue {
                sensor_id: def.sensor_id.clone(),
                sensor_type: def.sensor_type,
                name: def.name.clone(),
                value: initial_value,
                quality: SensorQuality::Good,
                unit: def.effective_unit().to_string(),
                timestamp: now,
                site: def.site.clone(),
                area: def.area.clone(),
            };
            
            sensors.insert(def.sensor_id.clone(), state);
            latest_values.insert(def.sensor_id.clone(), latest);
        }

        let scenario_manager = Arc::new(ScenarioManager::new(tenant_id.clone()));

        Self {
            tenant_id,
            state: Arc::new(RwLock::new(SimulationState::Stopped)),
            sensors: Arc::new(RwLock::new(sensors)),
            latest_values: Arc::new(RwLock::new(latest_values)),
            scenario_manager,
            influx_writer,
            influx_client,
            mqtt_publisher,
            opcua_publisher,
            tick_ms,
            stop_tx: Arc::new(RwLock::new(None)),
            update_tx,
            started_at: Arc::new(RwLock::new(None)),
            tick_count: Arc::new(RwLock::new(0)),
        }
    }

    /// Start the simulation
    pub async fn start(&self) -> Result<(), SimulationError> {
        let mut state = self.state.write().await;
        if *state == SimulationState::Running {
            return Err(SimulationError::AlreadyRunning);
        }

        *state = SimulationState::Running;
        drop(state);

        // Record start time
        *self.started_at.write().await = Some(Utc::now());
        *self.tick_count.write().await = 0;

        // Create stop channel
        let (stop_tx, mut stop_rx) = mpsc::channel::<()>(1);
        *self.stop_tx.write().await = Some(stop_tx);

        // Write start event
        let event = SimEvent::info(SimEventType::SimulationStarted, "Simulation started");
        if let Err(e) = self.influx_client.write_event(&self.tenant_id, &event).await {
            warn!("Failed to write simulation start event: {}", e);
        }

        // Clone necessary handles for the simulation task
        let state = self.state.clone();
        let sensors = self.sensors.clone();
        let latest_values = self.latest_values.clone();
        let scenario_manager = self.scenario_manager.clone();
        let influx_writer = self.influx_writer.clone();
        let mqtt_publisher = self.mqtt_publisher.clone();
        let opcua_publisher = self.opcua_publisher.clone();
        let update_tx = self.update_tx.clone();
        let tick_ms = self.tick_ms;
        let tenant_id = self.tenant_id.clone();
        let tick_count = self.tick_count.clone();

        // Spawn simulation task
        tokio::spawn(async move {
            let mut tick_interval = interval(Duration::from_millis(tick_ms));
            
            loop {
                tokio::select! {
                    _ = stop_rx.recv() => {
                        info!("Simulation stopping for tenant {}", tenant_id);
                        break;
                    }
                    _ = tick_interval.tick() => {
                        // Check if we should continue
                        let current_state = *state.read().await;
                        if current_state != SimulationState::Running {
                            break;
                        }

                        // Execute simulation tick
                        Self::tick(
                            &tenant_id,
                            &sensors,
                            &latest_values,
                            &scenario_manager,
                            &influx_writer,
                            &mqtt_publisher,
                            &opcua_publisher,
                            &update_tx,
                        ).await;

                        // Increment tick counter
                        *tick_count.write().await += 1;
                    }
                }
            }

            *state.write().await = SimulationState::Stopped;
            info!("Simulation stopped for tenant {}", tenant_id);
        });

        info!("Simulation started for tenant {}", self.tenant_id);
        Ok(())
    }

    /// Stop the simulation
    pub async fn stop(&self) -> Result<(), SimulationError> {
        let mut state = self.state.write().await;
        if *state != SimulationState::Running {
            return Err(SimulationError::NotRunning);
        }

        *state = SimulationState::Stopping;
        drop(state);

        // Send stop signal
        if let Some(stop_tx) = self.stop_tx.write().await.take() {
            let _ = stop_tx.send(()).await;
        }

        // Write stop event
        let event = SimEvent::info(SimEventType::SimulationStopped, "Simulation stopped");
        if let Err(e) = self.influx_client.write_event(&self.tenant_id, &event).await {
            warn!("Failed to write simulation stop event: {}", e);
        }

        info!("Simulation stop requested for tenant {}", self.tenant_id);
        Ok(())
    }

    /// Get current state
    pub async fn get_state(&self) -> SimulationState {
        *self.state.read().await
    }

    /// Get simulation status
    pub async fn get_status(&self) -> SimulationStatus {
        let state = *self.state.read().await;
        let started_at = *self.started_at.read().await;
        let tick_count = *self.tick_count.read().await;
        let sensors = self.sensors.read().await;

        SimulationStatus {
            running: state == SimulationState::Running,
            state: format!("{:?}", state),
            tick_ms: self.tick_ms,
            started_at,
            tick_count,
            sensor_count: sensors.len(),
            active_scenario_count: self.scenario_manager.running_count().await,
        }
    }

    /// Get latest values for all sensors
    pub async fn get_latest_values(&self) -> Vec<SensorLatestValue> {
        let latest = self.latest_values.read().await;
        latest.values().cloned().collect()
    }

    /// Get latest value for a specific sensor
    pub async fn get_sensor_latest(&self, sensor_id: &str) -> Option<SensorLatestValue> {
        let latest = self.latest_values.read().await;
        latest.get(sensor_id).cloned()
    }

    /// Get sensor definitions
    pub async fn get_sensor_definitions(&self) -> Vec<SensorDefinition> {
        let sensors = self.sensors.read().await;
        sensors.values().map(|s| s.definition.clone()).collect()
    }

    /// Get a broadcast receiver for SSE updates
    pub fn subscribe(&self) -> broadcast::Receiver<SensorUpdate> {
        self.update_tx.subscribe()
    }

    /// Get the scenario manager
    pub fn scenario_manager(&self) -> Arc<ScenarioManager> {
        self.scenario_manager.clone()
    }

    /// Execute a single simulation tick
    async fn tick(
        tenant_id: &TenantId,
        sensors: &Arc<RwLock<HashMap<String, SensorState>>>,
        latest_values: &Arc<RwLock<HashMap<String, SensorLatestValue>>>,
        scenario_manager: &Arc<ScenarioManager>,
        influx_writer: &Arc<InfluxBatchWriter>,
        mqtt_publisher: &MqttPublisher,
        opcua_publisher: &OpcUaPublisher,
        update_tx: &broadcast::Sender<SensorUpdate>,
    ) {
        let now = Utc::now();
        let mut rng = StdRng::from_entropy();
        let mut readings = Vec::new();
        let mut updates = Vec::new();

        // Get active scenario effects
        let scenario_effects = scenario_manager.get_active_effects().await;

        // Generate readings for all sensors
        let mut sensors_guard = sensors.write().await;
        for (sensor_id, state) in sensors_guard.iter_mut() {
            // Check for scenario effects on this sensor
            let effect = scenario_effects.get(sensor_id);

            // Check for dropout
            if let Some(eff) = effect {
                if eff.dropout {
                    // Skip this sensor (dropout)
                    continue;
                }
            }

            // Generate new value based on sensor type
            let (new_value, new_quality) = match state.definition.sensor_type {
                SensorType::DigitalIo => {
                    generate_digital_value(state, effect, &mut rng)
                }
                _ => {
                    generate_numeric_value(state, effect, &mut rng)
                }
            };

            // Update sensor state
            state.last_value = new_value;
            state.quality = new_quality;
            state.last_update = now;

            // Create reading for InfluxDB
            let reading = SensorReading {
                tenant_id: tenant_id.clone(),
                sensor_id: sensor_id.clone(),
                sensor_type: state.definition.sensor_type,
                unit: state.definition.effective_unit().to_string(),
                site: state.definition.site.clone(),
                area: state.definition.area.clone(),
                value: new_value,
                quality: new_quality,
                timestamp: now,
                scenario_context: effect.map(|_| "scenario_active".to_string()),
            };
            readings.push(reading);

            // Create update for SSE
            updates.push((sensor_id.clone(), new_value, new_quality, now));
        }
        drop(sensors_guard);

        // Update latest values cache
        let mut latest_guard = latest_values.write().await;
        for (sensor_id, value, quality, timestamp) in &updates {
            if let Some(latest) = latest_guard.get_mut(sensor_id) {
                latest.value = *value;
                latest.quality = *quality;
                latest.timestamp = *timestamp;
            }
        }
        drop(latest_guard);

        // Write readings to InfluxDB and publish to MQTT
        for reading in &readings {
            if let Err(e) = influx_writer.queue_reading(reading.clone()).await {
                error!("Failed to queue reading: {}", e);
            }
        }

        // Publish to MQTT (if enabled)
        if mqtt_publisher.is_enabled() {
            if let Err(e) = mqtt_publisher.publish_readings(tenant_id, &readings).await {
                warn!("Failed to publish readings to MQTT: {}", e);
            }
        }

        // Publish to OPC UA (if enabled)
        if opcua_publisher.is_enabled() {
            for reading in &readings {
                opcua_publisher
                    .publish_sensor_value(tenant_id, &reading.sensor_id, reading.value, reading.quality)
                    .await;
            }
        }

        // Send SSE updates
        for (sensor_id, value, quality, timestamp) in updates {
            let update = SensorUpdate {
                sensor_id,
                value,
                quality,
                timestamp,
            };
            // Ignore send errors (no subscribers)
            let _ = update_tx.send(update);
        }

        // Check and expire scenarios
        scenario_manager.check_expirations().await;
    }
}

/// Effect applied to a sensor by active scenarios
#[derive(Debug, Clone, Default)]
pub struct ScenarioEffect {
    /// Spike delta to add
    pub spike_delta: f64,
    /// Drift accumulated value
    pub drift_value: f64,
    /// Stuck at value (if Some, use this value instead of generating)
    pub stuck_at: Option<f64>,
    /// Skip this reading (dropout)
    pub dropout: bool,
    /// Toggle storm (for digital sensors)
    pub toggle_storm: bool,
    /// Quality override
    pub quality_override: Option<SensorQuality>,
}

/// Generate a numeric sensor value
fn generate_numeric_value(
    state: &mut SensorState,
    effect: Option<&ScenarioEffect>,
    rng: &mut impl Rng,
) -> (SensorValue, SensorQuality) {
    let def = &state.definition;
    let baseline = &def.baseline;
    let noise = &def.noise;

    // Check for stuck-at scenario
    if let Some(eff) = effect {
        if let Some(stuck_value) = eff.stuck_at {
            let quality = eff.quality_override.unwrap_or(SensorQuality::Suspect);
            return (SensorValue::Numeric(stuck_value), quality);
        }
    }

    // Generate base value with random walk
    let normal = Normal::new(0.0, noise.std_dev).unwrap_or(Normal::new(0.0, 1.0).unwrap());
    let noise_sample: f64 = normal.sample(rng);
    
    // Update random walk
    state.random_walk_offset += noise_sample * noise.random_walk_factor;
    // Mean reversion for random walk
    state.random_walk_offset *= 0.99;

    let mut value = baseline.center + state.random_walk_offset + noise_sample;

    // Apply scenario effects
    if let Some(eff) = effect {
        value += eff.spike_delta;
        value += eff.drift_value;
    }

    // Clamp to valid range
    value = value.clamp(baseline.min, baseline.max);

    let quality = effect
        .and_then(|e| e.quality_override)
        .unwrap_or(SensorQuality::Good);

    (SensorValue::Numeric(value), quality)
}

/// Generate a digital sensor value
fn generate_digital_value(
    state: &mut SensorState,
    effect: Option<&ScenarioEffect>,
    rng: &mut impl Rng,
) -> (SensorValue, SensorQuality) {
    let current = state.last_value.as_bool().unwrap_or(false);

    // Check for toggle storm
    if let Some(eff) = effect {
        if eff.toggle_storm {
            // Toggle with high probability
            let new_value = if rng.gen_bool(0.8) { !current } else { current };
            let quality = eff.quality_override.unwrap_or(SensorQuality::Suspect);
            return (SensorValue::Boolean(new_value), quality);
        }
    }

    // Normal digital sensor: rarely changes
    let change_probability = 0.001; // 0.1% chance per tick
    let new_value = if rng.gen_bool(change_probability) {
        !current
    } else {
        current
    };

    let quality = effect
        .and_then(|e| e.quality_override)
        .unwrap_or(SensorQuality::Good);

    (SensorValue::Boolean(new_value), quality)
}

/// Simulation status response
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SimulationStatus {
    pub running: bool,
    pub state: String,
    pub tick_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<chrono::DateTime<chrono::Utc>>,
    pub tick_count: u64,
    pub sensor_count: usize,
    pub active_scenario_count: usize,
}

/// Simulation errors
#[derive(Debug, thiserror::Error)]
pub enum SimulationError {
    #[error("Simulation is already running")]
    AlreadyRunning,
    #[error("Simulation is not running")]
    NotRunning,
    #[error("Internal error: {0}")]
    Internal(String),
}
