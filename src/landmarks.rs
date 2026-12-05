use crate::dijkstra::distances_from;
use crate::graph::Graph;

/// Landmarks for ALT: for each landmark L the distances
/// fwd[i][x] = d(L_i, x) and bwd[i][x] = d(x, L_i).
pub struct Landmarks {
    pub nodes: Vec<u32>,
    pub fwd: Vec<Vec<u32>>,
    pub bwd: Vec<Vec<u32>>,
}

impl Landmarks {
    /// Farthest selection. The first landmark is the node farthest from `start`,
    /// each next one is the node farthest from the closest already chosen landmark.
    /// Expects a strongly connected graph (unreachable nodes get picked first).
    pub fn select(g: &Graph, k: usize, start: u32) -> Self {
        let rev = g.reversed();
        let mut nodes = Vec::with_capacity(k);
        let mut fwd = Vec::with_capacity(k);
        let mut bwd = Vec::with_capacity(k);

        // closest[x] = distance to x from the nearest of: `start` and chosen landmarks
        let mut closest = distances_from(g, start);

        for _ in 0..k {
            let next = farthest(&closest);
            let f = distances_from(g, next);
            let b = distances_from(&rev, next);

            for (c, &d) in closest.iter_mut().zip(&f) {
                *c = (*c).min(d);
            }

            nodes.push(next);
            fwd.push(f);
            bwd.push(b);
        }

        Self { nodes, fwd, bwd }
    }

    /// Lower bound of d(v, t). Never overestimates, so A* stays exact.
    pub fn lower_bound(&self, v: u32, t: u32) -> u32 {
        let (v, t) = (v as usize, t as usize);
        self.fwd
            .iter()
            .zip(&self.bwd)
            .map(|(f, b)| {
                let a = f[t].saturating_sub(f[v]); // d(L,t) - d(L,v) <= d(v,t)
                let c = b[v].saturating_sub(b[t]); // d(v,L) - d(t,L) <= d(v,t)
                a.max(c)
            })
            .max()
            .unwrap_or(0)
    }
}

/// Index of the largest value.
fn farthest(dist: &[u32]) -> u32 {
    (0..dist.len() as u32)
        .max_by_key(|&x| dist[x as usize])
        .unwrap()
}
