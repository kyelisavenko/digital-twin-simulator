//! Tests for sensor models

use crate::models::{
    SensorBaseline, SensorDefinition, SensorLatestValue, SensorNoise, SensorQuality,
    SensorState, SensorType, SensorValue,
};
use chrono::Utc;

#[cfg(test)]
mod sensor_type_tests {
    use super::*;

    #[test]
    fn test_sensor_type_as_str() {
        assert_eq!(SensorType::Temperature.as_str(), "temperature");
        assert_eq!(SensorType::Pressure.as_str(), "pressure");
        assert_eq!(SensorType::Vibration.as_str(), "vibration");
        assert_eq!(SensorType::DigitalIo.as_str(), "digital_io");
        assert_eq!(SensorType::Humidity.as_str(), "humidity");
        assert_eq!(SensorType::FlowRate.as_str(), "flow_rate");
    }

    #[test]
    fn test_sensor_type_default_units() {
        assert_eq!(SensorType::Temperature.default_unit(), "C");
        assert_eq!(SensorType::Pressure.default_unit(), "kPa");
        assert_eq!(SensorType::Vibration.default_unit(), "g");
        assert_eq!(SensorType::DigitalIo.default_unit(), "bool");
        assert_eq!(SensorType::Humidity.default_unit(), "%");
        assert_eq!(SensorType::FlowRate.default_unit(), "L/min");
    }

    #[test]
    fn test_sensor_type_serialization() {
        let temp = SensorType::Temperature;
        let json = serde_json::to_string(&temp).unwrap();
        assert_eq!(json, "\"temperature\"");

        let deserialized: SensorType = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, SensorType::Temperature);
    }

    #[test]
    fn test_all_sensor_types_serialization_roundtrip() {
        let types = vec![
            SensorType::Temperature,
            SensorType::Pressure,
            SensorType::Vibration,
            SensorType::DigitalIo,
            SensorType::Humidity,
            SensorType::FlowRate,
        ];

        for sensor_type in types {
            let json = serde_json::to_string(&sensor_type).unwrap();
            let deserialized: SensorType = serde_json::from_str(&json).unwrap();
            assert_eq!(deserialized, sensor_type);
        }
    }
}

#[cfg(test)]
mod sensor_value_tests {
    use super::*;

    #[test]
    fn test_numeric_value() {
        let value = SensorValue::Numeric(25.5);
        assert_eq!(value.as_f64(), Some(25.5));
        assert_eq!(value.as_bool(), None);
    }

    #[test]
    fn test_boolean_value() {
        let value = SensorValue::Boolean(true);
        assert_eq!(value.as_bool(), Some(true));
        assert_eq!(value.as_f64(), None);

        let value_false = SensorValue::Boolean(false);
        assert_eq!(value_false.as_bool(), Some(false));
    }

    #[test]
    fn test_sensor_value_serialization_numeric() {
        let value = SensorValue::Numeric(42.5);
        let json = serde_json::to_string(&value).unwrap();
        assert_eq!(json, "42.5");

        let deserialized: SensorValue = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.as_f64(), Some(42.5));
    }

    #[test]
    fn test_sensor_value_serialization_boolean() {
        let value = SensorValue::Boolean(true);
        let json = serde_json::to_string(&value).unwrap();
        assert_eq!(json, "true");

        let deserialized: SensorValue = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.as_bool(), Some(true));
    }

    #[test]
    fn test_numeric_edge_values() {
        // Test extreme values
        let max_value = SensorValue::Numeric(f64::MAX);
        assert!(max_value.as_f64().is_some());

        let min_value = SensorValue::Numeric(f64::MIN);
        assert!(min_value.as_f64().is_some());

        let zero = SensorValue::Numeric(0.0);
        assert_eq!(zero.as_f64(), Some(0.0));

        let negative = SensorValue::Numeric(-100.5);
        assert_eq!(negative.as_f64(), Some(-100.5));
    }
}

#[cfg(test)]
mod sensor_quality_tests {
    use super::*;

    #[test]
    fn test_quality_as_int() {
        assert_eq!(SensorQuality::Good.as_int(), 0);
        assert_eq!(SensorQuality::Suspect.as_int(), 1);
        assert_eq!(SensorQuality::Bad.as_int(), 2);
    }

    #[test]
    fn test_quality_serialization() {
        let quality = SensorQuality::Good;
        let json = serde_json::to_string(&quality).unwrap();
        let deserialized: SensorQuality = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, SensorQuality::Good);
    }

    #[test]
    fn test_all_quality_levels() {
        let qualities = vec![
            (SensorQuality::Good, 0),
            (SensorQuality::Suspect, 1),
            (SensorQuality::Bad, 2),
        ];

        for (quality, expected_int) in qualities {
            assert_eq!(quality.as_int(), expected_int);
        }
    }
}

