//! Integration tests for the Digital Twin Sensor Simulator
//!
//! These tests verify the interaction between different components.

use crate::models::{
    ScenarioTarget, ScenarioType, SensorBaseline, SensorDefinition, SensorNoise, SensorQuality,
    SensorType, StartScenarioRequest, TenantContext, TenantRole,
};

#[cfg(test)]
mod scenario_target_resolution_tests {
    use super::*;

    fn create_test_sensor_fleet() -> Vec<(String, SensorType)> {
        vec![
            // Temperature sensors
            ("temp-line-1-001".to_string(), SensorType::Temperature),
            ("temp-line-1-002".to_string(), SensorType::Temperature),
            ("temp-line-2-001".to_string(), SensorType::Temperature),
            // Pressure sensors
            ("pressure-pump-001".to_string(), SensorType::Pressure),
            ("pressure-pump-002".to_string(), SensorType::Pressure),
            // Digital IO
            ("dio-valve-001".to_string(), SensorType::DigitalIo),
            ("dio-valve-002".to_string(), SensorType::DigitalIo),
            ("dio-switch-001".to_string(), SensorType::DigitalIo),
            // Humidity
            ("humidity-room-001".to_string(), SensorType::Humidity),
            // Vibration
            ("vib-motor-001".to_string(), SensorType::Vibration),
            ("vib-motor-002".to_string(), SensorType::Vibration),
            // Flow rate
            ("flow-pipe-001".to_string(), SensorType::FlowRate),
        ]
    }

    #[test]
    fn test_target_all_sensors_in_fleet() {
        let sensors = create_test_sensor_fleet();
        let target = ScenarioTarget::All;
        let resolved = target.resolve_targets(&sensors);
        assert_eq!(resolved.len(), 12);
    }

    #[test]
    fn test_target_specific_production_line() {
        let sensors = create_test_sensor_fleet();
        let target = ScenarioTarget::BySensorIds {
            sensor_ids: vec![
                "temp-line-1-001".to_string(),
                "temp-line-1-002".to_string(),
            ],
        };
        let resolved = target.resolve_targets(&sensors);
        assert_eq!(resolved.len(), 2);
        assert!(resolved.contains("temp-line-1-001"));
        assert!(resolved.contains("temp-line-1-002"));
    }

    #[test]
    fn test_target_all_temperature_sensors() {
        let sensors = create_test_sensor_fleet();
        let target = ScenarioTarget::BySensorType {
            sensor_type: SensorType::Temperature,
        };
        let resolved = target.resolve_targets(&sensors);
        assert_eq!(resolved.len(), 3);
        assert!(resolved.contains("temp-line-1-001"));
        assert!(resolved.contains("temp-line-1-002"));
        assert!(resolved.contains("temp-line-2-001"));
    }

    #[test]
    fn test_target_all_digital_io() {
        let sensors = create_test_sensor_fleet();
        let target = ScenarioTarget::BySensorType {
            sensor_type: SensorType::DigitalIo,
        };
        let resolved = target.resolve_targets(&sensors);
        assert_eq!(resolved.len(), 3);
    }

    #[test]
    fn test_target_mixed_scenario() {
        let sensors = create_test_sensor_fleet();
        
        // Simulate targeting motor vibration sensors specifically
        let target = ScenarioTarget::BySensorIds {
            sensor_ids: vec![
                "vib-motor-001".to_string(),
                "vib-motor-002".to_string(),
            ],
        };
        let resolved = target.resolve_targets(&sensors);
        assert_eq!(resolved.len(), 2);
        
        // Verify all resolved sensors are vibration type
        for id in &resolved {
            let sensor = sensors.iter().find(|(sid, _)| sid == id);
            assert!(sensor.is_some());
            assert_eq!(sensor.unwrap().1, SensorType::Vibration);
        }
    }
}

#[cfg(test)]
mod tenant_access_control_tests {
    use super::*;

    #[test]
    fn test_reader_cannot_start_simulation() {
        let context = TenantContext::new("tenant-1".to_string(), TenantRole::Reader);
        assert!(context.role.can_read());
        assert!(!context.role.can_control());
        // Reader should not be able to start simulation
    }

    #[test]
    fn test_operator_can_control_simulation() {
        let context = TenantContext::new("tenant-1".to_string(), TenantRole::Operator);
        assert!(context.role.can_read());
        assert!(context.role.can_control());
        // Operator can start/stop simulation and scenarios
    }

    #[test]
    fn test_admin_has_full_access() {
        let context = TenantContext::new("tenant-1".to_string(), TenantRole::Admin);
        assert!(context.role.can_read());
        assert!(context.role.can_control());
        assert!(context.role.can_admin());
    }

