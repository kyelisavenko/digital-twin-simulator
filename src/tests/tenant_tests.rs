//! Tests for tenant models

use crate::models::{TenantConfig, TenantContext, TenantRole, TenantsConfigFile, ApiKeyMapping};
use std::collections::HashMap;

#[cfg(test)]
mod tenant_role_tests {
    use super::*;

    #[test]
    fn test_reader_role_permissions() {
        let role = TenantRole::Reader;
        assert!(role.can_read());
        assert!(!role.can_control());
        assert!(!role.can_admin());
    }

    #[test]
    fn test_operator_role_permissions() {
        let role = TenantRole::Operator;
        assert!(role.can_read());
        assert!(role.can_control());
        assert!(!role.can_admin());
    }

    #[test]
    fn test_admin_role_permissions() {
        let role = TenantRole::Admin;
        assert!(role.can_read());
        assert!(role.can_control());
        assert!(role.can_admin());
    }

    #[test]
    fn test_role_serialization() {
        let role = TenantRole::Reader;
        let json = serde_json::to_string(&role).unwrap();
        assert_eq!(json, "\"reader\"");

        let deserialized: TenantRole = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, TenantRole::Reader);
    }

    #[test]
    fn test_all_roles_serialization_roundtrip() {
        let roles = vec![TenantRole::Reader, TenantRole::Operator, TenantRole::Admin];

        for role in roles {
            let json = serde_json::to_string(&role).unwrap();
            let deserialized: TenantRole = serde_json::from_str(&json).unwrap();
            assert_eq!(deserialized, role);
        }
    }

    #[test]
    fn test_role_equality() {
        assert_eq!(TenantRole::Reader, TenantRole::Reader);
        assert_eq!(TenantRole::Operator, TenantRole::Operator);
        assert_eq!(TenantRole::Admin, TenantRole::Admin);
        assert_ne!(TenantRole::Reader, TenantRole::Operator);
        assert_ne!(TenantRole::Operator, TenantRole::Admin);
    }
}

#[cfg(test)]
mod tenant_config_tests {
    use super::*;

    #[test]
    fn test_tenant_config_full() {
        let config = TenantConfig {
            tenant_id: "tenant-001".to_string(),
            name: "Test Tenant".to_string(),
            simulation_enabled: true,
            tick_interval_ms: Some(500),
            max_sensors: 100,
        };

        assert_eq!(config.tenant_id, "tenant-001");
        assert_eq!(config.name, "Test Tenant");
        assert!(config.simulation_enabled);
        assert_eq!(config.tick_interval_ms, Some(500));
        assert_eq!(config.max_sensors, 100);
    }

    #[test]
    fn test_tenant_config_defaults() {
        let json = r#"{
            "tenant_id": "t1",
            "name": "Tenant 1"
        }"#;

        let config: TenantConfig = serde_json::from_str(json).unwrap();
        assert_eq!(config.tenant_id, "t1");
        assert!(config.simulation_enabled); // Default true
        assert_eq!(config.tick_interval_ms, None); // Default None
        assert_eq!(config.max_sensors, 1000); // Default 1000
    }

    #[test]
    fn test_tenant_config_disabled_simulation() {
        let json = r#"{
            "tenant_id": "t2",
            "name": "Tenant 2",
            "simulation_enabled": false
        }"#;

        let config: TenantConfig = serde_json::from_str(json).unwrap();
        assert!(!config.simulation_enabled);
    }

    #[test]
    fn test_tenant_config_serialization_roundtrip() {
        let config = TenantConfig {
            tenant_id: "test".to_string(),
            name: "Test".to_string(),
            simulation_enabled: true,
            tick_interval_ms: Some(1000),
            max_sensors: 500,
        };

        let json = serde_json::to_string(&config).unwrap();
        let deserialized: TenantConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.tenant_id, config.tenant_id);
        assert_eq!(deserialized.tick_interval_ms, config.tick_interval_ms);
    }

    #[test]
    fn test_tenant_config_clone() {
        let config = TenantConfig {
            tenant_id: "clone-test".to_string(),
            name: "Clone Test".to_string(),
            simulation_enabled: true,
            tick_interval_ms: Some(250),
            max_sensors: 50,
        };

        let cloned = config.clone();
        assert_eq!(cloned.tenant_id, config.tenant_id);
        assert_eq!(cloned.name, config.name);
    }
}

#[cfg(test)]
mod api_key_mapping_tests {
    use super::*;

