//! Tests for scenario models and scenario management

use crate::models::{
    DriftParams, DropoutParams, RunningScenario, RunningScenarioInfo, ScenarioDefinition,
    ScenarioTarget, ScenarioType, SensorType, SpikeParams,
    StartScenarioRequest, StuckAtParams, ToggleStormParams,
};
use std::collections::HashSet;

#[cfg(test)]
mod scenario_type_tests {
    use super::*;

    #[test]
    fn test_scenario_type_as_str() {
        assert_eq!(ScenarioType::Spike.as_str(), "spike");
        assert_eq!(ScenarioType::Drift.as_str(), "drift");
        assert_eq!(ScenarioType::StuckAt.as_str(), "stuck_at");
        assert_eq!(ScenarioType::Dropout.as_str(), "dropout");
        assert_eq!(ScenarioType::DigitalToggleStorm.as_str(), "digital_toggle_storm");
    }

    #[test]
    fn test_scenario_type_serialization() {
        let spike = ScenarioType::Spike;
        let json = serde_json::to_string(&spike).unwrap();
        assert_eq!(json, "\"spike\"");

        let deserialized: ScenarioType = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, ScenarioType::Spike);
    }

    #[test]
    fn test_all_scenario_types_serialization_roundtrip() {
        let types = vec![
            ScenarioType::Spike,
            ScenarioType::Drift,
            ScenarioType::StuckAt,
            ScenarioType::Dropout,
            ScenarioType::DigitalToggleStorm,
        ];

        for scenario_type in types {
            let json = serde_json::to_string(&scenario_type).unwrap();
            let deserialized: ScenarioType = serde_json::from_str(&json).unwrap();
            assert_eq!(deserialized, scenario_type);
        }
    }

    #[test]
    fn test_scenario_type_equality() {
        assert_eq!(ScenarioType::Spike, ScenarioType::Spike);
        assert_ne!(ScenarioType::Spike, ScenarioType::Drift);
    }

    #[test]
    fn test_scenario_type_hash() {
        let mut set = HashSet::new();
        set.insert(ScenarioType::Spike);
        set.insert(ScenarioType::Drift);
        set.insert(ScenarioType::Spike); // Duplicate

        assert_eq!(set.len(), 2); // Should only contain 2 unique types
    }
}

#[cfg(test)]
mod scenario_target_tests {
    use super::*;

    fn create_test_sensors() -> Vec<(String, SensorType)> {
        vec![
            ("temp-001".to_string(), SensorType::Temperature),
            ("temp-002".to_string(), SensorType::Temperature),
            ("pressure-001".to_string(), SensorType::Pressure),
            ("dio-001".to_string(), SensorType::DigitalIo),
            ("humidity-001".to_string(), SensorType::Humidity),
        ]
    }

    #[test]
    fn test_target_by_sensor_ids() {
        let sensors = create_test_sensors();
        let target = ScenarioTarget::BySensorIds {
            sensor_ids: vec!["temp-001".to_string(), "pressure-001".to_string()],
        };

        let resolved = target.resolve_targets(&sensors);
        assert_eq!(resolved.len(), 2);
        assert!(resolved.contains("temp-001"));
        assert!(resolved.contains("pressure-001"));
        assert!(!resolved.contains("temp-002"));
    }

    #[test]
    fn test_target_by_sensor_type() {
        let sensors = create_test_sensors();
        let target = ScenarioTarget::BySensorType {
            sensor_type: SensorType::Temperature,
        };

        let resolved = target.resolve_targets(&sensors);
        assert_eq!(resolved.len(), 2);
        assert!(resolved.contains("temp-001"));
        assert!(resolved.contains("temp-002"));
        assert!(!resolved.contains("pressure-001"));
    }

    #[test]
    fn test_target_all() {
        let sensors = create_test_sensors();
        let target = ScenarioTarget::All;

        let resolved = target.resolve_targets(&sensors);
        assert_eq!(resolved.len(), 5);
        for (id, _) in &sensors {
            assert!(resolved.contains(id));
        }
    }

    #[test]
    fn test_target_empty_sensor_list() {
        let sensors: Vec<(String, SensorType)> = vec![];
        let target = ScenarioTarget::All;

        let resolved = target.resolve_targets(&sensors);
        assert!(resolved.is_empty());
    }

    #[test]
    fn test_target_nonexistent_sensor_ids() {
        let sensors = create_test_sensors();
        let target = ScenarioTarget::BySensorIds {
            sensor_ids: vec!["nonexistent".to_string()],
        };

        let resolved = target.resolve_targets(&sensors);
        assert_eq!(resolved.len(), 1);
        assert!(resolved.contains("nonexistent")); // Target returns the requested IDs regardless of existence
    }

    #[test]
    fn test_target_by_sensor_type_no_matches() {
        let sensors = create_test_sensors();
        let target = ScenarioTarget::BySensorType {
            sensor_type: SensorType::FlowRate, // No flow rate sensors in test data
        };

        let resolved = target.resolve_targets(&sensors);
        assert!(resolved.is_empty());
    }

