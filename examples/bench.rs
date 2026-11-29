use std::hint::black_box;
use std::path::Path;
use std::time::Instant;

use fixedbitset::FixedBitSet;
use graphmap_core::{dijkstra::shortest_path, graph::Graph};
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

    let cases: Vec<Case> = csv::Reader::from_path("data/cases.csv")
        .unwrap()
        .deserialize()
        .collect::<Result<_, _>>()
        .unwrap();

    let nothing_blocked = FixedBitSet::new();

    let (mut rust_ms, mut py_ms) = (0.0, 0.0);
    for c in &cases {
        let t = Instant::now();
        let route = shortest_path(&g, c.src, c.dst, &nothing_blocked).unwrap();
        rust_ms += t.elapsed().as_secs_f64() * 1000.0;
        py_ms += c.python_ms;
        black_box(route); // so that compiler do not throw it away
    }

    let k = cases.len() as f64;
    println!(
        "dijkstra avg: rust {:.2} ms, networkx {:.2} ms, x{:.0}",
        rust_ms / k,
        py_ms / k,
        py_ms / rust_ms
    );
}
