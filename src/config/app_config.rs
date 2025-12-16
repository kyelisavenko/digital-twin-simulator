//! Application configuration from environment variables

use std::env;

/// Main application configuration
#[derive(Debug, Clone)]
pub struct AppConfig {
    /// Server host
    pub host: String,
    /// Server port
    pub port: u16,
    /// InfluxDB URL
    pub influx_url: String,
    /// InfluxDB token
    pub influx_token: String,
    /// InfluxDB organization
    pub influx_org: String,
    /// InfluxDB bucket
    pub influx_bucket: String,
    /// Default simulation tick interval (ms)
    pub sim_tick_ms: u64,
    /// Path to sensors config file
    pub sensors_config_path: String,
    /// Path to tenants config file
    pub tenants_config_path: String,
    /// Default API key (for single-tenant mode)
    pub default_api_key: Option<String>,
    /// Default tenant ID (for single-tenant mode)
    pub default_tenant_id: String,
    /// MQTT URL (optional)
    pub mqtt_url: Option<String>,
    /// MQTT username (optional)
    pub mqtt_username: Option<String>,
    /// MQTT password (optional)
    pub mqtt_password: Option<String>,
    /// MQTT base topic
    pub mqtt_base_topic: String,
    /// OPC UA endpoint (optional)
    pub opcua_endpoint: Option<String>,
    /// OPC UA username (optional)
    pub opcua_username: Option<String>,
    /// OPC UA password (optional)
    pub opcua_password: Option<String>,
}

impl AppConfig {
    /// Load configuration from environment variables
    pub fn from_env() -> Result<Self, ConfigError> {
        dotenvy::dotenv().ok(); // Load .env file if present

        Ok(Self {
            host: env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            port: env::var("PORT")
                .unwrap_or_else(|_| "3000".to_string())
                .parse()
                .map_err(|_| ConfigError::InvalidValue("PORT".to_string()))?,
            influx_url: env::var("INFLUX_URL")
                .unwrap_or_else(|_| "http://localhost:8086".to_string()),
            influx_token: env::var("INFLUX_TOKEN")
                .map_err(|_| ConfigError::MissingEnvVar("INFLUX_TOKEN".to_string()))?,
            influx_org: env::var("INFLUX_ORG")
                .unwrap_or_else(|_| "digital-twin".to_string()),
            influx_bucket: env::var("INFLUX_BUCKET")
                .unwrap_or_else(|_| "sensor_data".to_string()),
            sim_tick_ms: env::var("SIM_TICK_MS")
                .unwrap_or_else(|_| "1000".to_string())
                .parse()
                .map_err(|_| ConfigError::InvalidValue("SIM_TICK_MS".to_string()))?,
            sensors_config_path: env::var("SENSORS_CONFIG")
                .unwrap_or_else(|_| "config/sensors.json".to_string()),
            tenants_config_path: env::var("TENANTS_CONFIG")
                .unwrap_or_else(|_| "config/tenants.json".to_string()),
            default_api_key: env::var("API_KEY").ok(),
            default_tenant_id: env::var("DEFAULT_TENANT_ID")
                .unwrap_or_else(|_| "default".to_string()),
            mqtt_url: env::var("MQTT_URL").ok(),
            mqtt_username: env::var("MQTT_USERNAME").ok(),
            mqtt_password: env::var("MQTT_PASSWORD").ok(),
            mqtt_base_topic: env::var("MQTT_BASE_TOPIC")
                .unwrap_or_else(|_| "dtwin".to_string()),
            opcua_endpoint: env::var("OPCUA_ENDPOINT").ok(),
            opcua_username: env::var("OPCUA_USERNAME").ok(),
            opcua_password: env::var("OPCUA_PASSWORD").ok(),
        })
    }

    /// Get the server address
    pub fn server_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

/// Configuration errors
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("Missing required environment variable: {0}")]
    MissingEnvVar(String),
    #[error("Invalid value for environment variable: {0}")]
    InvalidValue(String),
    #[error("Failed to load config file: {0}")]
    FileLoadError(String),
    #[error("Failed to parse config: {0}")]
    ParseError(String),
}
