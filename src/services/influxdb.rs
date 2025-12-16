//! InfluxDB client service for writing sensor readings and events

use crate::models::{SensorReading, SimEvent, TenantId};
use reqwest::Client;
use tokio::sync::mpsc;
use tracing::{debug, error};

/// InfluxDB client configuration
#[derive(Debug, Clone)]
pub struct InfluxConfig {
    pub url: String,
    pub token: String,
    pub org: String,
    pub bucket: String,
}

/// InfluxDB write client
#[derive(Clone)]
pub struct InfluxDbClient {
    client: Client,
    config: InfluxConfig,
}

impl InfluxDbClient {
    /// Create a new InfluxDB client
    pub fn new(config: InfluxConfig) -> Self {
        let client = Client::new();
        Self { client, config }
    }

    /// Get the write URL for the configured bucket
    fn write_url(&self) -> String {
        format!(
            "{}/api/v2/write?org={}&bucket={}&precision=ns",
            self.config.url, self.config.org, self.config.bucket
        )
    }

    /// Get the query URL
    fn query_url(&self) -> String {
        format!("{}/api/v2/query?org={}", self.config.url, self.config.org)
    }

    /// Write a single sensor reading
    pub async fn write_reading(&self, reading: &SensorReading) -> Result<(), InfluxError> {
        let line = reading.to_line_protocol();
        self.write_line_protocol(&line).await
    }

    /// Write multiple sensor readings in batch
    pub async fn write_readings(&self, readings: &[SensorReading]) -> Result<(), InfluxError> {
        if readings.is_empty() {
            return Ok(());
        }

        let lines: Vec<String> = readings.iter().map(|r| r.to_line_protocol()).collect();
        let body = lines.join("\n");
        self.write_line_protocol(&body).await
    }

    /// Write a simulation event
    pub async fn write_event(&self, tenant_id: &TenantId, event: &SimEvent) -> Result<(), InfluxError> {
        let line = event_to_line_protocol(tenant_id, event);
        self.write_line_protocol(&line).await
    }

    /// Write raw line protocol data
    async fn write_line_protocol(&self, data: &str) -> Result<(), InfluxError> {
        let response = self
            .client
            .post(&self.write_url())
            .header("Authorization", format!("Token {}", self.config.token))
            .header("Content-Type", "text/plain; charset=utf-8")
            .body(data.to_string())
            .send()
            .await
            .map_err(|e| InfluxError::RequestFailed(e.to_string()))?;

        if response.status().is_success() {
            Ok(())
        } else {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            error!("InfluxDB write failed: {} - {}", status, body);
            Err(InfluxError::WriteFailed(format!("{}: {}", status, body)))
        }
    }

    /// Query time series data for a sensor
    pub async fn query_sensor_series(
        &self,
        tenant_id: &TenantId,
        sensor_id: &str,
        range: &str,
        interval: Option<&str>,
    ) -> Result<Vec<SeriesPoint>, InfluxError> {
        let flux_query = if let Some(interval) = interval {
            format!(
                r#"from(bucket: "{}")
                |> range(start: -{})
                |> filter(fn: (r) => r["_measurement"] == "sensor_readings")
                |> filter(fn: (r) => r["tenant_id"] == "{}")
                |> filter(fn: (r) => r["sensor_id"] == "{}")
                |> filter(fn: (r) => r["_field"] == "value_f64" or r["_field"] == "value_bool")
                |> aggregateWindow(every: {}, fn: mean, createEmpty: false)
                |> yield(name: "mean")"#,
                self.config.bucket, range, tenant_id, sensor_id, interval
            )
        } else {
            format!(
                r#"from(bucket: "{}")
                |> range(start: -{})
                |> filter(fn: (r) => r["_measurement"] == "sensor_readings")
                |> filter(fn: (r) => r["tenant_id"] == "{}")
                |> filter(fn: (r) => r["sensor_id"] == "{}")
                |> filter(fn: (r) => r["_field"] == "value_f64" or r["_field"] == "value_bool")"#,
                self.config.bucket, range, tenant_id, sensor_id
            )
        };

        let response = self
            .client
            .post(&self.query_url())
            .header("Authorization", format!("Token {}", self.config.token))
            .header("Content-Type", "application/vnd.flux")
            .header("Accept", "application/csv")
            .body(flux_query)
            .send()
            .await
            .map_err(|e| InfluxError::RequestFailed(e.to_string()))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(InfluxError::QueryFailed(format!("{}: {}", status, body)));
        }

        let csv_data = response.text().await.map_err(|e| InfluxError::RequestFailed(e.to_string()))?;
        parse_flux_csv(&csv_data)
    }

    /// Test connection to InfluxDB
    pub async fn health_check(&self) -> Result<(), InfluxError> {
        let health_url = format!("{}/health", self.config.url);
        let response = self
            .client
            .get(&health_url)
            .send()
            .await
            .map_err(|e| InfluxError::RequestFailed(e.to_string()))?;

        if response.status().is_success() {
            Ok(())
        } else {
            Err(InfluxError::Unhealthy)
        }
    }
}

