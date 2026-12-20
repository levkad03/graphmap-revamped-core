use std::path::Path;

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

#[derive(Deserialize)]
struct GeometryRow {
    u: u32,
    v: u32,
    points: String,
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
    /// Inner points (lat, lon) of edge e: geom[geom_first[e]..geom_first[e+1]]
    /// Empty range = straight edge.
    pub geom_first: Vec<u32>,
    pub geom: Vec<(f32, f32)>,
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

        // edges
        let edges: Vec<EdgeRow> = csv::Reader::from_path(dir.join("edges.csv"))?
            .deserialize()
            .collect::<Result<_, _>>()?;

        let edges = edges.into_iter().map(|e| (e.u, e.v, e.length_cm)).collect();

        let mut graph = Self::from_edges(lat, lon, osm_id, edges);

        // geometry.csv is optional: without it every edge is a straight line.
        let geometry = dir.join("geometry.csv");
        if geometry.exists() {
            graph.load_geometry(&geometry)?;
        }
        Ok(graph)
    }

    fn load_geometry(&mut self, path: &Path) -> Result<(), Box<dyn Error>> {
        let mut per_edge = vec![Vec::new(); self.num_edges()];

        for row in csv::Reader::from_path(path)?.deserialize() {
            let row: GeometryRow = row?;
            let e = self
                .edge_index(row.u, row.v)
                .ok_or_else(|| format!("geometry.csv: no edge {} -> {}", row.u, row.v))?;
            per_edge[e] = parse_points(&row.points)?;
        }

        // Same CSR trick as for edges: prefix sums of lengths, then one flat array.
        let mut geom_first = Vec::with_capacity(per_edge.len() + 1);
        geom_first.push(0);
        for points in &per_edge {
            geom_first.push(geom_first.last().unwrap() + points.len() as u32);
        }

        self.geom_first = geom_first;
        self.geom = per_edge.concat();
        Ok(())
    }

    /// Build CSR from a list of edges (u, v, length_cm).
    pub fn from_edges(
        lat: Vec<f32>,
        lon: Vec<f32>,
        osm_id: Vec<u64>,
        mut edges: Vec<(u32, u32, u32)>,
    ) -> Self {
        let n = lat.len();
        // CSR needs edges grouped by source node. Callers may pass them unsorted
        // (`reversed()` does), and the CSV script's order is not trusted either.
        edges.sort_unstable_by_key(|&(u, v, _)| (u, v));

        // Count outgoing edges for each node, then prefix sums.
        let mut first_out = vec![0u32; n + 1];
        for &(u, _, _) in &edges {
            first_out[u as usize + 1] += 1;
        }

        for i in 0..n {
            first_out[i + 1] += first_out[i];
        }

        let m = edges.len();
        let head = edges.iter().map(|&(_, v, _)| v).collect();
        let weight = edges.iter().map(|&(_, _, w)| w).collect();

        Self {
            first_out,
            head,
            weight,
            lat,
            lon,
            osm_id,
            geom_first: vec![0; m + 1],
            geom: Vec::new(),
        }
    }

    /// The same graph, but with reversed edges: u -> v becomes v -> u.
    /// Running Dijkstra’s algorithm on this graph, starting from L, yields the distances d(x, L) from all nodes TO L.
    pub fn reversed(&self) -> Self {
        let mut edges = Vec::with_capacity(self.num_edges());
        for u in 0..self.num_nodes() as u32 {
            for (v, w) in self.out_edges(u) {
                edges.push((v, u, w));
            }
        }
        Self::from_edges(
            self.lat.clone(),
            self.lon.clone(),
            self.osm_id.clone(),
            edges,
        )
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

    /// Index of the edge u -> v. Among parallel edges, the shortest one,
    /// which is the one Dijkstra and ALT use.
    pub fn edge_index(&self, u: u32, v: u32) -> Option<usize> {
        let start = self.first_out[u as usize] as usize;
        let end = self.first_out[u as usize + 1] as usize;
        (start..end)
            .filter(|&e| self.head[e] == v)
            .min_by_key(|&e| self.weight[e])
    }

    /// Inner points (lat, lon) of edge e, without its end nodes.
    pub fn edge_points(&self, e: usize) -> &[(f32, f32)] {
        &self.geom[self.geom_first[e] as usize..self.geom_first[e + 1] as usize]
    }

    /// Full line (lat, lon) of a path given as nodes: each node,
    /// with the road shape between consecutive nodes.
    pub fn path_geometry(&self, path: &[u32]) -> Vec<(f32, f32)> {
        let node = |v: u32| (self.lat[v as usize], self.lon[v as usize]);

        let mut line = Vec::new();
        if let Some(&first) = path.first() {
            line.push(node(first));
        }
        for pair in path.windows(2) {
            let (u, v) = (pair[0], pair[1]);
            let e = self
                .edge_index(u, v)
                .expect("path uses an edge that is not in the graph");
            line.extend_from_slice(self.edge_points(e));
            line.push(node(v));
        }
        line
    }
}

/// Parses "lat lon;lat lon;..." from geometry.csv.
fn parse_points(s: &str) -> Result<Vec<(f32, f32)>, Box<dyn Error>> {
    s.split(';')
        .map(|p| {
            let (lat, lon) = p
                .split_once(' ')
                .ok_or_else(|| format!("bad point {p:?}"))?;
            Ok((lat.parse()?, lon.parse()?))
        })
        .collect()
}
