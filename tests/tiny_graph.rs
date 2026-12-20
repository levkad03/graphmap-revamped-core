use std::path::Path;

use fixedbitset::FixedBitSet;
use graphmap_core::{
    alt::alt_path,
    dijkstra::{distances_from, shortest_path},
    graph::Graph,
    landmarks::Landmarks,
};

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

#[test]
fn reversed_graph_flips_edges() {
    let r = tiny().reversed();
    // edges into node 2: 0->2 (500), 1->2 (100), 4->2 (30)
    let into_2: Vec<_> = r.out_edges(2).collect();
    assert_eq!(into_2, vec![(0, 500), (1, 100), (4, 30)]);

    // reversing twice gives back the original graph
    let (g, rr) = (tiny(), tiny().reversed().reversed());
    assert_eq!(
        (g.first_out, g.head, g.weight),
        (rr.first_out, rr.head, rr.weight)
    );
}

#[test]
fn distances_in_both_directions() {
    let g = tiny();
    const INF: u32 = u32::MAX;

    // d(0, x): from 0 to every node; node 5 is unreachable
    assert_eq!(distances_from(&g, 0), vec![0, 100, 180, 280, 150, INF]);

    // d(x, 0): from every node to 0, computed on the reversed graph
    // e.g. d(1, 0) = 280 via 1->4->2->3->0 (50 + 30 + 100 + 100)
    assert_eq!(
        distances_from(&g.reversed(), 0),
        vec![0, 280, 200, 100, 230, 100]
    );
}

#[test]
fn landmarks_are_picked_far_apart() {
    let lm = Landmarks::select(&tiny(), 2, 0);
    // from 0, node 5 is unreachable (INF), so it is "farthest" and picked first;
    // then 3 is farthest from both 0 and 5 (d = 280)
    assert_eq!(lm.nodes, vec![5, 3]);
}

#[test]
fn lower_bound_never_overestimates() {
    let g = tiny();
    let lm = Landmarks::select(&g, 3, 0);

    for s in 0..g.num_nodes() as u32 {
        let dist = distances_from(&g, s);
        for t in 0..g.num_nodes() as u32 {
            if dist[t as usize] == u32::MAX {
                continue; // no path, nothing to bound
            }
            assert!(
                lm.lower_bound(s, t) <= dist[t as usize],
                "bound {} > dist {} for {s} -> {t}",
                lm.lower_bound(s, t),
                dist[t as usize]
            );
        }
    }
}

#[test]
fn alt_matches_dijkstra_on_all_pairs() {
    let g = tiny();
    let lm = Landmarks::select(&g, 2, 0);
    let blocked_sets: [&[usize]; 3] = [&[], &[4], &[1, 4]];

    for nodes in blocked_sets {
        let b = blocked(nodes);
        for s in 0..6 {
            for t in 0..6 {
                let expected = shortest_path(&g, s, t, &b).map(|r| r.dist_cm);
                let actual = alt_path(&g, &lm, s, t, &b).map(|r| r.dist_cm);
                assert_eq!(actual, expected, "{s} -> {t}, blocked {nodes:?}");
            }
        }
    }
}

#[test]
fn loads_edge_geometry() {
    let g = tiny();
    let e = g.edge_index(1, 4).unwrap();
    assert_eq!(g.edge_points(e), &[(50.03, 30.11), (50.05, 30.12)]);
    // 0 -> 1 is not in geometry.csv, so it is straight
    assert!(g.edge_points(g.edge_index(0, 1).unwrap()).is_empty());
    assert_eq!(g.edge_index(1, 0), None);
}

#[test]
fn path_geometry_inserts_road_shape_between_nodes() {
    let g = tiny();
    // 0 -> 1 -> 4 -> 2 -> 3, the shortest path from 0 to 3
    let line = g.path_geometry(&[0, 1, 4, 2, 3]);
    assert_eq!(
        line,
        vec![
            (50.0, 30.0),   // node 0
            (50.0, 30.1),   // node 1
            (50.03, 30.11), // 1 -> 4 shape
            (50.05, 30.12),
            (50.05, 30.15), // node 4
            (50.0, 30.2),   // node 2
            (50.05, 30.21), // 2 -> 3 shape
            (50.1, 30.2),   // node 3
        ]
    );
}

#[test]
fn path_geometry_of_single_node_and_empty_path() {
    let g = tiny();
    assert_eq!(g.path_geometry(&[3]), vec![(50.1, 30.2)]);
    assert!(g.path_geometry(&[]).is_empty());
}

#[test]
fn reversed_graph_has_no_geometry() {
    let r = tiny().reversed();
    assert!(r.geom.is_empty());
    assert_eq!(r.geom_first.len(), r.num_edges() + 1);
}
