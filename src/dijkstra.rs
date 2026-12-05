use crate::graph::Graph;
use fixedbitset::FixedBitSet;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::vec;

pub struct Route {
    pub dist_cm: u32,
    pub nodes: Vec<u32>,
    /// How many nodes were taken from the heap: how much of the graph was explored.
    pub settled: u32,
}

/// Shortest path s -> t, not entering the nodes from `blocked`,
/// Empty `FixedBitSet::new()` = nothing is blocked
/// (`contains` out of range returns false).
pub fn shortest_path(g: &Graph, s: u32, t: u32, blocked: &FixedBitSet) -> Option<Route> {
    let n = g.num_nodes();
    let mut dist = vec![u32::MAX; n];
    let mut parent = vec![u32::MAX; n];
    let mut heap = BinaryHeap::new();
    let mut settled = 0;

    dist[s as usize] = 0;
    heap.push(Reverse((0u32, s)));

    while let Some(Reverse((d, v))) = heap.pop() {
        // Outdated entry in the heap: a shorter path was found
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
                heap.push(Reverse((nd, w)));
            }
        }
    }
    None
}

/// Traverse the `parent` pointers from `t` back to `s`, then reverse the result.
pub(crate) fn unpack_path(parent: &[u32], s: u32, t: u32) -> Vec<u32> {
    let mut path = vec![t];
    let mut v = t;
    while v != s {
        v = parent[v as usize];
        path.push(v);
    }
    path.reverse();
    path
}

/// Distances from s to all of the nodes. u32::MAX = unreachable.
pub fn distances_from(g: &Graph, s: u32) -> Vec<u32> {
    let mut dist = vec![u32::MAX; g.num_nodes()];
    let mut heap = BinaryHeap::new();
    dist[s as usize] = 0;
    heap.push(Reverse((0u32, s)));

    while let Some(Reverse((d, v))) = heap.pop() {
        if d > dist[v as usize] {
            continue;
        }
        for (w, len) in g.out_edges(v) {
            let nd = d + len;
            if nd < dist[w as usize] {
                dist[w as usize] = nd;
                heap.push(Reverse((nd, w)));
            }
        }
    }
    dist
}
