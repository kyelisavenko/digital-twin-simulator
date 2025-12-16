//! Tests for models (events, readings)

use crate::models::{
    EventSeverity, RecentEvent, SensorQuality, SensorReading, SensorType, SensorValue,
    SimEvent, SimEventType, TimeSeriesPoint, TimeSeriesResponse,
};
use chrono::Utc;

#[cfg(test)]
mod sim_event_type_tests {
    use super::*;

    #[test]
    fn test_event_type_as_str() {
        assert_eq!(SimEventType::SimulationStarted.as_str(), "simulation_started");
        assert_eq!(SimEventType::SimulationStopped.as_str(), "simulation_stopped");
        assert_eq!(SimEventType::ScenarioStarted.as_str(), "scenario_started");
        assert_eq!(SimEventType::ScenarioStopped.as_str(), "scenario_stopped");
        assert_eq!(SimEventType::SensorFaultInjected.as_str(), "sensor_fault_injected");
        assert_eq!(SimEventType::SensorFaultCleared.as_str(), "sensor_fault_cleared");
    }

    #[test]
    fn test_event_type_serialization() {
        let event_type = SimEventType::SimulationStarted;
        let json = serde_json::to_string(&event_type).unwrap();
        assert_eq!(json, "\"simulation_started\"");

        let deserialized: SimEventType = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, SimEventType::SimulationStarted);
    }

    #[test]
    fn test_all_event_types_roundtrip() {
        let types = vec![
            SimEventType::SimulationStarted,
            SimEventType::SimulationStopped,
            SimEventType::ScenarioStarted,
            SimEventType::ScenarioStopped,
            SimEventType::SensorFaultInjected,
            SimEventType::SensorFaultCleared,
        ];

        for event_type in types {
            let json = serde_json::to_string(&event_type).unwrap();
            let deserialized: SimEventType = serde_json::from_str(&json).unwrap();
            assert_eq!(deserialized, event_type);
        }
    }
}

#[cfg(test)]
mod event_severity_tests {
    use super::*;

    #[test]
    fn test_severity_as_int() {
        assert_eq!(EventSeverity::Info.as_int(), 0);
        assert_eq!(EventSeverity::Warning.as_int(), 1);
        assert_eq!(EventSeverity::Error.as_int(), 2);
    }

    #[test]
    fn test_severity_serialization() {
        let severity = EventSeverity::Warning;
        let json = serde_json::to_string(&severity).unwrap();
        let deserialized: EventSeverity = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, EventSeverity::Warning);
    }
}

#[cfg(test)]
mod sim_event_tests {
    use super::*;

    #[test]
    fn test_info_event_creation() {
        let event = SimEvent::info(SimEventType::SimulationStarted, "Simulation started");
        assert_eq!(event.event_type, SimEventType::SimulationStarted);
        assert_eq!(event.message, "Simulation started");
        assert_eq!(event.severity, EventSeverity::Info);
        assert!(event.scenario_id.is_none());
        assert!(event.sensor_id.is_none());
        assert!(event.payload.is_none());
    }

    #[test]
    fn test_event_with_scenario() {
        let event = SimEvent::info(SimEventType::ScenarioStarted, "Scenario started")
            .with_scenario("scenario-123");
        assert_eq!(event.scenario_id, Some("scenario-123".to_string()));
        assert!(event.sensor_id.is_none());
    }

    #[test]
    fn test_event_with_sensor() {
        let event = SimEvent::info(SimEventType::SensorFaultInjected, "Fault injected")
            .with_sensor("sensor-456");
        assert_eq!(event.sensor_id, Some("sensor-456".to_string()));
        assert!(event.scenario_id.is_none());
    }

    #[test]
    fn test_event_with_payload() {
        let payload = serde_json::json!({
            "details": "Additional information",
            "count": 42
        });
        let event = SimEvent::info(SimEventType::SimulationStopped, "Stopped")
            .with_payload(payload.clone());
        assert_eq!(event.payload, Some(payload));
    }

    #[test]
    fn test_event_builder_chain() {
        let event = SimEvent::info(SimEventType::ScenarioStarted, "Complex event")
            .with_scenario("s-123")
            .with_sensor("sens-456")
            .with_payload(serde_json::json!({"key": "value"}));

        assert_eq!(event.scenario_id, Some("s-123".to_string()));
        assert_eq!(event.sensor_id, Some("sens-456".to_string()));
        assert!(event.payload.is_some());
    }

    #[test]
    fn test_event_timestamp() {
        let before = Utc::now();
        let event = SimEvent::info(SimEventType::SimulationStarted, "Test");
        let after = Utc::now();

        assert!(event.timestamp >= before);
        assert!(event.timestamp <= after);
    }

    #[test]
    fn test_event_serialization() {
        let event = SimEvent::info(SimEventType::SimulationStarted, "Test event");
        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("simulation_started"));
        assert!(json.contains("Test event"));

