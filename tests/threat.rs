use std::path::Path;

use fixedbitset::FixedBitSet;
use geo::{Contains, Coord, LineString, Point, Polygon};
use graphmap_core::{dijkstra::shortest_path, graph::Graph, threats::ThreatIndex};

fn tiny() -> Graph {
    Graph::from_csv(Path::new("tests/fixtures/tiny")).unwrap()
}

fn ones(set: &FixedBitSet) -> Vec<usize> {
    set.ones().collect()
}

#[test]
fn polygon_blocks_nodes_inside() {
    let index = ThreatIndex::new(&tiny());

    // small square around node 4 (50.05, 30.15)
    let around_4 = vec![
        (50.04, 30.14),
        (50.04, 30.16),
        (50.06, 30.16),
        (50.06, 30.14),
    ];
    assert_eq!(ones(&index.blocked_nodes(&[around_4])), vec![4]);

    // bigger square covering node 1 (50.0, 30.1) and node 4
    let around_1_and_4 = vec![
        (49.98, 30.08),
        (49.98, 30.17),
        (50.07, 30.17),
        (50.07, 30.08),
    ];
    assert_eq!(ones(&index.blocked_nodes(&[around_1_and_4])), vec![1, 4]);
}

#[test]
fn route_goes_around_threat() {
    let g = tiny();
    let index = ThreatIndex::new(&g);
    let around_4 = vec![
        (50.04, 30.14),
        (50.04, 30.16),
        (50.06, 30.16),
        (50.06, 30.14),
    ];

    let blocked = index.blocked_nodes(&[around_4]);
    let r = shortest_path(&g, 0, 2, &blocked).unwrap();
    // without the threat: 0 -> 1 -> 4 -> 2 (180)
    assert_eq!((r.dist_cm, r.nodes), (200, vec![0, 1, 2]));
}

#[test]
fn degenerate_input_blocks_nothing() {
    let index = ThreatIndex::new(&tiny());
    assert!(index.blocked_nodes(&[]).is_clear());
    // two points are a line, not a polygon
    assert!(
        index
            .blocked_nodes(&[vec![(50.0, 30.0), (50.1, 30.1)]])
            .is_clear()
    );
}

#[test]
#[ignore = "needs data/ from scripts/export_graph.py"]
fn matches_brute_force_on_real_graph() {
    let g = Graph::from_csv(Path::new("data")).unwrap();
    let index = ThreatIndex::new(&g);

    // hexagon around Kyiv, ~0.3° radius
    let hexagon: Vec<(f32, f32)> = (0..6)
        .map(|i| {
            let a = i as f32 * std::f32::consts::PI / 3.0;
            (50.45 + 0.3 * a.sin(), 30.52 + 0.45 * a.cos())
        })
        .collect();

    // slow reference: check every node
    let coords: Vec<Coord<f32>> = hexagon
        .iter()
        .map(|&(lat, lon)| Coord { x: lon, y: lat })
        .collect();
    let polygon = Polygon::new(LineString::from(coords), vec![]);
    let brute: Vec<usize> = (0..g.num_nodes())
        .filter(|&v| polygon.contains(&Point::new(g.lon[v], g.lat[v])))
        .collect();

    let fast = ones(&index.blocked_nodes(&[hexagon]));
    assert!(!fast.is_empty(), "hexagon around Kyiv must contain nodes");
    assert_eq!(fast, brute);
}