#[cfg(test)]
mod sensor_baseline_tests {
    use super::*;

    #[test]
    fn test_default_baseline() {
        let baseline = SensorBaseline::default();
        assert_eq!(baseline.center, 25.0);
        assert_eq!(baseline.min, 0.0);
        assert_eq!(baseline.max, 100.0);
    }

    #[test]
    fn test_custom_baseline() {
        let baseline = SensorBaseline {
            center: 50.0,
            min: 10.0,
            max: 90.0,
        };
        assert_eq!(baseline.center, 50.0);
        assert_eq!(baseline.min, 10.0);
        assert_eq!(baseline.max, 90.0);
    }

    #[test]
    fn test_baseline_serialization() {
        let baseline = SensorBaseline {
            center: 30.0,
            min: 0.0,
            max: 60.0,
        };
        let json = serde_json::to_string(&baseline).unwrap();
        let deserialized: SensorBaseline = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.center, baseline.center);
        assert_eq!(deserialized.min, baseline.min);
        assert_eq!(deserialized.max, baseline.max);
    }
}

#[cfg(test)]
mod sensor_noise_tests {
    use super::*;

    #[test]
    fn test_default_noise() {
        let noise = SensorNoise::default();
        assert_eq!(noise.std_dev, 1.0);
        assert_eq!(noise.random_walk_factor, 0.1);
    }

    #[test]
    fn test_custom_noise() {
        let noise = SensorNoise {
            std_dev: 2.5,
            random_walk_factor: 0.2,
        };
        assert_eq!(noise.std_dev, 2.5);
        assert_eq!(noise.random_walk_factor, 0.2);
    }

    #[test]
    fn test_noise_serialization() {
        let noise = SensorNoise {
            std_dev: 0.5,
            random_walk_factor: 0.05,
        };
        let json = serde_json::to_string(&noise).unwrap();
        let deserialized: SensorNoise = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.std_dev, noise.std_dev);
        assert_eq!(deserialized.random_walk_factor, noise.random_walk_factor);
    }
}

#[cfg(test)]
mod sensor_definition_tests {
    use super::*;

    fn create_test_sensor_definition() -> SensorDefinition {
        SensorDefinition {
            sensor_id: "sensor-001".to_string(),
            name: "Test Temperature Sensor".to_string(),
            sensor_type: SensorType::Temperature,
            unit: None,
            sampling_interval_ms: Some(1000),
            baseline: SensorBaseline::default(),
            noise: SensorNoise::default(),
            site: Some("plant-a".to_string()),
            area: Some("zone-1".to_string()),
        }
    }

    #[test]
    fn test_effective_unit_with_default() {
        let def = create_test_sensor_definition();
        assert_eq!(def.effective_unit(), "C");
    }

    #[test]
    fn test_effective_unit_with_custom() {
        let mut def = create_test_sensor_definition();
        def.unit = Some("°F".to_string());
        assert_eq!(def.effective_unit(), "°F");
    }

    #[test]
    fn test_effective_unit_for_all_types() {
        let types_and_units = vec![
            (SensorType::Temperature, "C"),
            (SensorType::Pressure, "kPa"),
            (SensorType::Vibration, "g"),
            (SensorType::DigitalIo, "bool"),
            (SensorType::Humidity, "%"),
            (SensorType::FlowRate, "L/min"),
        ];

        for (sensor_type, expected_unit) in types_and_units {
            let def = SensorDefinition {
                sensor_id: format!("sensor-{}", sensor_type.as_str()),
                name: format!("Test {}", sensor_type.as_str()),
                sensor_type,
                unit: None,
                sampling_interval_ms: None,
                baseline: SensorBaseline::default(),
                noise: SensorNoise::default(),
                site: None,
                area: None,
            };
            assert_eq!(
                def.effective_unit(),
                expected_unit,
                "Failed for sensor type: {:?}",
                sensor_type
            );
        }
    }

