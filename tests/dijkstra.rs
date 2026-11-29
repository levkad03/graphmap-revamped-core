use fixedbitset::FixedBitSet;
use graphmap_core::{dijkstra::shortest_path, graph::Graph};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
struct Case {
    src: u32,
    dst: u32,
    dist_cm: u32,
    // python_ms column serde just skips it
}

#[test]
#[ignore = "needs data/ from scripts/export_graph.py"]
fn matches_networkx_reference() {
    let g = Graph::from_csv(Path::new("data")).unwrap();
    let cases: Vec<Case> = csv::Reader::from_path("data/cases.csv")
        .unwrap()
        .deserialize()
        .collect::<Result<_, _>>()
        .unwrap();
    let nothing_blocked = FixedBitSet::new();

    for c in cases {
        let route = shortest_path(&g, c.src, c.dst, &nothing_blocked)
            .expect("in a strongly connected graph a path always exists");

        assert_eq!(route.dist_cm, c.dist_cm, "{} -> {}", c.src, c.dst);

        // Real path: from src to dst, all edges exist, sum of lengths = dist.
        assert_eq!(route.nodes.first(), Some(&c.src));
        assert_eq!(route.nodes.last(), Some(&c.dst));
        let sum: u32 = route
            .nodes
            .windows(2)
            .map(|p| {
                g.out_edges(p[0])
                    .find(|&(w, _)| w == p[1])
                    .expect("edge must exist")
                    .1
            })
            .sum();

        assert_eq!(sum, c.dist_cm);
    }
}