    #[test]
    fn test_target_serialization() {
        let target = ScenarioTarget::BySensorIds {
            sensor_ids: vec!["s1".to_string(), "s2".to_string()],
        };
        let json = serde_json::to_string(&target).unwrap();
        assert!(json.contains("by_sensor_ids"));
        assert!(json.contains("s1"));

        let deserialized: ScenarioTarget = serde_json::from_str(&json).unwrap();
        if let ScenarioTarget::BySensorIds { sensor_ids } = deserialized {
            assert_eq!(sensor_ids.len(), 2);
        } else {
            panic!("Expected BySensorIds");
        }
    }

    #[test]
    fn test_target_all_serialization() {
        let target = ScenarioTarget::All;
        let json = serde_json::to_string(&target).unwrap();
        assert!(json.contains("all"));
    }
}

#[cfg(test)]
mod scenario_params_tests {
    use super::*;

    #[test]
    fn test_spike_params() {
        let params = SpikeParams { delta: 25.0 };
        let json = serde_json::to_string(&params).unwrap();
        assert!(json.contains("delta"));
        assert!(json.contains("25"));

        let deserialized: SpikeParams = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.delta, 25.0);
    }

    #[test]
    fn test_spike_params_negative() {
        let params = SpikeParams { delta: -15.0 };
        assert_eq!(params.delta, -15.0);
    }

    #[test]
    fn test_drift_params() {
        let params = DriftParams {
            rate_per_second: 0.5,
            max_drift: Some(10.0),
        };
        let json = serde_json::to_string(&params).unwrap();
        assert!(json.contains("rate_per_second"));
        assert!(json.contains("0.5"));

        let deserialized: DriftParams = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.rate_per_second, 0.5);
        assert_eq!(deserialized.max_drift, Some(10.0));
    }

    #[test]
    fn test_drift_params_without_max() {
        let json = r#"{"rate_per_second": 1.0}"#;
        let params: DriftParams = serde_json::from_str(json).unwrap();
        assert_eq!(params.rate_per_second, 1.0);
        assert_eq!(params.max_drift, None);
    }

    #[test]
    fn test_stuck_at_params() {
        let params = StuckAtParams { value: Some(42.0) };
        let json = serde_json::to_string(&params).unwrap();
        assert!(json.contains("42"));

        let deserialized: StuckAtParams = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.value, Some(42.0));
    }

    #[test]
    fn test_stuck_at_params_without_value() {
        let json = r#"{}"#;
        let params: StuckAtParams = serde_json::from_str(json).unwrap();
        assert_eq!(params.value, None);
    }

    #[test]
    fn test_dropout_params_default() {
        let json = r#"{}"#;
        let params: DropoutParams = serde_json::from_str(json).unwrap();
        assert_eq!(params.probability, 1.0); // Default is 100% dropout
    }

    #[test]
    fn test_dropout_params_custom() {
        let params = DropoutParams { probability: 0.5 };
        assert_eq!(params.probability, 0.5);
    }

    #[test]
    fn test_toggle_storm_params_default() {
        let json = r#"{}"#;
        let params: ToggleStormParams = serde_json::from_str(json).unwrap();
        assert_eq!(params.frequency_multiplier, 10.0); // Default
    }

    #[test]
    fn test_toggle_storm_params_custom() {
        let params = ToggleStormParams {
            frequency_multiplier: 50.0,
        };
        assert_eq!(params.frequency_multiplier, 50.0);
    }
}

#[cfg(test)]
mod start_scenario_request_tests {
    use super::*;

    #[test]
    fn test_start_scenario_request_with_duration() {
        let request = StartScenarioRequest {
            scenario_type: ScenarioType::Spike,
            targets: ScenarioTarget::All,
            params: serde_json::json!({"delta": 10.0}),
            duration_ms: Some(5000),
        };

        assert_eq!(request.scenario_type, ScenarioType::Spike);
        assert_eq!(request.duration_ms, Some(5000));
    }

    #[test]
    fn test_start_scenario_request_without_duration() {
        let request = StartScenarioRequest {
            scenario_type: ScenarioType::Drift,
            targets: ScenarioTarget::BySensorType {
                sensor_type: SensorType::Temperature,
            },
            params: serde_json::json!({"rate_per_second": 0.5}),
            duration_ms: None,
        };

        assert_eq!(request.duration_ms, None);
    }

    #[test]
    fn test_start_scenario_request_serialization() {
        let json = r#"{
            "scenario_type": "spike",
            "targets": {"type": "all"},
            "params": {"delta": 25.0}
        }"#;

        let request: StartScenarioRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.scenario_type, ScenarioType::Spike);
        assert_eq!(request.duration_ms, None);
    }

    #[test]
    fn test_start_scenario_request_with_sensor_ids() {
        let json = r#"{
            "scenario_type": "dropout",
            "targets": {"type": "by_sensor_ids", "sensor_ids": ["s1", "s2"]},
            "params": {"probability": 1.0},
            "duration_ms": 10000
        }"#;

        let request: StartScenarioRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.scenario_type, ScenarioType::Dropout);
        assert_eq!(request.duration_ms, Some(10000));
    }
}

#[cfg(test)]
mod scenario_definition_tests {
    use super::*;