        let deserialized: SimEvent = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.event_type, SimEventType::SimulationStarted);
        assert_eq!(deserialized.message, "Test event");
    }

    #[test]
    fn test_event_clone() {
        let event = SimEvent::info(SimEventType::ScenarioStopped, "Clone test")
            .with_scenario("s-clone");
        let cloned = event.clone();
        assert_eq!(cloned.event_type, event.event_type);
        assert_eq!(cloned.message, event.message);
        assert_eq!(cloned.scenario_id, event.scenario_id);
    }
}

#[cfg(test)]
mod recent_event_tests {
    use super::*;

    #[test]
    fn test_recent_event_from_sim_event() {
        let sim_event = SimEvent::info(SimEventType::SimulationStarted, "Started")
            .with_scenario("scenario-1")
            .with_sensor("sensor-1");

        let recent: RecentEvent = sim_event.clone().into();
        assert_eq!(recent.event_type, SimEventType::SimulationStarted);
        assert_eq!(recent.message, "Started");
        assert_eq!(recent.severity, EventSeverity::Info);
        assert_eq!(recent.scenario_id, Some("scenario-1".to_string()));
        assert_eq!(recent.sensor_id, Some("sensor-1".to_string()));
    }

    #[test]
    fn test_recent_event_serialization() {
        let recent = RecentEvent {
            event_type: SimEventType::ScenarioStarted,
            message: "Test scenario".to_string(),
            severity: EventSeverity::Info,
            timestamp: Utc::now(),
            scenario_id: Some("s-1".to_string()),
            sensor_id: None,
        };

        let json = serde_json::to_string(&recent).unwrap();
        assert!(json.contains("scenario_started"));
        // sensor_id should be skipped when None
        assert!(!json.contains("sensor_id"));
    }
}

#[cfg(test)]
mod sensor_reading_tests {
    use super::*;

    fn create_test_reading() -> SensorReading {
        SensorReading {
            tenant_id: "tenant-001".to_string(),
            sensor_id: "sensor-001".to_string(),
            sensor_type: SensorType::Temperature,
            unit: "C".to_string(),
            site: Some("plant-a".to_string()),
            area: Some("zone-1".to_string()),
            value: SensorValue::Numeric(25.5),
            quality: SensorQuality::Good,
            timestamp: chrono::DateTime::parse_from_rfc3339("2025-01-01T12:00:00Z")
                .unwrap()
                .into(),
            scenario_context: None,
        }
    }

    #[test]
    fn test_reading_fields() {
        let reading = create_test_reading();
        assert_eq!(reading.tenant_id, "tenant-001");
        assert_eq!(reading.sensor_id, "sensor-001");
        assert_eq!(reading.sensor_type, SensorType::Temperature);
        assert_eq!(reading.value.as_f64(), Some(25.5));
    }

    #[test]
    fn test_line_protocol_format() {
        let reading = create_test_reading();
        let line = reading.to_line_protocol();

        // Check measurement name
        assert!(line.starts_with("sensor_readings,"));
        // Check tags
        assert!(line.contains("tenant_id=tenant-001"));
        assert!(line.contains("sensor_id=sensor-001"));
        assert!(line.contains("sensor_type=temperature"));
        assert!(line.contains("unit=C"));
        assert!(line.contains("site=plant-a"));
        assert!(line.contains("area=zone-1"));
        // Check fields
        assert!(line.contains("value_f64=25.5"));
        assert!(line.contains("quality=0i"));
    }

    #[test]
    fn test_line_protocol_boolean_value() {
        let reading = SensorReading {
            tenant_id: "tenant-001".to_string(),
            sensor_id: "dio-001".to_string(),
            sensor_type: SensorType::DigitalIo,
            unit: "bool".to_string(),
            site: None,
            area: None,
            value: SensorValue::Boolean(true),
            quality: SensorQuality::Good,
            timestamp: Utc::now(),
            scenario_context: None,
        };

        let line = reading.to_line_protocol();
        assert!(line.contains("value_bool=true"));
        assert!(!line.contains("value_f64"));
    }

    #[test]
    fn test_line_protocol_with_quality() {
        let test_cases = vec![
            (SensorQuality::Good, "quality=0i"),
            (SensorQuality::Suspect, "quality=1i"),
            (SensorQuality::Bad, "quality=2i"),
        ];

        for (quality, expected) in test_cases {
            let reading = SensorReading {
                tenant_id: "t1".to_string(),
                sensor_id: "s1".to_string(),
                sensor_type: SensorType::Temperature,
                unit: "C".to_string(),
                site: None,
                area: None,
                value: SensorValue::Numeric(20.0),
                quality,
                timestamp: Utc::now(),
                scenario_context: None,
            };

            let line = reading.to_line_protocol();
            assert!(line.contains(expected), "Failed for quality: {:?}", quality);
        }
    }

