//! Tenants configuration loader

use crate::models::{TenantConfig, TenantRole, TenantsConfigFile, TenantId, ApiKeyMapping};
use super::ConfigError;
use std::collections::HashMap;
use std::path::Path;

/// Tenant registry for runtime lookups
#[derive(Debug, Clone)]
pub struct TenantRegistry {
    /// API key to tenant mapping
    api_keys: HashMap<String, (TenantId, TenantRole)>,
    /// Tenant configurations
    tenants: HashMap<TenantId, TenantConfig>,
}

impl TenantRegistry {
    /// Create a new tenant registry from config
    pub fn new(config: TenantsConfigFile) -> Self {
        let api_keys = config
            .api_keys
            .into_iter()
            .map(|m| (m.api_key, (m.tenant_id, m.role)))
            .collect();

        Self {
            api_keys,
            tenants: config.tenants,
        }
    }

    /// Create a default single-tenant registry
    pub fn single_tenant(api_key: Option<String>, tenant_id: String) -> Self {
        let mut tenants = HashMap::new();
        tenants.insert(
            tenant_id.clone(),
            TenantConfig {
                tenant_id: tenant_id.clone(),
                name: "Default Tenant".to_string(),
                simulation_enabled: true,
                tick_interval_ms: None,
                max_sensors: 1000,
            },
        );

        let api_keys = if let Some(key) = api_key {
            let mut map = HashMap::new();
            map.insert(key, (tenant_id, TenantRole::Admin));
            map
        } else {
            HashMap::new()
        };

        Self { api_keys, tenants }
    }

    /// Look up tenant by API key
    pub fn lookup_by_api_key(&self, api_key: &str) -> Option<(TenantId, TenantRole)> {
        self.api_keys.get(api_key).cloned()
    }

    /// Get tenant config by ID
    pub fn get_tenant(&self, tenant_id: &str) -> Option<&TenantConfig> {
        self.tenants.get(tenant_id)
    }

    /// Get all tenants
    pub fn list_tenants(&self) -> Vec<&TenantConfig> {
        self.tenants.values().collect()
    }

    /// Get all tenant IDs
    pub fn tenant_ids(&self) -> Vec<TenantId> {
        self.tenants.keys().cloned().collect()
    }

    /// Check if an API key is valid
    pub fn is_valid_api_key(&self, api_key: &str) -> bool {
        self.api_keys.contains_key(api_key)
    }

    /// Check if API key auth is required (at least one key configured)
    pub fn requires_auth(&self) -> bool {
        !self.api_keys.is_empty()
    }
}

/// Load tenants configuration from a JSON file
pub fn load_tenants_config(path: &str) -> Result<TenantsConfigFile, ConfigError> {
    let path = Path::new(path);

    if !path.exists() {
        tracing::warn!("Tenants config file not found at {:?}, using defaults", path);
        return Ok(default_tenants_config());
    }

    let content = std::fs::read_to_string(path)
        .map_err(|e| ConfigError::FileLoadError(format!("{}: {}", path.display(), e)))?;

    let config: TenantsConfigFile = serde_json::from_str(&content)
        .map_err(|e| ConfigError::ParseError(format!("Failed to parse tenants config: {}", e)))?;

    tracing::info!("Loaded {} tenants and {} API keys from {:?}", 
        config.tenants.len(), config.api_keys.len(), path);
    
    Ok(config)
}

/// Default tenants configuration for single-tenant mode
pub fn default_tenants_config() -> TenantsConfigFile {
    let mut tenants = HashMap::new();
    tenants.insert(
        "default".to_string(),
        TenantConfig {
            tenant_id: "default".to_string(),
            name: "Default Tenant".to_string(),
            simulation_enabled: true,
            tick_interval_ms: None,
            max_sensors: 1000,
        },
    );

    TenantsConfigFile {
        api_keys: vec![
            ApiKeyMapping {
                api_key: "dev-api-key".to_string(),
                tenant_id: "default".to_string(),
                role: TenantRole::Admin,
            },
        ],
        tenants,
    }
}
