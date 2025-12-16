//! Tests for simulation services and the simulation engine

use crate::models::{
    SensorBaseline, SensorDefinition, SensorNoise, SensorQuality, SensorType,
};
use crate::services::{get_scenario_definitions, ScenarioError, SimulationError, SimulationStatus};

#[cfg(test)]
mod simulation_error_tests {
    use super::*;

    #[test]
    fn test_already_running_error() {
        let error = SimulationError::AlreadyRunning;
        assert_eq!(error.to_string(), "Simulation is already running");
    }

    #[test]
    fn test_not_running_error() {
        let error = SimulationError::NotRunning;
        assert_eq!(error.to_string(), "Simulation is not running");
    }

    #[test]
    fn test_internal_error() {
        let error = SimulationError::Internal("Database connection failed".to_string());
        assert_eq!(error.to_string(), "Internal error: Database connection failed");
    }
}

#[cfg(test)]
mod simulation_status_tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_simulation_status_running() {
        let status = SimulationStatus {
            running: true,
            state: "Running".to_string(),
            tick_ms: 1000,
            started_at: Some(Utc::now()),
            tick_count: 100,
            sensor_count: 10,
            active_scenario_count: 2,
        };

        assert!(status.running);
        assert_eq!(status.state, "Running");
        assert_eq!(status.tick_ms, 1000);
        assert!(status.started_at.is_some());
        assert_eq!(status.tick_count, 100);
        assert_eq!(status.sensor_count, 10);
        assert_eq!(status.active_scenario_count, 2);
    }

    #[test]
    fn test_simulation_status_stopped() {
        let status = SimulationStatus {
            running: false,
            state: "Stopped".to_string(),
            tick_ms: 500,
            started_at: None,
            tick_count: 0,
            sensor_count: 5,
            active_scenario_count: 0,
        };

        assert!(!status.running);
        assert_eq!(status.state, "Stopped");
        assert!(status.started_at.is_none());
        assert_eq!(status.tick_count, 0);
    }

    #[test]
    fn test_simulation_status_serialization() {
        let status = SimulationStatus {
            running: true,
            state: "Running".to_string(),
            tick_ms: 1000,
            started_at: Some(chrono::DateTime::parse_from_rfc3339("2025-01-01T00:00:00Z")
                .unwrap()
                .into()),
            tick_count: 50,
            sensor_count: 20,
            active_scenario_count: 1,
        };

        let json = serde_json::to_string(&status).unwrap();
        assert!(json.contains("running"));
        assert!(json.contains("true"));
        assert!(json.contains("tick_ms"));
        assert!(json.contains("1000"));

        let deserialized: SimulationStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.running, status.running);
        assert_eq!(deserialized.tick_ms, status.tick_ms);
    }

    #[test]
    fn test_simulation_status_without_start_time() {
        let status = SimulationStatus {
            running: false,
            state: "Stopped".to_string(),
            tick_ms: 1000,
            started_at: None,
            tick_count: 0,
            sensor_count: 10,
            active_scenario_count: 0,
        };

        let json = serde_json::to_string(&status).unwrap();
        // started_at should be skipped when None
        assert!(!json.contains("started_at"));
    }
}

#[cfg(test)]
mod scenario_error_tests {
    use super::*;

    #[test]
    fn test_scenario_not_found_error() {
        let error = ScenarioError::NotFound("scenario-123".to_string());
        assert_eq!(error.to_string(), "Scenario not found: scenario-123");
    }

    #[test]
    fn test_no_targets_matched_error() {
        let error = ScenarioError::NoTargetsMatched;
        assert_eq!(error.to_string(), "No targets matched the scenario criteria");
    }

    #[test]
    fn test_invalid_params_error() {
        let error = ScenarioError::InvalidParams("Missing required field: delta".to_string());
        assert_eq!(error.to_string(), "Invalid scenario parameters: Missing required field: delta");
    }
}

#[cfg(test)]
mod scenario_definitions_tests {
    use super::*;
    use crate::models::ScenarioType;

    #[test]
    fn test_get_all_scenario_definitions() {
        let definitions = get_scenario_definitions();
        assert!(!definitions.is_empty());
        assert!(definitions.len() >= 5); // At least 5 scenario types
    }

    #[test]
    fn test_spike_scenario_definition() {
        let definitions = get_scenario_definitions();
        let spike = definitions.iter().find(|d| d.scenario_type == ScenarioType::Spike);
        assert!(spike.is_some());
        
        let spike = spike.unwrap();
        assert_eq!(spike.scenario_id, "spike");
        assert_eq!(spike.name, "Spike");
        assert!(spike.description.contains("increase") || spike.description.contains("decrease"));
        
        // Check default params
        let default_delta = spike.default_params.get("delta");
        assert!(default_delta.is_some());
    }