    #[test]
    fn test_api_key_mapping() {
        let mapping = ApiKeyMapping {
            api_key: "secret-key-123".to_string(),
            tenant_id: "tenant-001".to_string(),
            role: TenantRole::Operator,
        };

        assert_eq!(mapping.api_key, "secret-key-123");
        assert_eq!(mapping.tenant_id, "tenant-001");
        assert_eq!(mapping.role, TenantRole::Operator);
    }

    #[test]
    fn test_api_key_mapping_serialization() {
        let mapping = ApiKeyMapping {
            api_key: "key-abc".to_string(),
            tenant_id: "tenant-abc".to_string(),
            role: TenantRole::Admin,
        };

        let json = serde_json::to_string(&mapping).unwrap();
        assert!(json.contains("key-abc"));
        assert!(json.contains("tenant-abc"));
        assert!(json.contains("admin"));

        let deserialized: ApiKeyMapping = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.api_key, mapping.api_key);
        assert_eq!(deserialized.role, TenantRole::Admin);
    }

    #[test]
    fn test_api_key_mapping_clone() {
        let mapping = ApiKeyMapping {
            api_key: "original-key".to_string(),
            tenant_id: "tenant-original".to_string(),
            role: TenantRole::Reader,
        };

        let cloned = mapping.clone();
        assert_eq!(cloned.api_key, mapping.api_key);
        assert_eq!(cloned.tenant_id, mapping.tenant_id);
    }
}

#[cfg(test)]
mod tenants_config_file_tests {
    use super::*;

    fn create_test_config_file() -> TenantsConfigFile {
        let mut tenants = HashMap::new();
        tenants.insert(
            "tenant-1".to_string(),
            TenantConfig {
                tenant_id: "tenant-1".to_string(),
                name: "Tenant One".to_string(),
                simulation_enabled: true,
                tick_interval_ms: None,
                max_sensors: 1000,
            },
        );
        tenants.insert(
            "tenant-2".to_string(),
            TenantConfig {
                tenant_id: "tenant-2".to_string(),
                name: "Tenant Two".to_string(),
                simulation_enabled: false,
                tick_interval_ms: Some(2000),
                max_sensors: 500,
            },
        );

        let api_keys = vec![
            ApiKeyMapping {
                api_key: "key-1".to_string(),
                tenant_id: "tenant-1".to_string(),
                role: TenantRole::Admin,
            },
            ApiKeyMapping {
                api_key: "key-2".to_string(),
                tenant_id: "tenant-1".to_string(),
                role: TenantRole::Reader,
            },
            ApiKeyMapping {
                api_key: "key-3".to_string(),
                tenant_id: "tenant-2".to_string(),
                role: TenantRole::Operator,
            },
        ];

        TenantsConfigFile { api_keys, tenants }
    }

    #[test]
    fn test_config_file_structure() {
        let config = create_test_config_file();
        assert_eq!(config.api_keys.len(), 3);
        assert_eq!(config.tenants.len(), 2);
    }

    #[test]
    fn test_config_file_tenant_lookup() {
        let config = create_test_config_file();
        let tenant_1 = config.tenants.get("tenant-1");
        assert!(tenant_1.is_some());
        assert_eq!(tenant_1.unwrap().name, "Tenant One");

        let tenant_2 = config.tenants.get("tenant-2");
        assert!(tenant_2.is_some());
        assert!(!tenant_2.unwrap().simulation_enabled);
    }

    #[test]
    fn test_config_file_nonexistent_tenant() {
        let config = create_test_config_file();
        let nonexistent = config.tenants.get("nonexistent");
        assert!(nonexistent.is_none());
    }

    #[test]
    fn test_config_file_serialization() {
        let config = create_test_config_file();
        let json = serde_json::to_string(&config).unwrap();
        assert!(json.contains("api_keys"));
        assert!(json.contains("tenants"));
        assert!(json.contains("tenant-1"));

        let deserialized: TenantsConfigFile = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.api_keys.len(), config.api_keys.len());
        assert_eq!(deserialized.tenants.len(), config.tenants.len());
    }

    #[test]
    fn test_config_file_from_json() {
        let json = r#"{
            "api_keys": [
                {"api_key": "test-key", "tenant_id": "test-tenant", "role": "admin"}
            ],
            "tenants": {
                "test-tenant": {
                    "tenant_id": "test-tenant",
                    "name": "Test Tenant"
                }
            }
        }"#;

        let config: TenantsConfigFile = serde_json::from_str(json).unwrap();
        assert_eq!(config.api_keys.len(), 1);
        assert_eq!(config.tenants.len(), 1);
        assert_eq!(config.api_keys[0].role, TenantRole::Admin);
    }

    #[test]
    fn test_multiple_keys_per_tenant() {
        let config = create_test_config_file();
        let tenant_1_keys: Vec<_> = config
            .api_keys
            .iter()
            .filter(|k| k.tenant_id == "tenant-1")
            .collect();
        assert_eq!(tenant_1_keys.len(), 2);
    }
}