    #[test]
    fn test_scenario_definition_creation() {
        let def = ScenarioDefinition {
            scenario_id: "spike".to_string(),
            name: "Spike".to_string(),
            description: "Sudden increase/decrease".to_string(),
            scenario_type: ScenarioType::Spike,
            default_params: serde_json::json!({"delta": 25.0}),
        };

        assert_eq!(def.scenario_id, "spike");
        assert_eq!(def.scenario_type, ScenarioType::Spike);
    }

    #[test]
    fn test_scenario_definition_serialization() {
        let def = ScenarioDefinition {
            scenario_id: "drift".to_string(),
            name: "Drift".to_string(),
            description: "Gradual change".to_string(),
            scenario_type: ScenarioType::Drift,
            default_params: serde_json::json!({"rate_per_second": 0.5}),
        };

        let json = serde_json::to_string(&def).unwrap();
        assert!(json.contains("drift"));
        assert!(json.contains("rate_per_second"));

        let deserialized: ScenarioDefinition = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.scenario_id, "drift");
    }
}

#[cfg(test)]
mod running_scenario_tests {
    use super::*;
    use chrono::{Duration, Utc};

    fn create_test_running_scenario() -> RunningScenario {
        let now = Utc::now();
        let mut affected_sensors = HashSet::new();
        affected_sensors.insert("sensor-001".to_string());
        affected_sensors.insert("sensor-002".to_string());

        RunningScenario {
            instance_id: "instance-123".to_string(),
            scenario_type: ScenarioType::Spike,
            targets: ScenarioTarget::All,
            params: serde_json::json!({"delta": 25.0}),
            started_at: now,
            ends_at: Some(now + Duration::seconds(60)),
            affected_sensors,
            accumulated_drift: 0.0,
        }
    }

    #[test]
    fn test_running_scenario_fields() {
        let scenario = create_test_running_scenario();
        assert_eq!(scenario.instance_id, "instance-123");
        assert_eq!(scenario.scenario_type, ScenarioType::Spike);
        assert_eq!(scenario.affected_sensors.len(), 2);
        assert!(scenario.ends_at.is_some());
    }

    #[test]
    fn test_running_scenario_without_end_time() {
        let now = Utc::now();
        let scenario = RunningScenario {
            instance_id: "instance-456".to_string(),
            scenario_type: ScenarioType::Drift,
            targets: ScenarioTarget::All,
            params: serde_json::json!({"rate_per_second": 1.0}),
            started_at: now,
            ends_at: None, // Runs indefinitely
            affected_sensors: HashSet::new(),
            accumulated_drift: 5.5,
        };

        assert_eq!(scenario.ends_at, None);
        assert_eq!(scenario.accumulated_drift, 5.5);
    }

    #[test]
    fn test_running_scenario_info_conversion() {
        let scenario = create_test_running_scenario();
        let info = RunningScenarioInfo {
            instance_id: scenario.instance_id.clone(),
            scenario_type: scenario.scenario_type,
            started_at: scenario.started_at,
            ends_at: scenario.ends_at,
            affected_sensor_count: scenario.affected_sensors.len(),
        };

        assert_eq!(info.instance_id, "instance-123");
        assert_eq!(info.affected_sensor_count, 2);
    }

    #[test]
    fn test_running_scenario_info_serialization() {
        let now = Utc::now();
        let info = RunningScenarioInfo {
            instance_id: "test-instance".to_string(),
            scenario_type: ScenarioType::Dropout,
            started_at: now,
            ends_at: None,
            affected_sensor_count: 5,
        };

        let json = serde_json::to_string(&info).unwrap();
        assert!(json.contains("test-instance"));
        assert!(json.contains("dropout"));
        assert!(json.contains("5"));
    }
}

#[cfg(test)]
mod scenario_edge_cases {
    use super::*;

    #[test]
    fn test_empty_sensor_ids_target() {
        let target = ScenarioTarget::BySensorIds {
            sensor_ids: vec![],
        };
        let sensors = vec![("s1".to_string(), SensorType::Temperature)];

        let resolved = target.resolve_targets(&sensors);
        assert!(resolved.is_empty());
    }

    #[test]
    fn test_large_spike_delta() {
        let params = SpikeParams { delta: f64::MAX };
        let json = serde_json::to_string(&params).unwrap();
        // Should serialize without error
        assert!(json.contains("delta"));
    }

    #[test]
    fn test_zero_drift_rate() {
        let params = DriftParams {
            rate_per_second: 0.0,
            max_drift: None,
        };
        assert_eq!(params.rate_per_second, 0.0);
    }

    #[test]
    fn test_dropout_probability_bounds() {
        // Zero probability
        let params_zero = DropoutParams { probability: 0.0 };
        assert_eq!(params_zero.probability, 0.0);

        // Full probability
        let params_full = DropoutParams { probability: 1.0 };
        assert_eq!(params_full.probability, 1.0);

        // Out of bounds (should still deserialize, validation elsewhere)
        let params_over = DropoutParams { probability: 1.5 };
        assert_eq!(params_over.probability, 1.5);
    }
}
