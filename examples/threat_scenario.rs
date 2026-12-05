use std::hint::black_box;
use std::path::Path;
use std::time::Instant;

use fixedbitset::FixedBitSet;
use graphmap_core::{
    alt::alt_path, dijkstra::shortest_path, graph::Graph, landmarks::Landmarks, spatial::NodeIndex,
    threats::ThreatIndex,
};

fn main() {
    let g = Graph::from_csv(Path::new("data")).unwrap();
    let nodes = NodeIndex::new(&g);
    let threats = ThreatIndex::new(&g);
    let lm = Landmarks::select(&g, 8, 0);

    // points as they would come from the map
    let kharkiv = nodes.nearest(49.99, 36.23);
    let lviv = nodes.nearest(49.84, 24.03);

    // hexagon around Kyiv, same as in tests/threats.rs
    let kyiv_zone: Vec<(f32, f32)> = (0..6)
        .map(|i| {
            let a = i as f32 * std::f32::consts::PI / 3.0;
            (50.45 + 0.3 * a.sin(), 30.52 + 0.45 * a.cos())
        })
        .collect();

    let free = alt_path(&g, &lm, kharkiv, lviv, &FixedBitSet::new()).unwrap();

    let t = Instant::now();
    let blocked = threats.blocked_nodes(std::slice::from_ref(&kyiv_zone));
    let block_us = t.elapsed().as_secs_f64() * 1e6;

    let t = Instant::now();
    let alt = alt_path(&g, &lm, kharkiv, lviv, &blocked).unwrap();
    let alt_ms = t.elapsed().as_secs_f64() * 1000.0;

    let t = Instant::now();
    let dij = shortest_path(&g, kharkiv, lviv, &blocked).unwrap();
    let dij_ms = t.elapsed().as_secs_f64() * 1000.0;

    let through_zone = free.nodes.iter().any(|&v| blocked.contains(v as usize));
    println!(
        "free route:     {:.1} km, goes through zone: {through_zone}",
        free.dist_cm as f64 / 1e5
    );

    println!(
        "blocked nodes:  {} in {:.0} µs",
        blocked.count_ones(..),
        block_us
    );
    println!("detour route:   {:.1} km", alt.dist_cm as f64 / 1e5);
    println!("alt:            {:.2} ms, settled {}", alt_ms, alt.settled);
    println!("dijkstra:       {:.2} ms, settled {}", dij_ms, dij.settled);

    black_box((alt, dij));
}