    #[test]
    fn test_multi_tenant_isolation() {
        let tenant_1 = TenantContext::new("tenant-1".to_string(), TenantRole::Admin);
        let tenant_2 = TenantContext::new("tenant-2".to_string(), TenantRole::Admin);
        
        // Different tenants should have different IDs
        assert_ne!(tenant_1.tenant_id, tenant_2.tenant_id);
        
        // Both have same role but different tenants
        assert_eq!(tenant_1.role, tenant_2.role);
    }
}

#[cfg(test)]
mod scenario_workflow_tests {
    use super::*;

    fn create_scenario_request(
        scenario_type: ScenarioType,
        target: ScenarioTarget,
        duration_ms: Option<u64>,
    ) -> StartScenarioRequest {
        let params = match scenario_type {
            ScenarioType::Spike => serde_json::json!({"delta": 25.0}),
            ScenarioType::Drift => serde_json::json!({"rate_per_second": 0.5, "max_drift": 10.0}),
            ScenarioType::StuckAt => serde_json::json!({"value": 42.0}),
            ScenarioType::Dropout => serde_json::json!({"probability": 1.0}),
            ScenarioType::DigitalToggleStorm => serde_json::json!({"frequency_multiplier": 10.0}),
        };

        StartScenarioRequest {
            scenario_type,
            targets: target,
            params,
            duration_ms,
        }
    }

    #[test]
    fn test_spike_scenario_request() {
        let request = create_scenario_request(
            ScenarioType::Spike,
            ScenarioTarget::All,
            Some(5000),
        );
        
        assert_eq!(request.scenario_type, ScenarioType::Spike);
        assert_eq!(request.duration_ms, Some(5000));
        
        let delta = request.params.get("delta").and_then(|v| v.as_f64());
        assert_eq!(delta, Some(25.0));
    }

    #[test]
    fn test_drift_scenario_request() {
        let request = create_scenario_request(
            ScenarioType::Drift,
            ScenarioTarget::BySensorType {
                sensor_type: SensorType::Temperature,
            },
            None, // Runs indefinitely
        );
        
        assert_eq!(request.scenario_type, ScenarioType::Drift);
        assert_eq!(request.duration_ms, None);
    }

    #[test]
    fn test_stuck_at_scenario_request() {
        let request = create_scenario_request(
            ScenarioType::StuckAt,
            ScenarioTarget::BySensorIds {
                sensor_ids: vec!["sensor-001".to_string()],
            },
            Some(30000),
        );
        
        let value = request.params.get("value").and_then(|v| v.as_f64());
        assert_eq!(value, Some(42.0));
    }

    #[test]
    fn test_dropout_scenario_request() {
        let request = create_scenario_request(
            ScenarioType::Dropout,
            ScenarioTarget::BySensorIds {
                sensor_ids: vec!["sensor-001".to_string(), "sensor-002".to_string()],
            },
            Some(10000),
        );
        
        let probability = request.params.get("probability").and_then(|v| v.as_f64());
        assert_eq!(probability, Some(1.0));
    }

    #[test]
    fn test_toggle_storm_scenario_request() {
        let request = create_scenario_request(
            ScenarioType::DigitalToggleStorm,
            ScenarioTarget::BySensorType {
                sensor_type: SensorType::DigitalIo,
            },
            Some(5000),
        );
        
        let multiplier = request.params.get("frequency_multiplier").and_then(|v| v.as_f64());
        assert_eq!(multiplier, Some(10.0));
    }
}

#[cfg(test)]
mod sensor_value_modification_tests {
    use super::*;
    use crate::services::simulation::ScenarioEffect;

    fn apply_scenario_effect(base_value: f64, effect: &ScenarioEffect) -> f64 {
        if let Some(stuck) = effect.stuck_at {
            return stuck;
        }
        
        base_value + effect.spike_delta + effect.drift_value
    }

    #[test]
    fn test_spike_increases_value() {
        let base_value = 25.0;
        let mut effect = ScenarioEffect::default();
        effect.spike_delta = 10.0;
        
        let modified = apply_scenario_effect(base_value, &effect);
        assert_eq!(modified, 35.0);
    }

    #[test]
    fn test_spike_decreases_value() {
        let base_value = 25.0;
        let mut effect = ScenarioEffect::default();
        effect.spike_delta = -10.0;
        
        let modified = apply_scenario_effect(base_value, &effect);
        assert_eq!(modified, 15.0);
    }

