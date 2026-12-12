mod cors;
mod error;
mod route;
mod state;
#[cfg(test)]
mod tests;

use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use axum::{
    Json, Router,
    extract::State,
    routing::{get, post},
};
use serde::Serialize;
use tower_http::cors::CorsLayer;

use state::AppState;

async fn health() -> &'static str {
    "ok"
}

#[derive(Serialize)]
struct Info {
    nodes: usize,
    edges: usize,
    landmarks: usize,
}

async fn info(State(state): State<Arc<AppState>>) -> Json<Info> {
    Json(Info {
        nodes: state.graph.num_nodes(),
        edges: state.graph.num_edges(),
        landmarks: state.landmarks.nodes.len(),
    })
}

/// All routes. Separate from `main` so tests can build the same router.
fn app(state: Arc<AppState>, cors: CorsLayer) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/info", get(info))
        .route("/route", post(route::find_route))
        .layer(cors)
        .with_state(state)
}

#[tokio::main]
async fn main() {
    let data_dir = std::env::var("GRAPHMAP_DATA").unwrap_or_else(|_| "data".to_string());

    let t = Instant::now();
    let state = AppState::load(Path::new(&data_dir)).expect("failed to load graph data");
    println!(
        "loaded {} nodes, {} edges in {:.0} ms",
        state.graph.num_nodes(),
        state.graph.num_edges(),
        t.elapsed().as_secs_f64() * 1000.0
    );

    let origins = std::env::var("GRAPHMAP_CORS_ORIGINS")
        .unwrap_or_else(|_| cors::DEFAULT_ORIGINS.to_string());
    let cors = cors::layer(&origins).expect("invalid origin in GRAPHMAP_CORS_ORIGINS");
    println!("CORS origins: {origins}");

    let app = app(Arc::new(state), cors);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("listening on http://{}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
