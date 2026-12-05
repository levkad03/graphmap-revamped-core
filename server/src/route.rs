use std::time::Instant;
use std::{sync::Arc, vec};

use axum::{Json, extract::State, http::StatusCode};
use graphmap_core::{alt::alt_path, dijkstra::shortest_path};
use serde::{Deserialize, Serialize};

use crate::state::AppState;

#[derive(Deserialize, Default, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Algorithm {
    #[default]
    Alt,
    Dijkstra,
}

#[derive(Deserialize)]
pub struct RouteRequest {
    /// Start, intermediate points, end. Each point is [lat, lon].
    pub points: Vec<(f32, f32)>,
    /// Threat polygons, vertices as [lat, lon].
    #[serde(default)]
    pub threats: Vec<Vec<(f32, f32)>>,
    #[serde(default)]
    pub algorithm: Algorithm,
}

#[derive(Serialize)]
pub struct RouteResponse {
    pub distance_km: f64,
    pub geometry: LineString,
    pub stats: Stats,
}

/// GeoJSON LineString. Coordinates are [lon, lat], as GeoJSON requires.
#[derive(Serialize)]
pub struct LineString {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub coordinates: Vec<[f32; 2]>,
}

#[derive(Serialize)]
pub struct Stats {
    pub settled: u32,
    pub blocked_nodes: usize,
    pub time_ms: f64,
}

pub async fn find_route(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RouteRequest>,
) -> Result<Json<RouteResponse>, (StatusCode, String)> {
    if req.points.len() < 2 {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "need at least 2 points".to_string(),
        ));
    }
    let started = Instant::now();

    let blocked = state.threats.blocked_nodes(&req.threats);
    let stops: Vec<u32> = req
        .points
        .iter()
        .map(|&(lat, lon)| state.nodes.nearest(lat, lon))
        .collect();

    let mut nodes = vec![stops[0]];
    let mut dist_cm: u64 = 0;
    let mut settled = 0;

    for pair in stops.windows(2) {
        let (s, t) = (pair[0], pair[1]);
        let segment = match req.algorithm {
            Algorithm::Alt => alt_path(&state.graph, &state.landmarks, s, t, &blocked),
            Algorithm::Dijkstra => shortest_path(&state.graph, s, t, &blocked),
        }
        .ok_or((
            StatusCode::NOT_FOUND,
            "no route between the points".to_string(),
        ))?;

        dist_cm += segment.dist_cm as u64;
        settled += segment.settled;
        // The first node of a segment is the last node of the previous one
        nodes.extend_from_slice(&segment.nodes[1..]);
    }

    let coordinates = nodes
        .iter()
        .map(|&v| [state.graph.lon[v as usize], state.graph.lat[v as usize]])
        .collect();

    Ok(Json(RouteResponse {
        distance_km: dist_cm as f64 / 100_000.0,
        geometry: LineString {
            kind: "LineString",
            coordinates,
        },
        stats: Stats {
            settled,
            blocked_nodes: blocked.count_ones(..),
            time_ms: started.elapsed().as_secs_f64() * 1000.0,
        },
    }))
}