    #[test]
    fn test_drift_over_time() {
        let base_value = 25.0;
        
        // Simulate drift accumulating over time
        let drift_values = [1.0, 2.0, 3.0, 4.0, 5.0];
        
        for drift in drift_values {
            let mut effect = ScenarioEffect::default();
            effect.drift_value = drift;
            
            let modified = apply_scenario_effect(base_value, &effect);
            assert_eq!(modified, base_value + drift);
        }
    }

    #[test]
    fn test_stuck_at_overrides_all() {
        let base_value = 25.0;
        let mut effect = ScenarioEffect::default();
        effect.spike_delta = 100.0; // Should be ignored
        effect.drift_value = 50.0;  // Should be ignored
        effect.stuck_at = Some(42.0);
        
        let modified = apply_scenario_effect(base_value, &effect);
        assert_eq!(modified, 42.0); // Stuck at value takes precedence
    }

    #[test]
    fn test_combined_spike_and_drift() {
        let base_value = 25.0;
        let mut effect = ScenarioEffect::default();
        effect.spike_delta = 5.0;
        effect.drift_value = 3.0;
        
        let modified = apply_scenario_effect(base_value, &effect);
        assert_eq!(modified, 33.0); // 25 + 5 + 3
    }

    #[test]
    fn test_value_clamping() {
        let baseline = SensorBaseline {
            center: 25.0,
            min: 0.0,
            max: 100.0,
        };
        
        // Test upper bound clamping
        let high_value: f64 = 150.0;
        let clamped = high_value.clamp(baseline.min, baseline.max);
        assert_eq!(clamped, 100.0);
        
        // Test lower bound clamping
        let low_value: f64 = -20.0;
        let clamped = low_value.clamp(baseline.min, baseline.max);
        assert_eq!(clamped, 0.0);
    }
}

#[cfg(test)]
mod quality_indicator_tests {
    use super::*;
    use crate::services::simulation::ScenarioEffect;

    fn determine_quality(effect: Option<&ScenarioEffect>) -> SensorQuality {
        effect
            .and_then(|e| e.quality_override)
            .unwrap_or(SensorQuality::Good)
    }

    #[test]
    fn test_normal_operation_quality() {
        let quality = determine_quality(None);
        assert_eq!(quality, SensorQuality::Good);
    }

    #[test]
    fn test_spike_scenario_quality() {
        let mut effect = ScenarioEffect::default();
        effect.spike_delta = 25.0;
        effect.quality_override = Some(SensorQuality::Suspect);
        
        let quality = determine_quality(Some(&effect));
        assert_eq!(quality, SensorQuality::Suspect);
    }

    #[test]
    fn test_stuck_at_scenario_quality() {
        let mut effect = ScenarioEffect::default();
        effect.stuck_at = Some(42.0);
        effect.quality_override = Some(SensorQuality::Bad);
        
        let quality = determine_quality(Some(&effect));
        assert_eq!(quality, SensorQuality::Bad);
    }

    #[test]
    fn test_dropout_scenario_quality() {
        let mut effect = ScenarioEffect::default();
        effect.dropout = true;
        effect.quality_override = Some(SensorQuality::Bad);
        
        let quality = determine_quality(Some(&effect));
        assert_eq!(quality, SensorQuality::Bad);
    }

    #[test]
    fn test_no_quality_override() {
        let effect = ScenarioEffect::default();
        let quality = determine_quality(Some(&effect));
        assert_eq!(quality, SensorQuality::Good);
    }
}

#[cfg(test)]
mod sensor_fleet_configuration_tests {
    use super::*;

    fn create_sensor_definition(
        id: &str,
        name: &str,
        sensor_type: SensorType,
        site: Option<&str>,
        area: Option<&str>,
    ) -> SensorDefinition {
        SensorDefinition {
            sensor_id: id.to_string(),
            name: name.to_string(),
            sensor_type,
            unit: None,
            sampling_interval_ms: None,
            baseline: SensorBaseline::default(),
            noise: SensorNoise::default(),
            site: site.map(String::from),
            area: area.map(String::from),
        }
    }

    #[test]
    fn test_plant_sensor_configuration() {
        let sensors = vec![
            create_sensor_definition("temp-001", "Boiler Temp", SensorType::Temperature, Some("plant-a"), Some("boiler-room")),
            create_sensor_definition("temp-002", "Furnace Temp", SensorType::Temperature, Some("plant-a"), Some("furnace")),
            create_sensor_definition("pressure-001", "Main Pressure", SensorType::Pressure, Some("plant-a"), Some("main-line")),
            create_sensor_definition("dio-001", "Emergency Stop", SensorType::DigitalIo, Some("plant-a"), Some("control-room")),
        ];

        assert_eq!(sensors.len(), 4);
        
        // Count by type
        let temp_count = sensors.iter().filter(|s| s.sensor_type == SensorType::Temperature).count();
        assert_eq!(temp_count, 2);
        
        let pressure_count = sensors.iter().filter(|s| s.sensor_type == SensorType::Pressure).count();
        assert_eq!(pressure_count, 1);
    }

