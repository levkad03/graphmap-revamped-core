use std::sync::Arc;
use std::time::Instant;

use axum::{Json, extract::State};
use graphmap_core::{alt::alt_path, dijkstra::shortest_path};
use serde::{Deserialize, Serialize};

use crate::error::ApiError;
use crate::state::AppState;

/// A point farther than this from any graph node is rejected.
const MAX_SNAP_KM: f32 = 5.0;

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
) -> Result<Json<RouteResponse>, ApiError> {
    if req.points.len() < 2 {
        return Err(ApiError::TooFewPoints(req.points.len()));
    }
    let started = Instant::now();

    let blocked = state.threats.blocked_nodes(&req.threats);

    let mut stops = Vec::with_capacity(req.points.len());
    for (index, &(lat, lon)) in req.points.iter().enumerate() {
        let (node, distance_km) = state.nodes.nearest_with_distance(lat, lon);
        if distance_km > MAX_SNAP_KM {
            return Err(ApiError::PointOffGraph {
                index,
                lat,
                lon,
                distance_km,
            });
        }
        if blocked.contains(node as usize) {
            return Err(ApiError::PointInThreat { index });
        }
        stops.push(node);
    }

    let mut nodes = vec![stops[0]];
    let mut dist_cm: u64 = 0;
    let mut settled = 0;

    for (i, pair) in stops.windows(2).enumerate() {
        let (s, t) = (pair[0], pair[1]);
        let segment = match req.algorithm {
            Algorithm::Alt => alt_path(&state.graph, &state.landmarks, s, t, &blocked),
            Algorithm::Dijkstra => shortest_path(&state.graph, s, t, &blocked),
        }
        .ok_or(ApiError::NoRoute { from: i, to: i + 1 })?;

        dist_cm += segment.dist_cm as u64;
        settled += segment.settled;
        // The first node of a segment is the last node of the previous one
        nodes.extend_from_slice(&segment.nodes[1..]);
    }

    // Road shape between nodes, flipped to GeoJSON [lon, lat] order
    let coordinates = state
        .graph
        .path_geometry(&nodes)
        .into_iter()
        .map(|(lat, lon)| [lon, lat])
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
