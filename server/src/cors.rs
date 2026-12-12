use axum::http::{HeaderValue, Method, header, header::InvalidHeaderValue};
use tower_http::cors::{AllowOrigin, CorsLayer};

/// Origins allowed when `GRAPHMAP_CORS_ORIGINS` is not set: the Vite dev server.
pub const DEFAULT_ORIGINS: &str = "http://localhost:5173";

/// CORS for the frontend. `origins` is a comma-separated list,
/// e.g. "http://localhost:5173,https://graphmap.example".
pub fn layer(origins: &str) -> Result<CorsLayer, InvalidHeaderValue> {
    let origins = origins
        .split(',')
        .map(str::trim)
        .filter(|o| !o.is_empty())
        .map(HeaderValue::from_str)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([header::CONTENT_TYPE]))
}
