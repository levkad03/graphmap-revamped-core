use std::hint::black_box;
use std::path::Path;
use std::time::Instant;

use fixedbitset::FixedBitSet;
use graphmap_core::spatial::NodeIndex;
use graphmap_core::{alt::alt_path, dijkstra::shortest_path, graph::Graph, landmarks::Landmarks};
use serde::Deserialize;

#[derive(Deserialize)]
struct Case {
    src: u32,
    dst: u32,
    python_ms: f64,
}

fn main() {
    let t0 = Instant::now();
    let g = Graph::from_csv(Path::new("data")).unwrap();
    println!("load: {:.0} ms", t0.elapsed().as_secs_f64() * 1000.0);

    let t = Instant::now();
    let index = NodeIndex::new(&g);
    println!(
        "node index build: {:.1} ms",
        t.elapsed().as_secs_f64() * 1000.0
    );

    // 10,000 points in a 100x100 grid across Ukraine
    let points: Vec<(f32, f32)> = (0..10_000)
        .map(|i| {
            let lat = 44.5 + (i % 100) as f32 * 0.072;
            let lon = 22.5 + (i / 100) as f32 * 0.16;
            (lat, lon)
        })
        .collect();

    let t = Instant::now();
    for &(lat, lon) in &points {
        black_box(index.nearest(lat, lon));
    }
    println!(
        "nearest avg: {:.2} µs",
        t.elapsed().as_secs_f64() * 1e6 / points.len() as f64
    );

    let cases: Vec<Case> = csv::Reader::from_path("data/cases.csv")
        .unwrap()
        .deserialize()
        .collect::<Result<_, _>>()
        .unwrap();

    let t = Instant::now();
    let lm = Landmarks::select(&g, 8, 0);
    println!(
        "landmarks (8): {:.0} ms",
        t.elapsed().as_secs_f64() * 1000.0
    );

    let nothing_blocked = FixedBitSet::new();

    let (mut dij_ms, mut alt_ms, mut py_ms) = (0.0, 0.0, 0.0);
    let (mut dij_settled, mut alt_settled) = (0u64, 0u64);
    for c in &cases {
        let t = Instant::now();
        let route = shortest_path(&g, c.src, c.dst, &nothing_blocked).unwrap();
        dij_ms += t.elapsed().as_secs_f64() * 1000.0;
        dij_settled += route.settled as u64;
        black_box(route);

        let t = Instant::now();
        let route = alt_path(&g, &lm, c.src, c.dst, &nothing_blocked).unwrap();
        alt_ms += t.elapsed().as_secs_f64() * 1000.0;
        alt_settled += route.settled as u64;
        black_box(route);

        py_ms += c.python_ms;
    }

    let k = cases.len() as f64;
    println!("networkx dijkstra: {:.2} ms", py_ms / k);
    println!(
        "rust dijkstra:     {:.2} ms, settled {:.0}",
        dij_ms / k,
        dij_settled as f64 / k
    );
    println!(
        "rust alt:          {:.2} ms, settled {:.0}",
        alt_ms / k,
        alt_settled as f64 / k
    );
}
