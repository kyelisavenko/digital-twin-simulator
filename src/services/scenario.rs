//! Scenario management for fault injection

use crate::models::*;
use crate::services::simulation::ScenarioEffect;
use chrono::{Duration, Utc};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::info;
use uuid::Uuid;

/// Scenario manager for a tenant
pub struct ScenarioManager {
    tenant_id: TenantId,
    /// Running scenarios
    running: Arc<RwLock<HashMap<String, RunningScenario>>>,
    /// Pre-computed effects per sensor
    effects: Arc<RwLock<HashMap<String, ScenarioEffect>>>,
}

impl ScenarioManager {
    /// Create a new scenario manager
    pub fn new(tenant_id: TenantId) -> Self {
        Self {
            tenant_id,
            running: Arc::new(RwLock::new(HashMap::new())),
            effects: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Start a new scenario
    pub async fn start_scenario(
        &self,
        request: StartScenarioRequest,
        sensors: &[(String, SensorType)],
    ) -> Result<RunningScenario, ScenarioError> {
        let instance_id = Uuid::new_v4().to_string();
        let now = Utc::now();

        // Resolve targets
        let affected_sensors = request.targets.resolve_targets(sensors);
        if affected_sensors.is_empty() {
            return Err(ScenarioError::NoTargetsMatched);
        }

        let ends_at = request.duration_ms.map(|d| now + Duration::milliseconds(d as i64));

        let scenario = RunningScenario {
            instance_id: instance_id.clone(),
            scenario_type: request.scenario_type,
            targets: request.targets,
            params: request.params,
            started_at: now,
            ends_at,
            affected_sensors: affected_sensors.clone(),
            accumulated_drift: 0.0,
        };

        // Store running scenario
        self.running.write().await.insert(instance_id.clone(), scenario.clone());

        // Update effects
        self.recompute_effects().await;

        info!(
            "Started scenario {} ({:?}) affecting {} sensors for tenant {}",
            instance_id,
            request.scenario_type,
            affected_sensors.len(),
            self.tenant_id
        );

        Ok(scenario)
    }

    /// Stop a running scenario
    pub async fn stop_scenario(&self, instance_id: &str) -> Result<(), ScenarioError> {
        let removed = self.running.write().await.remove(instance_id);
        
        if removed.is_none() {
            return Err(ScenarioError::NotFound(instance_id.to_string()));
        }

        // Update effects
        self.recompute_effects().await;

        info!("Stopped scenario {} for tenant {}", instance_id, self.tenant_id);
        Ok(())
    }

    /// Get list of running scenarios
    pub async fn get_running(&self) -> Vec<RunningScenarioInfo> {
        let running = self.running.read().await;
        running
            .values()
            .map(|s| RunningScenarioInfo {
                instance_id: s.instance_id.clone(),
                scenario_type: s.scenario_type,
                started_at: s.started_at,
                ends_at: s.ends_at,
                affected_sensor_count: s.affected_sensors.len(),
            })
            .collect()
    }

    /// Get count of running scenarios
    pub async fn running_count(&self) -> usize {
        self.running.read().await.len()
    }

    /// Get active effects for all sensors
    pub async fn get_active_effects(&self) -> HashMap<String, ScenarioEffect> {
        self.effects.read().await.clone()
    }

    /// Check and expire scenarios that have exceeded their duration
    pub async fn check_expirations(&self) {
        let now = Utc::now();
        let mut expired = Vec::new();

        {
            let running = self.running.read().await;
            for (id, scenario) in running.iter() {
                if let Some(ends_at) = scenario.ends_at {
                    if now >= ends_at {
                        expired.push(id.clone());
                    }
                }
            }
        }

        if !expired.is_empty() {
            let mut running = self.running.write().await;
            for id in &expired {
                running.remove(id);
                info!("Scenario {} expired for tenant {}", id, self.tenant_id);
            }
            drop(running);

            // Recompute effects
            self.recompute_effects().await;
        }
    }

    /// Recompute effects from all running scenarios
    async fn recompute_effects(&self) {
        let mut new_effects: HashMap<String, ScenarioEffect> = HashMap::new();
        let mut running = self.running.write().await;
        let now = Utc::now();

        for scenario in running.values_mut() {
            // Update drift accumulation
            if scenario.scenario_type == ScenarioType::Drift {
                if let Ok(params) = serde_json::from_value::<DriftParams>(scenario.params.clone()) {
                    let elapsed_secs = (now - scenario.started_at).num_milliseconds() as f64 / 1000.0;
                    scenario.accumulated_drift = params.rate_per_second * elapsed_secs;
                    
                    // Apply max drift cap if specified
                    if let Some(max) = params.max_drift {
                        if scenario.accumulated_drift.abs() > max {
                            scenario.accumulated_drift = scenario.accumulated_drift.signum() * max;
                        }
                    }
                }
            }

            // Apply effects to affected sensors
            for sensor_id in &scenario.affected_sensors {
                let effect = new_effects.entry(sensor_id.clone()).or_default();

                match scenario.scenario_type {
                    ScenarioType::Spike => {
                        if let Ok(params) = serde_json::from_value::<SpikeParams>(scenario.params.clone()) {
                            effect.spike_delta += params.delta;
                        }
                        effect.quality_override = Some(SensorQuality::Suspect);
                    }
                    ScenarioType::Drift => {
                        effect.drift_value += scenario.accumulated_drift;
                        effect.quality_override = Some(SensorQuality::Suspect);
                    }
                    ScenarioType::StuckAt => {
                        if let Ok(params) = serde_json::from_value::<StuckAtParams>(scenario.params.clone()) {
                            effect.stuck_at = params.value.or(Some(0.0)); // Will be replaced by last value in simulation
                        }
                        effect.quality_override = Some(SensorQuality::Bad);
                    }
                    ScenarioType::Dropout => {
                        effect.dropout = true;
                        effect.quality_override = Some(SensorQuality::Bad);
                    }
                    ScenarioType::DigitalToggleStorm => {
                        effect.toggle_storm = true;
                        effect.quality_override = Some(SensorQuality::Suspect);
                    }
                }
            }
        }

        *self.effects.write().await = new_effects;
    }
}

/// Available scenario definitions
pub fn get_scenario_definitions() -> Vec<ScenarioDefinition> {
    vec![
        ScenarioDefinition {
            scenario_id: "spike".to_string(),
            name: "Spike".to_string(),
            description: "Sudden increase/decrease for numeric sensors".to_string(),
            scenario_type: ScenarioType::Spike,
            default_params: serde_json::json!({ "delta": 25.0 }),
        },
        ScenarioDefinition {
            scenario_id: "drift".to_string(),
            name: "Drift".to_string(),
            description: "Gradual trend change over time".to_string(),
            scenario_type: ScenarioType::Drift,
            default_params: serde_json::json!({ "rate_per_second": 0.5, "max_drift": null }),
        },
        ScenarioDefinition {
            scenario_id: "stuck_at".to_string(),
            name: "Stuck At".to_string(),
            description: "Sensor stops changing (stuck at last or specified value)".to_string(),
            scenario_type: ScenarioType::StuckAt,
            default_params: serde_json::json!({ "value": null }),
        },
        ScenarioDefinition {
            scenario_id: "dropout".to_string(),
            name: "Dropout".to_string(),
            description: "Missing data for a period".to_string(),
            scenario_type: ScenarioType::Dropout,
            default_params: serde_json::json!({ "probability": 1.0 }),
        },
        ScenarioDefinition {
            scenario_id: "digital_toggle_storm".to_string(),
            name: "Digital Toggle Storm".to_string(),
            description: "Rapid toggling for digital sensors".to_string(),
            scenario_type: ScenarioType::DigitalToggleStorm,
            default_params: serde_json::json!({ "frequency_multiplier": 10.0 }),
        },
    ]
}

/// Scenario errors
#[derive(Debug, thiserror::Error)]
pub enum ScenarioError {
    #[error("Scenario not found: {0}")]
    NotFound(String),
    #[error("No targets matched the scenario criteria")]
    NoTargetsMatched,
    #[error("Invalid scenario parameters: {0}")]
    InvalidParams(String),
}
