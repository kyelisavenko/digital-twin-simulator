//! Sensor models and types

use serde::{Deserialize, Serialize};

/// Types of sensors supported by the simulator
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SensorType {
    Temperature,
    Pressure,
    Vibration,
    DigitalIo,
    Humidity,
    FlowRate,
}

impl SensorType {
    pub fn as_str(&self) -> &'static str {
        match self {
            SensorType::Temperature => "temperature",
            SensorType::Pressure => "pressure",
            SensorType::Vibration => "vibration",
            SensorType::DigitalIo => "digital_io",
            SensorType::Humidity => "humidity",
            SensorType::FlowRate => "flow_rate",
        }
    }

    pub fn default_unit(&self) -> &'static str {
        match self {
            SensorType::Temperature => "C",
            SensorType::Pressure => "kPa",
            SensorType::Vibration => "g",
            SensorType::DigitalIo => "bool",
            SensorType::Humidity => "%",
            SensorType::FlowRate => "L/min",
        }
    }
}

/// Baseline parameters for sensor value generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensorBaseline {
    /// Center value for numeric sensors
    pub center: f64,
    /// Minimum value (for clamping)
    pub min: f64,
    /// Maximum value (for clamping)
    pub max: f64,
}

impl Default for SensorBaseline {
    fn default() -> Self {
        Self {
            center: 25.0,
            min: 0.0,
            max: 100.0,
        }
    }
}

/// Noise parameters for sensor value generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensorNoise {
    /// Standard deviation for Gaussian noise
    pub std_dev: f64,
    /// Random walk factor (0.0 = no walk, 1.0 = full random walk)
    pub random_walk_factor: f64,
}

impl Default for SensorNoise {
    fn default() -> Self {
        Self {
            std_dev: 1.0,
            random_walk_factor: 0.1,
        }
    }
}

/// Quality indicator for sensor readings
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum SensorQuality {
    Good = 0,
    Suspect = 1,
    Bad = 2,
}

impl SensorQuality {
    pub fn as_int(&self) -> i32 {
        *self as i32
    }
}

/// A sensor instance definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensorDefinition {
    /// Unique identifier for the sensor
    pub sensor_id: String,
    /// Human-readable name
    pub name: String,
    /// Type of sensor
    pub sensor_type: SensorType,
    /// Unit of measurement (defaults to type's default)
    #[serde(default)]
    pub unit: Option<String>,
    /// Sampling interval in milliseconds (defaults to global tick)
    #[serde(default)]
    pub sampling_interval_ms: Option<u64>,
    /// Baseline parameters
    #[serde(default)]
    pub baseline: SensorBaseline,
    /// Noise parameters
    #[serde(default)]
    pub noise: SensorNoise,
    /// Optional site/location
    #[serde(default)]
    pub site: Option<String>,
    /// Optional area within site
    #[serde(default)]
    pub area: Option<String>,
}

impl SensorDefinition {
    pub fn effective_unit(&self) -> &str {
        self.unit.as_deref().unwrap_or(self.sensor_type.default_unit())
    }
}

/// Runtime state of a sensor during simulation
#[derive(Debug, Clone)]
pub struct SensorState {
    /// The sensor definition
    pub definition: SensorDefinition,
    /// Current accumulated random walk offset
    pub random_walk_offset: f64,
    /// Last generated value
    pub last_value: SensorValue,
    /// Current quality
    pub quality: SensorQuality,
    /// Timestamp of last update
    pub last_update: chrono::DateTime<chrono::Utc>,
}

/// Sensor value (numeric or boolean)
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SensorValue {
    Numeric(f64),
    Boolean(bool),
}

impl SensorValue {
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            SensorValue::Numeric(v) => Some(*v),
            SensorValue::Boolean(_) => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            SensorValue::Boolean(v) => Some(*v),
            SensorValue::Numeric(_) => None,
        }
    }
}

/// Latest sensor data for API responses
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensorLatestValue {
    pub sensor_id: String,
    pub sensor_type: SensorType,
    pub name: String,
    pub value: SensorValue,
    pub quality: SensorQuality,
    pub unit: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub area: Option<String>,
}
