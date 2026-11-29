use std::{assert_eq, path::Path};

use serde::Deserialize;
use std::error::Error;

#[derive(Deserialize)]
struct NodeRow {
    idx: u32,
    osm_id: u64,
    lat: f32,
    lon: f32,
}

#[derive(Deserialize)]
struct EdgeRow {
    u: u32,
    v: u32,
    length_cm: u32,
}

/// Road graph in CSR format.
/// Edges of the node v: indices first_out[v]..first_out[v + 1] in head and weight.
pub struct Graph {
    pub first_out: Vec<u32>,
    pub head: Vec<u32>,
    pub weight: Vec<u32>,
    pub lat: Vec<f32>,
    pub lon: Vec<f32>,
    pub osm_id: Vec<u64>,
}

impl Graph {
    pub fn from_csv(dir: &Path) -> Result<Self, Box<dyn Error>> {
        // nodes
        let mut lat = Vec::new();
        let mut lon = Vec::new();
        let mut osm_id = Vec::new();

        let mut reader = csv::Reader::from_path(dir.join("nodes.csv"))?;

        for row in reader.deserialize() {
            let row: NodeRow = row?;
            // Script writes nodes in the order, idx == row number.
            assert_eq!(
                row.idx as usize,
                lat.len(),
                "nodes.csv is not sorted by idx"
            );
            lat.push(row.lat);
            lon.push(row.lon);
            osm_id.push(row.osm_id);
        }
        let n = lat.len();

        // edges
        let mut edges: Vec<EdgeRow> = csv::Reader::from_path(dir.join("edges.csv"))?
            .deserialize()
            .collect::<Result<_, _>>()?;

        // Script already sorts edges, but we do not trust it.
        edges.sort_unstable_by_key(|e| (e.u, e.v));

        // Count outgoing edges for each node, then prefix sums.
        let mut first_out = vec![0u32; n + 1];
        for e in &edges {
            first_out[e.u as usize + 1] += 1;
        }

        for i in 0..n {
            first_out[i + 1] += first_out[i];
        }

        let head = edges.iter().map(|e| e.v).collect();
        let weight = edges.iter().map(|e| e.length_cm).collect();

        Ok(Self {
            first_out,
            head,
            weight,
            lat,
            lon,
            osm_id,
        })
    }

    pub fn num_nodes(&self) -> usize {
        self.lat.len()
    }

    pub fn num_edges(&self) -> usize {
        self.head.len()
    }

    /// Outgoing edges of node v as pairs (where, weight)
    pub fn out_edges(&self, v: u32) -> impl Iterator<Item = (u32, u32)> + '_ {
        let start = self.first_out[v as usize] as usize;
        let end = self.first_out[v as usize + 1] as usize;
        self.head[start..end]
            .iter()
            .copied()
            .zip(self.weight[start..end].iter().copied())
    }
}
