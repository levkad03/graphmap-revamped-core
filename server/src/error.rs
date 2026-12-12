use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

/// Everything that can go wrong with a route request, with a clear message for the client.
#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("need at least 2 points, got {0}")]
    TooFewPoints(usize),

    #[error("point {index} ({lat}, {lon}) is {distance_km:.1} km from the nearest road")]
    PointOffGraph {
        index: usize,
        lat: f32,
        lon: f32,
        distance_km: f32,
    },

    #[error("point {index} is inside a threat zone")]
    PointInThreat { index: usize },

    #[error("no route between point {from} and point {to}")]
    NoRoute { from: usize, to: usize },
}

impl ApiError {
    fn status(&self) -> StatusCode {
        match self {
            ApiError::NoRoute { .. } => StatusCode::NOT_FOUND,
            _ => StatusCode::UNPROCESSABLE_ENTITY,
        }
    }

    /// Stable machine-readable code, so the frontend does not have to parse messages.
    fn code(&self) -> &'static str {
        match self {
            ApiError::TooFewPoints(_) => "too_few_points",
            ApiError::PointOffGraph { .. } => "point_off_graph",
            ApiError::PointInThreat { .. } => "point_in_threat",
            ApiError::NoRoute { .. } => "no_route",
        }
    }
}

#[derive(Serialize)]
struct ErrorBody {
    error: &'static str,
    message: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = ErrorBody {
            error: self.code(),
            message: self.to_string(),
        };
        (self.status(), Json(body)).into_response()
    }
}
