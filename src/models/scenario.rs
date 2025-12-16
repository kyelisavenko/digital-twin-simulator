//! Scenario models for fault injection and simulation modifications

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Types of scenarios (fault injection patterns)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScenarioType {
    /// Sudden increase/decrease for numeric sensors
    Spike,
    /// Gradual trend change
    Drift,
    /// Sensor stops changing (stuck at last value)
    StuckAt,
    /// Missing data for a period
    Dropout,
    /// Rapid toggling for digital sensors
    DigitalToggleStorm,
}

impl ScenarioType {
    pub fn as_str(&self) -> &'static str {
        match self {
            ScenarioType::Spike => "spike",
            ScenarioType::Drift => "drift",
            ScenarioType::StuckAt => "stuck_at",
            ScenarioType::Dropout => "dropout",
            ScenarioType::DigitalToggleStorm => "digital_toggle_storm",
        }
    }
}

/// Target selection for a scenario
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ScenarioTarget {
    /// Target specific sensor IDs
    BySensorIds { sensor_ids: Vec<String> },
    /// Target all sensors of a specific type
    BySensorType { sensor_type: super::SensorType },
    /// Target all sensors
    All,
}

impl ScenarioTarget {
    /// Get all targeted sensor IDs
    pub fn resolve_targets(&self, sensors: &[(String, super::SensorType)]) -> HashSet<String> {
        match self {
            ScenarioTarget::BySensorIds { sensor_ids } => {
                sensor_ids.iter().cloned().collect()
            }
            ScenarioTarget::BySensorType { sensor_type } => {
                sensors
                    .iter()
                    .filter(|(_, t)| t == sensor_type)
                    .map(|(id, _)| id.clone())
                    .collect()
            }
            ScenarioTarget::All => {
                sensors.iter().map(|(id, _)| id.clone()).collect()
            }
        }
    }
}

/// Parameters for scenario execution
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ScenarioParams {
    Spike(SpikeParams),
    Drift(DriftParams),
    StuckAt(StuckAtParams),
    Dropout(DropoutParams),
    DigitalToggleStorm(ToggleStormParams),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpikeParams {
    /// Delta to add/subtract from baseline
    pub delta: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriftParams {
    /// Rate of change per second
    pub rate_per_second: f64,
    /// Maximum drift before capping
    #[serde(default)]
    pub max_drift: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StuckAtParams {
    /// Optional specific value to stick at (otherwise uses last value)
    #[serde(default)]
    pub value: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DropoutParams {
    /// Probability of dropout per tick (0.0 to 1.0)
    #[serde(default = "default_dropout_probability")]
    pub probability: f64,
}

fn default_dropout_probability() -> f64 {
    1.0 // 100% dropout by default
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToggleStormParams {
    /// Toggle frequency multiplier
    #[serde(default = "default_toggle_frequency")]
    pub frequency_multiplier: f64,
}

fn default_toggle_frequency() -> f64 {
    10.0
}

/// A scenario definition (template)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioDefinition {
    /// Unique identifier
    pub scenario_id: String,
    /// Human-readable name
    pub name: String,
    /// Description
    pub description: String,
    /// Type of scenario
    pub scenario_type: ScenarioType,
    /// Default parameters
    pub default_params: serde_json::Value,
}

/// Request to start a scenario
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartScenarioRequest {
    /// Scenario type to start
    pub scenario_type: ScenarioType,
    /// Target selection
    pub targets: ScenarioTarget,
    /// Parameters (type-specific)
    pub params: serde_json::Value,
    /// Duration in milliseconds (None = runs until stopped)
    #[serde(default)]
    pub duration_ms: Option<u64>,
}

/// A running scenario instance
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunningScenario {
    /// Unique instance ID
    pub instance_id: String,
    /// Scenario type
    pub scenario_type: ScenarioType,
    /// Target selection
    pub targets: ScenarioTarget,
    /// Parameters
    pub params: serde_json::Value,
    /// When the scenario started
    pub started_at: chrono::DateTime<chrono::Utc>,
    /// When the scenario should end (if duration-limited)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Resolved sensor IDs affected
    pub affected_sensors: HashSet<String>,
    /// Current accumulated drift (for drift scenarios)
    #[serde(skip)]
    pub accumulated_drift: f64,
}

/// Response for running scenarios list
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunningScenarioInfo {
    pub instance_id: String,
    pub scenario_type: ScenarioType,
    pub started_at: chrono::DateTime<chrono::Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_at: Option<chrono::DateTime<chrono::Utc>>,
    pub affected_sensor_count: usize,
}