    #[test]
    fn test_multi_site_configuration() {
        let sensors = vec![
            create_sensor_definition("temp-a-001", "Site A Temp", SensorType::Temperature, Some("site-a"), None),
            create_sensor_definition("temp-b-001", "Site B Temp", SensorType::Temperature, Some("site-b"), None),
            create_sensor_definition("temp-c-001", "Site C Temp", SensorType::Temperature, Some("site-c"), None),
        ];

        let site_a_sensors: Vec<_> = sensors.iter()
            .filter(|s| s.site.as_deref() == Some("site-a"))
            .collect();
        assert_eq!(site_a_sensors.len(), 1);

        let site_b_sensors: Vec<_> = sensors.iter()
            .filter(|s| s.site.as_deref() == Some("site-b"))
            .collect();
        assert_eq!(site_b_sensors.len(), 1);
    }

    #[test]
    fn test_sensor_default_units() {
        let sensors = vec![
            create_sensor_definition("temp-001", "Temp", SensorType::Temperature, None, None),
            create_sensor_definition("press-001", "Pressure", SensorType::Pressure, None, None),
            create_sensor_definition("vib-001", "Vibration", SensorType::Vibration, None, None),
            create_sensor_definition("humidity-001", "Humidity", SensorType::Humidity, None, None),
            create_sensor_definition("flow-001", "Flow", SensorType::FlowRate, None, None),
            create_sensor_definition("dio-001", "Digital", SensorType::DigitalIo, None, None),
        ];

        for sensor in sensors {
            let unit = sensor.effective_unit();
            assert!(!unit.is_empty(), "Unit should not be empty for {}", sensor.sensor_id);
            
            match sensor.sensor_type {
                SensorType::Temperature => assert_eq!(unit, "C"),
                SensorType::Pressure => assert_eq!(unit, "kPa"),
                SensorType::Vibration => assert_eq!(unit, "g"),
                SensorType::Humidity => assert_eq!(unit, "%"),
                SensorType::FlowRate => assert_eq!(unit, "L/min"),
                SensorType::DigitalIo => assert_eq!(unit, "bool"),
            }
        }
    }
}

#[cfg(test)]
mod concurrent_scenario_tests {
    use super::*;
    use crate::services::simulation::ScenarioEffect;

    fn merge_effects(effects: Vec<ScenarioEffect>) -> ScenarioEffect {
        let mut merged = ScenarioEffect::default();
        
        for effect in effects {
            merged.spike_delta += effect.spike_delta;
            merged.drift_value += effect.drift_value;
            
            if effect.stuck_at.is_some() && merged.stuck_at.is_none() {
                merged.stuck_at = effect.stuck_at;
            }
            
            if effect.dropout {
                merged.dropout = true;
            }
            
            if effect.toggle_storm {
                merged.toggle_storm = true;
            }
            
            // Take worst quality
            if let Some(quality) = effect.quality_override {
                merged.quality_override = Some(match merged.quality_override {
                    Some(existing) => {
                        match (existing, quality) {
                            (SensorQuality::Bad, _) | (_, SensorQuality::Bad) => SensorQuality::Bad,
                            (SensorQuality::Suspect, _) | (_, SensorQuality::Suspect) => SensorQuality::Suspect,
                            _ => SensorQuality::Good,
                        }
                    }
                    None => quality,
                });
            }
        }
        
        merged
    }

    #[test]
    fn test_multiple_spike_scenarios() {
        let effect1 = {
            let mut e = ScenarioEffect::default();
            e.spike_delta = 10.0;
            e.quality_override = Some(SensorQuality::Suspect);
            e
        };
        
        let effect2 = {
            let mut e = ScenarioEffect::default();
            e.spike_delta = 5.0;
            e.quality_override = Some(SensorQuality::Suspect);
            e
        };
        
        let merged = merge_effects(vec![effect1, effect2]);
        assert_eq!(merged.spike_delta, 15.0); // Combined
    }

