use std::path::Path;

use fixedbitset::FixedBitSet;
use graphmap_core::{dijkstra::shortest_path, graph::Graph};

fn tiny() -> Graph {
    Graph::from_csv(Path::new("tests/fixtures/tiny")).unwrap()
}

fn blocked(nodes: &[usize]) -> FixedBitSet {
    let mut set = FixedBitSet::with_capacity(6);
    for &v in nodes {
        set.insert(v);
    }
    set
}

#[test]
fn builds_csr() {
    let g = tiny();
    assert_eq!(g.num_nodes(), 6);
    assert_eq!(g.num_edges(), 8);
    assert_eq!(g.first_out, vec![0, 2, 4, 5, 6, 7, 8]);
    let from_1: Vec<_> = g.out_edges(1).collect();
    assert_eq!(from_1, vec![(2, 100), (4, 50)]);
}

#[test]
fn detour_beats_direct_edge() {
    let r = shortest_path(&tiny(), 0, 2, &FixedBitSet::new()).unwrap();
    assert_eq!((r.dist_cm, r.nodes), (180, vec![0, 1, 4, 2]));
}

#[test]
fn respects_one_way_edges() {
    // 2 -> 0 only around through 3
    let r = shortest_path(&tiny(), 2, 0, &FixedBitSet::new()).unwrap();
    assert_eq!((r.dist_cm, r.nodes), (200, vec![2, 3, 0]));
}

#[test]
fn avoids_blocked_nodes() {
    let g = tiny();

    let r = shortest_path(&g, 0, 2, &blocked(&[4])).unwrap();
    assert_eq!((r.dist_cm, r.nodes), (200, vec![0, 1, 2]));

    let r = shortest_path(&g, 0, 2, &blocked(&[1, 4])).unwrap();
    assert_eq!((r.dist_cm, r.nodes), (500, vec![0, 2]));
}

#[test]
fn same_start_and_target() {
    let r = shortest_path(&tiny(), 3, 3, &FixedBitSet::new()).unwrap();
    assert_eq!((r.dist_cm, r.nodes), (0, vec![3]));
}

#[test]
fn unreachable_target_returns_none() {
    // no edge leads into node 5
    assert!(shortest_path(&tiny(), 0, 5, &FixedBitSet::new()).is_none());
}
