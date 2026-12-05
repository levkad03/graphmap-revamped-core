use fixedbitset::FixedBitSet;
use graphmap_core::{alt::alt_path, dijkstra::shortest_path, graph::Graph, landmarks::Landmarks};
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

#[test]
#[ignore = "needs data/ from scripts/export_graph.py"]
fn lower_bound_is_admissible_on_real_graph() {
    let g = Graph::from_csv(Path::new("data")).unwrap();
    let lm = Landmarks::select(&g, 8, 0);
    let cases: Vec<Case> = csv::Reader::from_path("data/cases.csv")
        .unwrap()
        .deserialize()
        .collect::<Result<_, _>>()
        .unwrap();

    for c in cases {
        let bound = lm.lower_bound(c.src, c.dst);
        assert!(bound <= c.dist_cm, "{} -> {}", c.src, c.dst);
    }
}

#[test]
#[ignore = "needs data/ from scripts/export_graph.py"]
fn alt_matches_networkx_reference() {
    let g = Graph::from_csv(Path::new("data")).unwrap();
    let lm = Landmarks::select(&g, 8, 0);
    let cases: Vec<Case> = csv::Reader::from_path("data/cases.csv")
        .unwrap()
        .deserialize()
        .collect::<Result<_, _>>()
        .unwrap();
    let nothing_blocked = FixedBitSet::new();

    for c in cases {
        let route = alt_path(&g, &lm, c.src, c.dst, &nothing_blocked).unwrap();
        assert_eq!(route.dist_cm, c.dist_cm, "{} -> {}", c.src, c.dst);

        // ALT must explore less of the graph than plain Dijkstra
        let dijkstra = shortest_path(&g, c.src, c.dst, &nothing_blocked).unwrap();
        assert!(
            route.settled < dijkstra.settled,
            "{} -> {}: alt settled {}, dijkstra {}",
            c.src,
            c.dst,
            route.settled,
            dijkstra.settled
        );
    }
}
