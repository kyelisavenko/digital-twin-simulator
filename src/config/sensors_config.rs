//! Sensors configuration loader

use crate::models::SensorDefinition;
use super::ConfigError;
use std::path::Path;

/// Load sensors configuration from a JSON file
pub fn load_sensors_config(path: &str) -> Result<Vec<SensorDefinition>, ConfigError> {
    let path = Path::new(path);
    
    if !path.exists() {
        tracing::warn!("Sensors config file not found at {:?}, using default sensors", path);
        return Ok(default_sensors());
    }

    let content = std::fs::read_to_string(path)
        .map_err(|e| ConfigError::FileLoadError(format!("{}: {}", path.display(), e)))?;

    let sensors: Vec<SensorDefinition> = serde_json::from_str(&content)
        .map_err(|e| ConfigError::ParseError(format!("Failed to parse sensors config: {}", e)))?;

    tracing::info!("Loaded {} sensor definitions from {:?}", sensors.len(), path);
    Ok(sensors)
}

/// Default sensor configurations for demo/testing
pub fn default_sensors() -> Vec<SensorDefinition> {
    use crate::models::{SensorBaseline, SensorNoise, SensorType};

    vec![
        // Temperature sensors
        SensorDefinition {
            sensor_id: "temp-001".to_string(),
            name: "Reactor Temperature".to_string(),
            sensor_type: SensorType::Temperature,
            unit: Some("C".to_string()),
            sampling_interval_ms: None,
            baseline: SensorBaseline { center: 75.0, min: 20.0, max: 150.0 },
            noise: SensorNoise { std_dev: 2.0, random_walk_factor: 0.1 },
            site: Some("plant-a".to_string()),
            area: Some("reactor-1".to_string()),
        },
        SensorDefinition {
            sensor_id: "temp-002".to_string(),
            name: "Cooling Tower Temperature".to_string(),
            sensor_type: SensorType::Temperature,
            unit: Some("C".to_string()),
            sampling_interval_ms: None,
            baseline: SensorBaseline { center: 35.0, min: 10.0, max: 60.0 },
            noise: SensorNoise { std_dev: 1.5, random_walk_factor: 0.15 },
            site: Some("plant-a".to_string()),
            area: Some("cooling".to_string()),
        },
        SensorDefinition {
            sensor_id: "temp-003".to_string(),
            name: "Ambient Temperature".to_string(),
            sensor_type: SensorType::Temperature,
            unit: Some("C".to_string()),
            sampling_interval_ms: None,
            baseline: SensorBaseline { center: 22.0, min: -10.0, max: 45.0 },
            noise: SensorNoise { std_dev: 0.5, random_walk_factor: 0.05 },
            site: Some("plant-a".to_string()),
            area: Some("outdoor".to_string()),
        },

        // Pressure sensors
        SensorDefinition {
            sensor_id: "pres-001".to_string(),
            name: "Main Line Pressure".to_string(),
            sensor_type: SensorType::Pressure,
            unit: Some("kPa".to_string()),
            sampling_interval_ms: None,
            baseline: SensorBaseline { center: 500.0, min: 0.0, max: 1000.0 },
            noise: SensorNoise { std_dev: 10.0, random_walk_factor: 0.08 },
            site: Some("plant-a".to_string()),
            area: Some("main-line".to_string()),
        },
        SensorDefinition {
            sensor_id: "pres-002".to_string(),
            name: "Hydraulic System Pressure".to_string(),
            sensor_type: SensorType::Pressure,
            unit: Some("kPa".to_string()),
            sampling_interval_ms: None,
            baseline: SensorBaseline { center: 1200.0, min: 0.0, max: 2000.0 },
            noise: SensorNoise { std_dev: 25.0, random_walk_factor: 0.12 },
            site: Some("plant-a".to_string()),
            area: Some("hydraulics".to_string()),
        },

        // Vibration sensors
        SensorDefinition {
            sensor_id: "vib-001".to_string(),
            name: "Motor Vibration".to_string(),
            sensor_type: SensorType::Vibration,
            unit: Some("g".to_string()),
            sampling_interval_ms: None,
            baseline: SensorBaseline { center: 0.5, min: 0.0, max: 5.0 },
            noise: SensorNoise { std_dev: 0.1, random_walk_factor: 0.2 },
            site: Some("plant-a".to_string()),
            area: Some("motor-room".to_string()),
        },
        SensorDefinition {
            sensor_id: "vib-002".to_string(),
            name: "Pump Vibration".to_string(),
            sensor_type: SensorType::Vibration,
            unit: Some("g".to_string()),
            sampling_interval_ms: None,
            baseline: SensorBaseline { center: 0.3, min: 0.0, max: 3.0 },
            noise: SensorNoise { std_dev: 0.05, random_walk_factor: 0.15 },
            site: Some("plant-a".to_string()),
            area: Some("pump-station".to_string()),
        },

        // Digital I/O sensors
        SensorDefinition {
            sensor_id: "dio-001".to_string(),
            name: "Emergency Stop".to_string(),
            sensor_type: SensorType::DigitalIo,
            unit: None,
            sampling_interval_ms: None,
            baseline: SensorBaseline { center: 0.0, min: 0.0, max: 1.0 },
            noise: SensorNoise { std_dev: 0.0, random_walk_factor: 0.0 },
            site: Some("plant-a".to_string()),
            area: Some("control-room".to_string()),
        },
        SensorDefinition {
            sensor_id: "dio-002".to_string(),
            name: "Valve Position".to_string(),
            sensor_type: SensorType::DigitalIo,
            unit: None,
            sampling_interval_ms: None,
            baseline: SensorBaseline { center: 1.0, min: 0.0, max: 1.0 },
            noise: SensorNoise { std_dev: 0.0, random_walk_factor: 0.0 },
            site: Some("plant-a".to_string()),
            area: Some("main-line".to_string()),
        },

        // Humidity sensor
        SensorDefinition {
            sensor_id: "hum-001".to_string(),
            name: "Control Room Humidity".to_string(),
            sensor_type: SensorType::Humidity,
            unit: Some("%".to_string()),
            sampling_interval_ms: None,
            baseline: SensorBaseline { center: 45.0, min: 0.0, max: 100.0 },
            noise: SensorNoise { std_dev: 2.0, random_walk_factor: 0.1 },
            site: Some("plant-a".to_string()),
            area: Some("control-room".to_string()),
        },

        // Flow rate sensor
        SensorDefinition {
            sensor_id: "flow-001".to_string(),
            name: "Main Pipeline Flow".to_string(),
            sensor_type: SensorType::FlowRate,
            unit: Some("L/min".to_string()),
            sampling_interval_ms: None,
            baseline: SensorBaseline { center: 150.0, min: 0.0, max: 500.0 },
            noise: SensorNoise { std_dev: 5.0, random_walk_factor: 0.1 },
            site: Some("plant-a".to_string()),
            area: Some("main-line".to_string()),
        },
    ]
}