    #[test]
    fn test_drift_scenario_definition() {
        let definitions = get_scenario_definitions();
        let drift = definitions.iter().find(|d| d.scenario_type == ScenarioType::Drift);
        assert!(drift.is_some());
        
        let drift = drift.unwrap();
        assert_eq!(drift.scenario_id, "drift");
        assert_eq!(drift.name, "Drift");
        
        // Check default params
        let rate = drift.default_params.get("rate_per_second");
        assert!(rate.is_some());
    }

    #[test]
    fn test_stuck_at_scenario_definition() {
        let definitions = get_scenario_definitions();
        let stuck = definitions.iter().find(|d| d.scenario_type == ScenarioType::StuckAt);
        assert!(stuck.is_some());
        
        let stuck = stuck.unwrap();
        assert_eq!(stuck.scenario_id, "stuck_at");
    }

    #[test]
    fn test_dropout_scenario_definition() {
        let definitions = get_scenario_definitions();
        let dropout = definitions.iter().find(|d| d.scenario_type == ScenarioType::Dropout);
        assert!(dropout.is_some());
        
        let dropout = dropout.unwrap();
        assert_eq!(dropout.scenario_id, "dropout");
        
        // Check default probability
        let probability = dropout.default_params.get("probability");
        assert!(probability.is_some());
    }

    #[test]
    fn test_toggle_storm_scenario_definition() {
        let definitions = get_scenario_definitions();
        let toggle = definitions.iter().find(|d| d.scenario_type == ScenarioType::DigitalToggleStorm);
        assert!(toggle.is_some());
        
        let toggle = toggle.unwrap();
        assert_eq!(toggle.scenario_id, "digital_toggle_storm");
    }

    #[test]
    fn test_all_scenarios_have_required_fields() {
        let definitions = get_scenario_definitions();
        
        for def in definitions {
            assert!(!def.scenario_id.is_empty(), "scenario_id should not be empty");
            assert!(!def.name.is_empty(), "name should not be empty");
            assert!(!def.description.is_empty(), "description should not be empty");
            // default_params should be a valid JSON object
            assert!(def.default_params.is_object(), "default_params should be an object");
        }
    }

    #[test]
    fn test_scenario_ids_are_unique() {
        let definitions = get_scenario_definitions();
        let mut ids: Vec<&str> = definitions.iter().map(|d| d.scenario_id.as_str()).collect();
        let original_len = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), original_len, "Scenario IDs should be unique");
    }
}

#[cfg(test)]
mod sensor_definition_helpers {
    use super::*;

    pub fn create_temperature_sensor(id: &str) -> SensorDefinition {
        SensorDefinition {
            sensor_id: id.to_string(),
            name: format!("Temperature Sensor {}", id),
            sensor_type: SensorType::Temperature,
            unit: None,
            sampling_interval_ms: Some(1000),
            baseline: SensorBaseline {
                center: 25.0,
                min: 0.0,
                max: 100.0,
            },
            noise: SensorNoise {
                std_dev: 0.5,
                random_walk_factor: 0.1,
            },
            site: None,
            area: None,
        }
    }

    pub fn create_digital_sensor(id: &str) -> SensorDefinition {
        SensorDefinition {
            sensor_id: id.to_string(),
            name: format!("Digital IO {}", id),
            sensor_type: SensorType::DigitalIo,
            unit: None,
            sampling_interval_ms: Some(500),
            baseline: SensorBaseline {
                center: 0.0,
                min: 0.0,
                max: 1.0,
            },
            noise: SensorNoise::default(),
            site: None,
            area: None,
        }
    }

    #[test]
    fn test_create_temperature_sensor() {
        let sensor = create_temperature_sensor("temp-001");
        assert_eq!(sensor.sensor_id, "temp-001");
        assert_eq!(sensor.sensor_type, SensorType::Temperature);
        assert_eq!(sensor.effective_unit(), "C");
    }

    #[test]
    fn test_create_digital_sensor() {
        let sensor = create_digital_sensor("dio-001");
        assert_eq!(sensor.sensor_id, "dio-001");
        assert_eq!(sensor.sensor_type, SensorType::DigitalIo);
        assert_eq!(sensor.effective_unit(), "bool");
    }
}

#[cfg(test)]
mod value_generation_tests {
    use super::*;
    use rand::prelude::*;
    use rand::rngs::StdRng;

    #[test]
    fn test_numeric_value_within_bounds() {
        let sensor = sensor_definition_helpers::create_temperature_sensor("test");
        let baseline = &sensor.baseline;
        
        // Generate multiple values and verify they're within bounds
        let mut rng = StdRng::seed_from_u64(42);
        
        for _ in 0..100 {
            let value: f64 = baseline.center + rng.gen_range(-5.0..5.0);
            let clamped = value.clamp(baseline.min, baseline.max);
            assert!(clamped >= baseline.min);
            assert!(clamped <= baseline.max);
        }
    }

    #[test]
    fn test_boolean_value_generation() {
        let mut rng = StdRng::seed_from_u64(42);
        let mut true_count = 0;
        let mut false_count = 0;
        
        for _ in 0..1000 {
            let value = rng.gen_bool(0.5);
            if value {
                true_count += 1;
            } else {
                false_count += 1;
            }
        }
        
        // Should have roughly equal distribution with some tolerance
        assert!(true_count > 400);
        assert!(false_count > 400);
    }
}