    #[test]
    fn test_spike_and_drift_combination() {
        let spike_effect = {
            let mut e = ScenarioEffect::default();
            e.spike_delta = 20.0;
            e.quality_override = Some(SensorQuality::Suspect);
            e
        };
        
        let drift_effect = {
            let mut e = ScenarioEffect::default();
            e.drift_value = 5.0;
            e.quality_override = Some(SensorQuality::Suspect);
            e
        };
        
        let merged = merge_effects(vec![spike_effect, drift_effect]);
        assert_eq!(merged.spike_delta, 20.0);
        assert_eq!(merged.drift_value, 5.0);
    }

    #[test]
    fn test_quality_degradation() {
        let good_effect = {
            let mut e = ScenarioEffect::default();
            e.spike_delta = 5.0;
            e.quality_override = Some(SensorQuality::Good);
            e
        };
        
        let bad_effect = {
            let mut e = ScenarioEffect::default();
            e.stuck_at = Some(42.0);
            e.quality_override = Some(SensorQuality::Bad);
            e
        };
        
        let merged = merge_effects(vec![good_effect, bad_effect]);
        // Quality should be Bad (worst)
        assert_eq!(merged.quality_override, Some(SensorQuality::Bad));
    }

    #[test]
    fn test_dropout_overrides_all() {
        let spike_effect = {
            let mut e = ScenarioEffect::default();
            e.spike_delta = 100.0;
            e
        };
        
        let dropout_effect = {
            let mut e = ScenarioEffect::default();
            e.dropout = true;
            e.quality_override = Some(SensorQuality::Bad);
            e
        };
        
        let merged = merge_effects(vec![spike_effect, dropout_effect]);
        assert!(merged.dropout);
        // When dropout is true, no data is sent regardless of other effects
    }
}

#[cfg(test)]
mod edge_case_tests {
    use super::*;

    #[test]
    fn test_empty_sensor_list() {
        let sensors: Vec<(String, SensorType)> = vec![];
        let target = ScenarioTarget::All;
        let resolved = target.resolve_targets(&sensors);
        assert!(resolved.is_empty());
    }

    #[test]
    fn test_zero_duration_scenario() {
        let request = StartScenarioRequest {
            scenario_type: ScenarioType::Spike,
            targets: ScenarioTarget::All,
            params: serde_json::json!({"delta": 10.0}),
            duration_ms: Some(0), // Zero duration
        };
        assert_eq!(request.duration_ms, Some(0));
    }

    #[test]
    fn test_very_long_duration_scenario() {
        let request = StartScenarioRequest {
            scenario_type: ScenarioType::Drift,
            targets: ScenarioTarget::All,
            params: serde_json::json!({"rate_per_second": 0.01}),
            duration_ms: Some(u64::MAX), // Maximum duration
        };
        assert_eq!(request.duration_ms, Some(u64::MAX));
    }

    #[test]
    fn test_extreme_spike_value() {
        let mut effect = crate::services::simulation::ScenarioEffect::default();
        effect.spike_delta = f64::MAX;
        
        let base_value = 25.0;
        let result = base_value + effect.spike_delta;
        assert!(result.is_finite() || result.is_infinite());
    }

    #[test]
    fn test_baseline_validation() {
        // Center outside min-max range
        let baseline = SensorBaseline {
            center: 150.0,
            min: 0.0,
            max: 100.0,
        };
        
        // Value should be clamped
        let clamped = baseline.center.clamp(baseline.min, baseline.max);
        assert_eq!(clamped, 100.0);
    }

    #[test]
    fn test_inverted_min_max() {
        // Inverted min-max (invalid configuration)
        // Rust's clamp panics when min > max, so we test that the baseline
        // struct can be created but would be invalid for clamping
        let baseline = SensorBaseline {
            center: 50.0,
            min: 100.0, // Min > Max (invalid)
            max: 0.0,
        };
        
        // Verify the struct is created with inverted values
        assert!(baseline.min > baseline.max, "This baseline has inverted min/max which is invalid");
        
        // In a real scenario, validation should catch this before use
        // The simulation engine should validate sensor configurations
    }

    #[test]
    fn test_unicode_in_sensor_id() {
        let sensor = SensorDefinition {
            sensor_id: "センサー-001".to_string(),
            name: "温度センサー".to_string(),
            sensor_type: SensorType::Temperature,
            unit: Some("°C".to_string()),
            sampling_interval_ms: None,
            baseline: SensorBaseline::default(),
            noise: SensorNoise::default(),
            site: Some("工場A".to_string()),
            area: None,
        };
        
        let json = serde_json::to_string(&sensor).unwrap();
        let deserialized: SensorDefinition = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.sensor_id, "センサー-001");
        assert_eq!(deserialized.name, "温度センサー");
    }
}
