//! Authentication middleware

use crate::config::TenantRegistry;
use crate::models::{TenantContext, TenantRole};
use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::Response,
};

/// API key authentication middleware
pub async fn auth_middleware(
    tenant_registry: TenantRegistry,
    default_tenant_id: String,
    mut request: Request,
    next: Next,
) -> Result<Response, (StatusCode, String)> {
    // Check if auth is required
    if !tenant_registry.requires_auth() {
        // No auth required, use default tenant
        let context = TenantContext::new(default_tenant_id, TenantRole::Admin);
        request.extensions_mut().insert(context);
        return Ok(next.run(request).await);
    }

    // Get API key from header first, then fallback to query parameter (for SSE)
    let api_key = request
        .headers()
        .get("X-API-Key")
        .and_then(|v| v.to_str().ok())
        .map(String::from)
        .or_else(|| {
            // Try to get from query parameter (needed for EventSource/SSE)
            request
                .uri()
                .query()
                .and_then(|q| {
                    url::form_urlencoded::parse(q.as_bytes())
                        .find(|(key, _)| key == "api_key")
                        .map(|(_, value)| value.to_string())
                })
        })
        .ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                "Missing X-API-Key header".to_string(),
            )
        })?;

    // Look up tenant
    let (tenant_id, role) = tenant_registry
        .lookup_by_api_key(&api_key)
        .ok_or_else(|| (StatusCode::UNAUTHORIZED, "Invalid API key".to_string()))?;

    // Add tenant context to request extensions
    let context = TenantContext::new(tenant_id, role);
    request.extensions_mut().insert(context);

    Ok(next.run(request).await)
}
