use graphmap_core::graph::Graph;
use graphmap_core::spatial::{NodeIndex, to_xyz};
use std::path::Path;

fn tiny() -> Graph {
    Graph::from_csv(Path::new("tests/fixtures/tiny")).unwrap()
}

#[test]
fn node_is_nearest_to_itself() {
    let g = tiny();
    let index = NodeIndex::new(&g);
    for v in 0..g.num_nodes() {
        assert_eq!(index.nearest(g.lat[v], g.lon[v]), v as u32);
    }
}

#[test]
fn finds_nearest_to_arbitrary_point() {
    let index = NodeIndex::new(&tiny());
    // рядом с узлом 4 (50.05, 30.15)
    assert_eq!(index.nearest(50.04, 30.14), 4);
}

/// Slow reference implementation: iterate through all nodes.
fn brute_force(g: &Graph, lat: f32, lon: f32) -> u32 {
    let q = to_xyz(lat, lon);
    let dist2 = |v: u32| {
        let p = to_xyz(g.lat[v as usize], g.lon[v as usize]);
        (0..3).map(|i| (p[i] - q[i]).powi(2)).sum::<f32>()
    };
    (0..g.num_nodes() as u32)
        .min_by(|&a, &b| dist2(a).total_cmp(&dist2(b)))
        .unwrap()
}

#[test]
#[ignore = "needs data/ from scripts/export_graph.py"]
fn matches_brute_force_on_real_graph() {
    let g = Graph::from_csv(Path::new("data")).unwrap();
    let index = NodeIndex::new(&g);

    // сетка 20x20 точек по всей Украине
    for i in 0..20 {
        for j in 0..20 {
            let lat = 44.5 + i as f32 * 0.38;
            let lon = 22.5 + j as f32 * 0.85;
            assert_eq!(
                index.nearest(lat, lon),
                brute_force(&g, lat, lon),
                "({lat}, {lon})"
            );
        }
    }
}

#[test]
fn reports_distance_to_nearest_node() {
    let index = NodeIndex::new(&tiny());

    // exactly on node 0
    let (node, km) = index.nearest_with_distance(50.0, 30.0);
    assert_eq!(node, 0);
    assert!(km < 0.01, "{km}");

    // 0.01° of latitude south of node 0 is ~1.11 km
    let (node, km) = index.nearest_with_distance(49.99, 30.0);
    assert_eq!(node, 0);
    assert!((km - 1.11).abs() < 0.01, "{km}");
}