    #[test]
    fn test_line_protocol_without_optional_fields() {
        let reading = SensorReading {
            tenant_id: "tenant-001".to_string(),
            sensor_id: "sensor-001".to_string(),
            sensor_type: SensorType::Pressure,
            unit: "kPa".to_string(),
            site: None,
            area: None,
            value: SensorValue::Numeric(101.3),
            quality: SensorQuality::Good,
            timestamp: Utc::now(),
            scenario_context: None,
        };

        let line = reading.to_line_protocol();
        assert!(!line.contains("site="));
        assert!(!line.contains("area="));
    }

    #[test]
    fn test_line_protocol_escaping_spaces() {
        let reading = SensorReading {
            tenant_id: "tenant 001".to_string(),
            sensor_id: "sensor 001".to_string(),
            sensor_type: SensorType::Temperature,
            unit: "deg C".to_string(),
            site: Some("plant alpha".to_string()),
            area: None,
            value: SensorValue::Numeric(25.0),
            quality: SensorQuality::Good,
            timestamp: Utc::now(),
            scenario_context: None,
        };

        let line = reading.to_line_protocol();
        // Spaces should be escaped
        assert!(line.contains("tenant\\ 001"));
        assert!(line.contains("sensor\\ 001"));
        assert!(line.contains("deg\\ C"));
        assert!(line.contains("plant\\ alpha"));
    }

    #[test]
    fn test_line_protocol_escaping_commas() {
        let reading = SensorReading {
            tenant_id: "tenant,001".to_string(),
            sensor_id: "s1".to_string(),
            sensor_type: SensorType::Temperature,
            unit: "C".to_string(),
            site: None,
            area: None,
            value: SensorValue::Numeric(25.0),
            quality: SensorQuality::Good,
            timestamp: Utc::now(),
            scenario_context: None,
        };

        let line = reading.to_line_protocol();
        assert!(line.contains("tenant\\,001"));
    }

    #[test]
    fn test_line_protocol_escaping_equals() {
        let reading = SensorReading {
            tenant_id: "tenant=001".to_string(),
            sensor_id: "s1".to_string(),
            sensor_type: SensorType::Temperature,
            unit: "C".to_string(),
            site: None,
            area: None,
            value: SensorValue::Numeric(25.0),
            quality: SensorQuality::Good,
            timestamp: Utc::now(),
            scenario_context: None,
        };

        let line = reading.to_line_protocol();
        assert!(line.contains("tenant\\=001"));
    }

    #[test]
    fn test_reading_clone() {
        let reading = create_test_reading();
        let cloned = reading.clone();
        assert_eq!(cloned.tenant_id, reading.tenant_id);
        assert_eq!(cloned.sensor_id, reading.sensor_id);
    }
}

#[cfg(test)]
mod time_series_tests {
    use super::*;

    #[test]
    fn test_time_series_point() {
        let point = TimeSeriesPoint {
            timestamp: Utc::now(),
            value: SensorValue::Numeric(42.0),
            quality: SensorQuality::Good,
        };

        assert_eq!(point.value.as_f64(), Some(42.0));
        assert_eq!(point.quality, SensorQuality::Good);
    }

    #[test]
    fn test_time_series_point_serialization() {
        let point = TimeSeriesPoint {
            timestamp: chrono::DateTime::parse_from_rfc3339("2025-01-01T00:00:00Z")
                .unwrap()
                .into(),
            value: SensorValue::Numeric(100.0),
            quality: SensorQuality::Suspect,
        };

        let json = serde_json::to_string(&point).unwrap();
        assert!(json.contains("100"));
        assert!(json.contains("2025"));

        let deserialized: TimeSeriesPoint = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.value.as_f64(), Some(100.0));
    }

    #[test]
    fn test_time_series_response() {
        let response = TimeSeriesResponse {
            sensor_id: "sensor-001".to_string(),
            sensor_type: SensorType::Temperature,
            unit: "C".to_string(),
            points: vec![
                TimeSeriesPoint {
                    timestamp: Utc::now(),
                    value: SensorValue::Numeric(25.0),
                    quality: SensorQuality::Good,
                },
                TimeSeriesPoint {
                    timestamp: Utc::now(),
                    value: SensorValue::Numeric(26.0),
                    quality: SensorQuality::Good,
                },
            ],
        };

        assert_eq!(response.sensor_id, "sensor-001");
        assert_eq!(response.points.len(), 2);
    }

    #[test]
    fn test_time_series_response_empty_points() {
        let response = TimeSeriesResponse {
            sensor_id: "sensor-002".to_string(),
            sensor_type: SensorType::Pressure,
            unit: "kPa".to_string(),
            points: vec![],
        };

        assert!(response.points.is_empty());
    }

    #[test]
    fn test_time_series_response_serialization() {
        let response = TimeSeriesResponse {
            sensor_id: "s1".to_string(),
            sensor_type: SensorType::Humidity,
            unit: "%".to_string(),
            points: vec![TimeSeriesPoint {
                timestamp: Utc::now(),
                value: SensorValue::Numeric(65.0),
                quality: SensorQuality::Good,
            }],
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("s1"));
        assert!(json.contains("humidity"));
        assert!(json.contains("65"));

        let deserialized: TimeSeriesResponse = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.points.len(), 1);
    }
}