/// Convert a simulation event to line protocol
fn event_to_line_protocol(tenant_id: &TenantId, event: &SimEvent) -> String {
    let mut tags = format!(
        "sim_events,tenant_id={},event_type={}",
        escape_tag_value(tenant_id),
        event.event_type.as_str()
    );

    if let Some(scenario_id) = &event.scenario_id {
        tags.push_str(&format!(",scenario_id={}", escape_tag_value(scenario_id)));
    }
    if let Some(sensor_id) = &event.sensor_id {
        tags.push_str(&format!(",sensor_id={}", escape_tag_value(sensor_id)));
    }

    let message_escaped = escape_field_string(&event.message);
    let mut fields = format!(
        "message=\"{}\",severity={}i",
        message_escaped,
        event.severity.as_int()
    );

    if let Some(payload) = &event.payload {
        let payload_str = escape_field_string(&payload.to_string());
        fields.push_str(&format!(",payload_json=\"{}\"", payload_str));
    }

    let timestamp_ns = event.timestamp.timestamp_nanos_opt().unwrap_or(0);

    format!("{} {} {}", tags, fields, timestamp_ns)
}

/// Escape special characters in tag values
fn escape_tag_value(s: &str) -> String {
    s.replace(' ', "\\ ")
        .replace(',', "\\,")
        .replace('=', "\\=")
}

/// Escape special characters in field string values
fn escape_field_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
}

/// A time series data point
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SeriesPoint {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub value: f64,
}

/// Parse Flux CSV response into series points
fn parse_flux_csv(csv_data: &str) -> Result<Vec<SeriesPoint>, InfluxError> {
    let mut points = Vec::new();
    let mut lines = csv_data.lines().peekable();

    // Skip header rows (lines starting with #)
    while let Some(line) = lines.peek() {
        if line.starts_with('#') || line.is_empty() {
            lines.next();
        } else {
            break;
        }
    }

    // Skip the column header line
    if lines.peek().is_some() {
        lines.next();
    }

    // Parse data rows
    for line in lines {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let columns: Vec<&str> = line.split(',').collect();
        // Expected format: ,result,table,_start,_stop,_time,_value,_field,_measurement,...
        // _time is typically at index 5, _value at index 6
        if columns.len() >= 7 {
            // Find _time and _value columns by position (after empty, result, table, _start, _stop)
            if let (Some(time_str), Some(value_str)) = (columns.get(5), columns.get(6)) {
                if let Ok(timestamp) = chrono::DateTime::parse_from_rfc3339(time_str) {
                    if let Ok(value) = value_str.parse::<f64>() {
                        points.push(SeriesPoint {
                            timestamp: timestamp.into(),
                            value,
                        });
                    }
                }
            }
        }
    }

    Ok(points)
}

/// InfluxDB errors
#[derive(Debug, thiserror::Error)]
pub enum InfluxError {
    #[error("Request failed: {0}")]
    RequestFailed(String),
    #[error("Write failed: {0}")]
    WriteFailed(String),
    #[error("Query failed: {0}")]
    QueryFailed(String),
    #[error("InfluxDB is unhealthy")]
    Unhealthy,
}

/// Background writer that batches writes to InfluxDB
pub struct InfluxBatchWriter {
    sender: mpsc::Sender<SensorReading>,
}

impl InfluxBatchWriter {
    /// Create a new batch writer with background task
    pub fn new(client: InfluxDbClient, batch_size: usize, flush_interval_ms: u64) -> Self {
        let (sender, receiver) = mpsc::channel::<SensorReading>(10000);
        
        // Spawn background writer task
        tokio::spawn(batch_writer_task(client, receiver, batch_size, flush_interval_ms));

        Self { sender }
    }

    /// Queue a reading for batch write
    pub async fn queue_reading(&self, reading: SensorReading) -> Result<(), InfluxError> {
        self.sender
            .send(reading)
            .await
            .map_err(|e| InfluxError::WriteFailed(format!("Channel send failed: {}", e)))
    }
}

/// Background task that batches and writes readings
async fn batch_writer_task(
    client: InfluxDbClient,
    mut receiver: mpsc::Receiver<SensorReading>,
    batch_size: usize,
    flush_interval_ms: u64,
) {
    let mut batch: Vec<SensorReading> = Vec::with_capacity(batch_size);
    let mut interval = tokio::time::interval(tokio::time::Duration::from_millis(flush_interval_ms));

    loop {
        tokio::select! {
            Some(reading) = receiver.recv() => {
                batch.push(reading);
                if batch.len() >= batch_size {
                    flush_batch(&client, &mut batch).await;
                }
            }
            _ = interval.tick() => {
                if !batch.is_empty() {
                    flush_batch(&client, &mut batch).await;
                }
            }
        }
    }
}

/// Flush the current batch to InfluxDB
async fn flush_batch(client: &InfluxDbClient, batch: &mut Vec<SensorReading>) {
    if batch.is_empty() {
        return;
    }

    let count = batch.len();
    match client.write_readings(batch).await {
        Ok(_) => {
            debug!("Flushed {} readings to InfluxDB", count);
        }
        Err(e) => {
            error!("Failed to flush {} readings to InfluxDB: {}", count, e);
        }
    }
    batch.clear();
}
