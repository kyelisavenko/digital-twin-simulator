//! Sensor reading models for InfluxDB

use serde::{Deserialize, Serialize};
use super::{SensorType, SensorQuality, SensorValue, TenantId};

/// A sensor reading to be written to InfluxDB
#[derive(Debug, Clone)]
pub struct SensorReading {
    /// Tenant ID
    pub tenant_id: TenantId,
    /// Sensor ID
    pub sensor_id: String,
    /// Sensor type
    pub sensor_type: SensorType,
    /// Unit of measurement
    pub unit: String,
    /// Site (optional)
    pub site: Option<String>,
    /// Area (optional)
    pub area: Option<String>,
    /// Reading value
    pub value: SensorValue,
    /// Data quality
    pub quality: SensorQuality,
    /// Reading timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
    /// Scenario context (for MQTT telemetry)
    #[allow(dead_code)]
    pub scenario_context: Option<String>,
}

impl SensorReading {
    /// Convert to InfluxDB line protocol format
    pub fn to_line_protocol(&self) -> String {
        let mut tags = format!(
            "sensor_readings,tenant_id={},sensor_id={},sensor_type={},unit={}",
            escape_tag_value(&self.tenant_id),
            escape_tag_value(&self.sensor_id),
            self.sensor_type.as_str(),
            escape_tag_value(&self.unit),
        );

        if let Some(site) = &self.site {
            tags.push_str(&format!(",site={}", escape_tag_value(site)));
        }
        if let Some(area) = &self.area {
            tags.push_str(&format!(",area={}", escape_tag_value(area)));
        }

        let fields = match self.value {
            SensorValue::Numeric(v) => format!("value_f64={},quality={}i", v, self.quality.as_int()),
            SensorValue::Boolean(v) => format!("value_bool={},quality={}i", v, self.quality.as_int()),
        };

        let timestamp_ns = self.timestamp.timestamp_nanos_opt().unwrap_or(0);

        format!("{} {} {}", tags, fields, timestamp_ns)
    }
}

/// Time series data point for API response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeSeriesPoint {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub value: SensorValue,
    pub quality: SensorQuality,
}

/// Time series query response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeSeriesResponse {
    pub sensor_id: String,
    pub sensor_type: SensorType,
    pub unit: String,
    pub points: Vec<TimeSeriesPoint>,
}

/// Escape special characters in tag values for line protocol
fn escape_tag_value(s: &str) -> String {
    s.replace(' ', "\\ ")
        .replace(',', "\\,")
        .replace('=', "\\=")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_line_protocol_numeric() {
        let reading = SensorReading {
            tenant_id: "tenant1".to_string(),
            sensor_id: "s-001".to_string(),
            sensor_type: SensorType::Temperature,
            unit: "C".to_string(),
            site: Some("plant-a".to_string()),
            area: None,
            value: SensorValue::Numeric(23.5),
            quality: SensorQuality::Good,
            timestamp: chrono::DateTime::parse_from_rfc3339("2025-01-01T00:00:00Z")
                .unwrap()
                .into(),
            scenario_context: None,
        };

        let line = reading.to_line_protocol();
        assert!(line.contains("sensor_readings,"));
        assert!(line.contains("tenant_id=tenant1"));
        assert!(line.contains("sensor_id=s-001"));
        assert!(line.contains("sensor_type=temperature"));
        assert!(line.contains("value_f64=23.5"));
        assert!(line.contains("quality=0i"));
    }

    #[test]
    fn test_line_protocol_boolean() {
        let reading = SensorReading {
            tenant_id: "tenant1".to_string(),
            sensor_id: "s-002".to_string(),
            sensor_type: SensorType::DigitalIo,
            unit: "bool".to_string(),
            site: None,
            area: None,
            value: SensorValue::Boolean(true),
            quality: SensorQuality::Good,
            timestamp: chrono::DateTime::parse_from_rfc3339("2025-01-01T00:00:00Z")
                .unwrap()
                .into(),
            scenario_context: None,
        };

        let line = reading.to_line_protocol();
        assert!(line.contains("value_bool=true"));
    }
}
