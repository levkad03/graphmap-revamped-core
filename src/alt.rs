use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::vec;

use fixedbitset::FixedBitSet;

use crate::dijkstra::{Route, unpack_path};
use crate::graph::Graph;
use crate::landmarks::Landmarks;

/// A* with ALT lower bounds. Same result as `shortest_path`, but explores
/// fewer nodes: the heap is ordered by d(s, v) + lower_bound(v, t).
pub fn alt_path(g: &Graph, lm: &Landmarks, s: u32, t: u32, blocked: &FixedBitSet) -> Option<Route> {
    let n = g.num_nodes();
    let mut dist = vec![u32::MAX; n];
    let mut parent = vec![u32::MAX; n];
    let mut heap = BinaryHeap::new();
    let mut settled = 0;

    dist[s as usize] = 0;
    // (estimate of full path, distance so far, node)
    heap.push(Reverse((lm.lower_bound(s, t), 0u32, s)));

    while let Some(Reverse((_, d, v))) = heap.pop() {
        if d > dist[v as usize] {
            continue;
        }
        settled += 1;

        if v == t {
            return Some(Route {
                dist_cm: d,
                nodes: unpack_path(&parent, s, t),
                settled,
            });
        }
        for (w, len) in g.out_edges(v) {
            if blocked.contains(w as usize) {
                continue;
            }
            let nd = d + len;
            if nd < dist[w as usize] {
                dist[w as usize] = nd;
                parent[w as usize] = v;
                let estimate = nd.saturating_add(lm.lower_bound(w, t));
                heap.push(Reverse((estimate, nd, w)));
            }
        }
    }
    None
}
