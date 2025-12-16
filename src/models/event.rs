//! Event models for simulation events

use serde::{Deserialize, Serialize};

/// Event types for sim_events measurement
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimEventType {
    /// Simulation started
    SimulationStarted,
    /// Simulation stopped
    SimulationStopped,
    /// Scenario started
    ScenarioStarted,
    /// Scenario stopped
    ScenarioStopped,
    /// Fault injected into sensor
    SensorFaultInjected,
    /// Fault cleared from sensor
    SensorFaultCleared,
}

impl SimEventType {
    pub fn as_str(&self) -> &'static str {
        match self {
            SimEventType::SimulationStarted => "simulation_started",
            SimEventType::SimulationStopped => "simulation_stopped",
            SimEventType::ScenarioStarted => "scenario_started",
            SimEventType::ScenarioStopped => "scenario_stopped",
            SimEventType::SensorFaultInjected => "sensor_fault_injected",
            SimEventType::SensorFaultCleared => "sensor_fault_cleared",
        }
    }
}

/// Event severity levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum EventSeverity {
    Info = 0,
    Warning = 1,
    Error = 2,
}

impl EventSeverity {
    pub fn as_int(&self) -> i32 {
        *self as i32
    }
}

/// A simulation event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimEvent {
    /// Event type
    pub event_type: SimEventType,
    /// Associated scenario ID (if applicable)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scenario_id: Option<String>,
    /// Associated sensor ID (if applicable)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sensor_id: Option<String>,
    /// Event message
    pub message: String,
    /// Severity level
    pub severity: EventSeverity,
    /// Additional payload (JSON)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<serde_json::Value>,
    /// Event timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl SimEvent {
    pub fn info(event_type: SimEventType, message: impl Into<String>) -> Self {
        Self {
            event_type,
            scenario_id: None,
            sensor_id: None,
            message: message.into(),
            severity: EventSeverity::Info,
            payload: None,
            timestamp: chrono::Utc::now(),
        }
    }

    pub fn with_scenario(mut self, scenario_id: impl Into<String>) -> Self {
        self.scenario_id = Some(scenario_id.into());
        self
    }

    pub fn with_sensor(mut self, sensor_id: impl Into<String>) -> Self {
        self.sensor_id = Some(sensor_id.into());
        self
    }

    pub fn with_payload(mut self, payload: serde_json::Value) -> Self {
        self.payload = Some(payload);
        self
    }
}

/// Recent events for API response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentEvent {
    pub event_type: SimEventType,
    pub message: String,
    pub severity: EventSeverity,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scenario_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sensor_id: Option<String>,
}

impl From<SimEvent> for RecentEvent {
    fn from(event: SimEvent) -> Self {
        Self {
            event_type: event.event_type,
            message: event.message,
            severity: event.severity,
            timestamp: event.timestamp,
            scenario_id: event.scenario_id,
            sensor_id: event.sensor_id,
        }
    }
}
