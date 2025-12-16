//! Tenant models for multi-tenancy support

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Tenant identifier
pub type TenantId = String;

/// Tenant configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantConfig {
    /// Unique tenant identifier
    pub tenant_id: TenantId,
    /// Display name
    pub name: String,
    /// Whether simulation is enabled for this tenant
    #[serde(default = "default_true")]
    pub simulation_enabled: bool,
    /// Custom tick interval override (ms)
    #[serde(default)]
    pub tick_interval_ms: Option<u64>,
    /// Maximum sensors allowed
    #[serde(default = "default_max_sensors")]
    pub max_sensors: usize,
}

fn default_true() -> bool {
    true
}

fn default_max_sensors() -> usize {
    1000
}

/// API key to tenant mapping
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeyMapping {
    /// The API key
    pub api_key: String,
    /// Associated tenant ID
    pub tenant_id: TenantId,
    /// Role/permissions
    pub role: TenantRole,
}

/// Tenant roles
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TenantRole {
    /// Can read sensor data
    Reader,
    /// Can read and control simulation
    Operator,
    /// Full tenant admin
    Admin,
}

impl TenantRole {
    pub fn can_read(&self) -> bool {
        true
    }

    pub fn can_control(&self) -> bool {
        matches!(self, TenantRole::Operator | TenantRole::Admin)
    }

    pub fn can_admin(&self) -> bool {
        matches!(self, TenantRole::Admin)
    }
}

/// Multi-tenant configuration file structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantsConfigFile {
    /// API key to tenant mappings
    pub api_keys: Vec<ApiKeyMapping>,
    /// Tenant configurations
    pub tenants: HashMap<TenantId, TenantConfig>,
}

/// Authenticated tenant context (extracted from request)
#[derive(Debug, Clone)]
pub struct TenantContext {
    pub tenant_id: TenantId,
    pub role: TenantRole,
}

impl TenantContext {
    pub fn new(tenant_id: TenantId, role: TenantRole) -> Self {
        Self { tenant_id, role }
    }
}