#[cfg(test)]
mod tenant_context_tests {
    use super::*;

    #[test]
    fn test_tenant_context_creation() {
        let context = TenantContext::new("tenant-123".to_string(), TenantRole::Operator);
        assert_eq!(context.tenant_id, "tenant-123");
        assert_eq!(context.role, TenantRole::Operator);
    }

    #[test]
    fn test_tenant_context_permissions() {
        let reader_context = TenantContext::new("t1".to_string(), TenantRole::Reader);
        assert!(reader_context.role.can_read());
        assert!(!reader_context.role.can_control());

        let operator_context = TenantContext::new("t2".to_string(), TenantRole::Operator);
        assert!(operator_context.role.can_read());
        assert!(operator_context.role.can_control());

        let admin_context = TenantContext::new("t3".to_string(), TenantRole::Admin);
        assert!(admin_context.role.can_admin());
    }

    #[test]
    fn test_tenant_context_clone() {
        let context = TenantContext::new("original".to_string(), TenantRole::Admin);
        let cloned = context.clone();
        assert_eq!(cloned.tenant_id, context.tenant_id);
        assert_eq!(cloned.role, context.role);
    }

    #[test]
    fn test_tenant_context_with_different_roles() {
        let roles = vec![TenantRole::Reader, TenantRole::Operator, TenantRole::Admin];

        for role in roles {
            let context = TenantContext::new("test".to_string(), role);
            assert_eq!(context.role, role);
        }
    }
}

#[cfg(test)]
mod tenant_edge_cases {
    use super::*;

    #[test]
    fn test_empty_tenant_id() {
        let config = TenantConfig {
            tenant_id: "".to_string(),
            name: "Empty ID Tenant".to_string(),
            simulation_enabled: true,
            tick_interval_ms: None,
            max_sensors: 1000,
        };
        assert_eq!(config.tenant_id, "");
    }

    #[test]
    fn test_unicode_tenant_name() {
        let config = TenantConfig {
            tenant_id: "unicode-tenant".to_string(),
            name: "テスト企業 🏭".to_string(),
            simulation_enabled: true,
            tick_interval_ms: None,
            max_sensors: 1000,
        };

        let json = serde_json::to_string(&config).unwrap();
        let deserialized: TenantConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.name, "テスト企業 🏭");
    }

    #[test]
    fn test_zero_max_sensors() {
        let config = TenantConfig {
            tenant_id: "zero-sensors".to_string(),
            name: "Zero Sensors Tenant".to_string(),
            simulation_enabled: true,
            tick_interval_ms: None,
            max_sensors: 0,
        };
        assert_eq!(config.max_sensors, 0);
    }

    #[test]
    fn test_very_small_tick_interval() {
        let config = TenantConfig {
            tenant_id: "fast-tick".to_string(),
            name: "Fast Tick Tenant".to_string(),
            simulation_enabled: true,
            tick_interval_ms: Some(1), // 1ms
            max_sensors: 100,
        };
        assert_eq!(config.tick_interval_ms, Some(1));
    }

    #[test]
    fn test_large_tick_interval() {
        let config = TenantConfig {
            tenant_id: "slow-tick".to_string(),
            name: "Slow Tick Tenant".to_string(),
            simulation_enabled: true,
            tick_interval_ms: Some(60000), // 1 minute
            max_sensors: 100,
        };
        assert_eq!(config.tick_interval_ms, Some(60000));
    }

    #[test]
    fn test_special_characters_in_api_key() {
        let mapping = ApiKeyMapping {
            api_key: "key-with-special!@#$%^&*()".to_string(),
            tenant_id: "tenant".to_string(),
            role: TenantRole::Reader,
        };

        let json = serde_json::to_string(&mapping).unwrap();
        let deserialized: ApiKeyMapping = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.api_key, "key-with-special!@#$%^&*()");
    }
}
