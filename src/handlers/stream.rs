//! Server-Sent Events (SSE) handler for live updates

use crate::models::TenantContext;
use crate::state::AppState;
use axum::{
    extract::State,
    response::sse::{Event, Sse},
    Extension,
};
use futures::stream::{Stream, StreamExt};
use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;
use tokio_stream::wrappers::BroadcastStream;

/// SSE stream for latest sensor updates
/// GET /api/stream/latest
pub async fn stream_latest(
    State(state): State<Arc<AppState>>,
    Extension(tenant): Extension<TenantContext>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, (axum::http::StatusCode, String)> {
    let engine = state.get_engine(&tenant.tenant_id).await.ok_or_else(|| {
        (
            axum::http::StatusCode::NOT_FOUND,
            "Tenant not found or simulation not configured".to_string(),
        )
    })?;

    let receiver = engine.subscribe();
    let stream = BroadcastStream::new(receiver);

    let sse_stream = stream.filter_map(|result| async move {
        match result {
            Ok(update) => {
                let json = serde_json::to_string(&update).ok()?;
                Some(Ok(Event::default().data(json).event("sensor_update")))
            }
            Err(_) => None, // Skip lagged messages
        }
    });

    Ok(Sse::new(sse_stream).keep_alive(
        axum::response::sse::KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("keep-alive"),
    ))
}