    #[test]
    fn test_sensor_definition_serialization() {
        let def = create_test_sensor_definition();
        let json = serde_json::to_string(&def).unwrap();
        let deserialized: SensorDefinition = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.sensor_id, def.sensor_id);
        assert_eq!(deserialized.name, def.name);
        assert_eq!(deserialized.sensor_type, def.sensor_type);
    }

    #[test]
    fn test_sensor_definition_with_all_fields() {
        let json = r#"{
            "sensor_id": "s-full",
            "name": "Full Sensor",
            "sensor_type": "pressure",
            "unit": "bar",
            "sampling_interval_ms": 500,
            "baseline": {"center": 10.0, "min": 0.0, "max": 20.0},
            "noise": {"std_dev": 0.5, "random_walk_factor": 0.05},
            "site": "site-1",
            "area": "area-1"
        }"#;

        let def: SensorDefinition = serde_json::from_str(json).unwrap();
        assert_eq!(def.sensor_id, "s-full");
        assert_eq!(def.unit, Some("bar".to_string()));
        assert_eq!(def.sampling_interval_ms, Some(500));
        assert_eq!(def.site, Some("site-1".to_string()));
        assert_eq!(def.area, Some("area-1".to_string()));
    }

    #[test]
    fn test_sensor_definition_minimal() {
        let json = r#"{
            "sensor_id": "s-min",
            "name": "Minimal Sensor",
            "sensor_type": "humidity"
        }"#;

        let def: SensorDefinition = serde_json::from_str(json).unwrap();
        assert_eq!(def.sensor_id, "s-min");
        assert_eq!(def.unit, None);
        assert_eq!(def.sampling_interval_ms, None);
        assert_eq!(def.site, None);
    }
}

#[cfg(test)]
mod sensor_state_tests {
    use super::*;

    fn create_test_sensor_state() -> SensorState {
        let definition = SensorDefinition {
            sensor_id: "sensor-001".to_string(),
            name: "Test Sensor".to_string(),
            sensor_type: SensorType::Temperature,
            unit: None,
            sampling_interval_ms: None,
            baseline: SensorBaseline::default(),
            noise: SensorNoise::default(),
            site: None,
            area: None,
        };

        SensorState {
            definition,
            random_walk_offset: 0.0,
            last_value: SensorValue::Numeric(25.0),
            quality: SensorQuality::Good,
            last_update: Utc::now(),
        }
    }

    #[test]
    fn test_sensor_state_initial_values() {
        let state = create_test_sensor_state();
        assert_eq!(state.random_walk_offset, 0.0);
        assert_eq!(state.quality, SensorQuality::Good);
        assert_eq!(state.last_value.as_f64(), Some(25.0));
    }

    #[test]
    fn test_sensor_state_clone() {
        let state = create_test_sensor_state();
        let cloned = state.clone();
        assert_eq!(cloned.definition.sensor_id, state.definition.sensor_id);
        assert_eq!(cloned.random_walk_offset, state.random_walk_offset);
    }
}

#[cfg(test)]
mod sensor_latest_value_tests {
    use super::*;

    fn create_test_latest_value() -> SensorLatestValue {
        SensorLatestValue {
            sensor_id: "sensor-001".to_string(),
            sensor_type: SensorType::Temperature,
            name: "Test Sensor".to_string(),
            value: SensorValue::Numeric(23.5),
            quality: SensorQuality::Good,
            unit: "C".to_string(),
            timestamp: Utc::now(),
            site: Some("plant-a".to_string()),
            area: Some("zone-1".to_string()),
        }
    }

    #[test]
    fn test_latest_value_fields() {
        let latest = create_test_latest_value();
        assert_eq!(latest.sensor_id, "sensor-001");
        assert_eq!(latest.sensor_type, SensorType::Temperature);
        assert_eq!(latest.value.as_f64(), Some(23.5));
        assert_eq!(latest.quality, SensorQuality::Good);
    }

    #[test]
    fn test_latest_value_serialization() {
        let latest = create_test_latest_value();
        let json = serde_json::to_string(&latest).unwrap();
        assert!(json.contains("sensor_id"));
        assert!(json.contains("sensor-001"));
        assert!(json.contains("temperature"));

        let deserialized: SensorLatestValue = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.sensor_id, latest.sensor_id);
    }

    #[test]
    fn test_latest_value_without_optional_fields() {
        let latest = SensorLatestValue {
            sensor_id: "sensor-002".to_string(),
            sensor_type: SensorType::Pressure,
            name: "Pressure Sensor".to_string(),
            value: SensorValue::Numeric(101.3),
            quality: SensorQuality::Suspect,
            unit: "kPa".to_string(),
            timestamp: Utc::now(),
            site: None,
            area: None,
        };

        let json = serde_json::to_string(&latest).unwrap();
        // Optional fields with None should not appear in serialized JSON
        assert!(!json.contains("site"));
        assert!(!json.contains("area"));
    }

    #[test]
    fn test_latest_value_digital_sensor() {
        let latest = SensorLatestValue {
            sensor_id: "dio-001".to_string(),
            sensor_type: SensorType::DigitalIo,
            name: "Digital IO".to_string(),
            value: SensorValue::Boolean(true),
            quality: SensorQuality::Good,
            unit: "bool".to_string(),
            timestamp: Utc::now(),
            site: None,
            area: None,
        };

        assert_eq!(latest.value.as_bool(), Some(true));
        assert_eq!(latest.value.as_f64(), None);
    }
}