#[cfg(test)]
mod scenario_effect_tests {
    use super::*;
    use crate::services::simulation::ScenarioEffect;

    #[test]
    fn test_default_scenario_effect() {
        let effect = ScenarioEffect::default();
        assert_eq!(effect.spike_delta, 0.0);
        assert_eq!(effect.drift_value, 0.0);
        assert!(effect.stuck_at.is_none());
        assert!(!effect.dropout);
        assert!(!effect.toggle_storm);
        assert!(effect.quality_override.is_none());
    }

    #[test]
    fn test_spike_effect() {
        let mut effect = ScenarioEffect::default();
        effect.spike_delta = 25.0;
        effect.quality_override = Some(SensorQuality::Suspect);
        
        assert_eq!(effect.spike_delta, 25.0);
        assert_eq!(effect.quality_override, Some(SensorQuality::Suspect));
    }

    #[test]
    fn test_drift_effect() {
        let mut effect = ScenarioEffect::default();
        effect.drift_value = 5.5;
        effect.quality_override = Some(SensorQuality::Suspect);
        
        assert_eq!(effect.drift_value, 5.5);
    }

    #[test]
    fn test_stuck_at_effect() {
        let mut effect = ScenarioEffect::default();
        effect.stuck_at = Some(42.0);
        effect.quality_override = Some(SensorQuality::Bad);
        
        assert_eq!(effect.stuck_at, Some(42.0));
        assert_eq!(effect.quality_override, Some(SensorQuality::Bad));
    }

    #[test]
    fn test_dropout_effect() {
        let mut effect = ScenarioEffect::default();
        effect.dropout = true;
        effect.quality_override = Some(SensorQuality::Bad);
        
        assert!(effect.dropout);
    }

    #[test]
    fn test_toggle_storm_effect() {
        let mut effect = ScenarioEffect::default();
        effect.toggle_storm = true;
        effect.quality_override = Some(SensorQuality::Suspect);
        
        assert!(effect.toggle_storm);
    }

    #[test]
    fn test_combined_effects() {
        let mut effect = ScenarioEffect::default();
        effect.spike_delta = 10.0;
        effect.drift_value = 5.0;
        // Both spike and drift can apply together
        
        let base_value = 25.0;
        let modified_value = base_value + effect.spike_delta + effect.drift_value;
        assert_eq!(modified_value, 40.0);
    }

    #[test]
    fn test_negative_spike() {
        let mut effect = ScenarioEffect::default();
        effect.spike_delta = -15.0;
        
        let base_value = 25.0;
        let modified_value = base_value + effect.spike_delta;
        assert_eq!(modified_value, 10.0);
    }

    #[test]
    fn test_negative_drift() {
        let mut effect = ScenarioEffect::default();
        effect.drift_value = -3.5;
        
        let base_value = 25.0;
        let modified_value = base_value + effect.drift_value;
        assert_eq!(modified_value, 21.5);
    }
}

#[cfg(test)]
mod tick_calculation_tests {
    #[test]
    fn test_tick_interval_conversions() {
        // 1000ms = 1 second
        let tick_ms: u64 = 1000;
        let ticks_per_second = 1000 / tick_ms;
        assert_eq!(ticks_per_second, 1);

        // 500ms = 2 ticks per second
        let tick_ms: u64 = 500;
        let ticks_per_second = 1000 / tick_ms;
        assert_eq!(ticks_per_second, 2);

        // 100ms = 10 ticks per second
        let tick_ms: u64 = 100;
        let ticks_per_second = 1000 / tick_ms;
        assert_eq!(ticks_per_second, 10);
    }

    #[test]
    fn test_drift_rate_calculation() {
        let rate_per_second: f64 = 0.5;
        let elapsed_secs: f64 = 10.0;
        let expected_drift = rate_per_second * elapsed_secs;
        assert_eq!(expected_drift, 5.0);
    }

    #[test]
    fn test_drift_with_max_cap() {
        let rate_per_second: f64 = 1.0;
        let elapsed_secs: f64 = 100.0;
        let max_drift: f64 = 10.0;
        
        let drift = rate_per_second * elapsed_secs;
        let capped_drift = if drift.abs() > max_drift {
            drift.signum() * max_drift
        } else {
            drift
        };
        
        assert_eq!(capped_drift, 10.0);
    }

    #[test]
    fn test_negative_drift_with_max_cap() {
        let rate_per_second: f64 = -1.0;
        let elapsed_secs: f64 = 100.0;
        let max_drift: f64 = 10.0;
        
        let drift = rate_per_second * elapsed_secs;
        let capped_drift = if drift.abs() > max_drift {
            drift.signum() * max_drift
        } else {
            drift
        };
        
        assert_eq!(capped_drift, -10.0);
    }
}
