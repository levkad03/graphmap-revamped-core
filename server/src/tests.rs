use std::path::Path;
use std::sync::{Arc, OnceLock};

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

use crate::state::AppState;
use crate::{app, cors};

/// The tiny 6-node graph from the core crate's fixtures, loaded once for all tests.
fn state() -> Arc<AppState> {
    static STATE: OnceLock<Arc<AppState>> = OnceLock::new();
    STATE
        .get_or_init(|| {
            let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/fixtures/tiny");
            Arc::new(AppState::load(&dir).expect("tiny fixture loads"))
        })
        .clone()
}

const FRONTEND: &str = "http://localhost:5173";

fn router() -> Router {
    app(state(), cors::layer(FRONTEND).unwrap())
}

/// Sends one request through the router (no TCP) and returns status + JSON body.
async fn send(req: Request<Body>) -> (StatusCode, Value) {
    let res = router().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, body)
}

async fn post_route(body: Value) -> (StatusCode, Value) {
    let req = Request::post("/route")
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    send(req).await
}

#[tokio::test]
async fn health_says_ok() {
    let res = router()
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&bytes[..], b"ok");
}

#[tokio::test]
async fn info_reports_graph_size() {
    let (status, body) = send(Request::get("/info").body(Body::empty()).unwrap()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["nodes"], 6);
    assert_eq!(body["edges"], 8);
}

#[tokio::test]
async fn route_takes_the_detour_with_both_algorithms() {
    // Node 0 -> node 3. Shortest: 0->1->4->2->3 = 100+50+30+100 = 280 cm.
    for algorithm in ["alt", "dijkstra"] {
        let (status, body) = post_route(json!({
            "points": [[50.0, 30.0], [50.1, 30.2]],
            "algorithm": algorithm,
        }))
        .await;
        assert_eq!(status, StatusCode::OK, "{algorithm}: {body}");
        assert_eq!(body["distance_km"], 0.0028, "{algorithm}");
        assert_eq!(body["geometry"]["type"], "LineString");
        // GeoJSON order is [lon, lat]
        assert_eq!(
            body["geometry"]["coordinates"],
            json!([
                [30.0, 50.0],
                [30.1, 50.0],
                [30.11, 50.03], // shape of 1 -> 4 from geometry.csv
                [30.12, 50.05],
                [30.15, 50.05],
                [30.2, 50.0],
                [30.21, 50.05], // shape of 2 -> 3
                [30.2, 50.1]
            ]),
            "{algorithm}"
        );
    }
}

#[tokio::test]
async fn too_few_points() {
    let (status, body) = post_route(json!({ "points": [[50.0, 30.0]] })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"], "too_few_points");
}

#[tokio::test]
async fn point_far_from_roads() {
    let (status, body) = post_route(json!({ "points": [[50.0, 30.0], [52.23, 21.01]] })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"], "point_off_graph");
}

#[tokio::test]
async fn point_inside_threat() {
    // Small square around node 3 (50.1, 30.2)
    let zone = [
        [50.09, 30.19],
        [50.09, 30.21],
        [50.11, 30.21],
        [50.11, 30.19],
    ];
    let (status, body) = post_route(json!({
        "points": [[50.0, 30.0], [50.1, 30.2]],
        "threats": [zone],
    }))
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"], "point_in_threat");
}

#[tokio::test]
async fn no_route_to_node_without_incoming_edges() {
    // Node 5 only has 5->0, nothing leads into it.
    let (status, body) = post_route(json!({ "points": [[50.0, 30.0], [50.2, 30.0]] })).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "no_route");
}

#[tokio::test]
async fn cors_preflight_allows_the_frontend() {
    // What the browser sends before a cross-origin POST with a JSON body.
    let req = Request::builder()
        .method(Method::OPTIONS)
        .uri("/route")
        .header(header::ORIGIN, FRONTEND)
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
        .header(header::ACCESS_CONTROL_REQUEST_HEADERS, "content-type")
        .body(Body::empty())
        .unwrap();
    let res = router().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let h = res.headers();
    assert_eq!(h[header::ACCESS_CONTROL_ALLOW_ORIGIN], FRONTEND);
    assert!(
        h[header::ACCESS_CONTROL_ALLOW_METHODS]
            .to_str()
            .unwrap()
            .contains("POST")
    );
}

#[tokio::test]
async fn cors_header_on_normal_response() {
    let req = Request::get("/info")
        .header(header::ORIGIN, FRONTEND)
        .body(Body::empty())
        .unwrap();
    let res = router().oneshot(req).await.unwrap();
    assert_eq!(res.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN], FRONTEND);
}

#[tokio::test]
async fn cors_rejects_unknown_origin() {
    let req = Request::get("/info")
        .header(header::ORIGIN, "https://evil.example")
        .body(Body::empty())
        .unwrap();
    let res = router().oneshot(req).await.unwrap();
    // The server still answers; the browser blocks the page from reading it.
    assert!(
        !res.headers()
            .contains_key(header::ACCESS_CONTROL_ALLOW_ORIGIN)
    );
}

#[test]
fn cors_origin_list_parsing() {
    assert!(cors::layer("http://localhost:5173, https://graphmap.example").is_ok());
    assert!(cors::layer("http://bad\norigin").is_err());
}
