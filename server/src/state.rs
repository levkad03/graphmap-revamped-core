use std::error::Error;
use std::path::Path;

use graphmap_core::{graph::Graph, landmarks::Landmarks, spatial::NodeIndex, threats::ThreatIndex};

/// Everything the handlers need. Built once at startup, read-only afterwards.
pub struct AppState {
    pub graph: Graph,
    pub landmarks: Landmarks,
    pub nodes: NodeIndex,
    pub threats: ThreatIndex,
}

impl AppState {
    pub fn load(data_dir: &Path) -> Result<Self, Box<dyn Error>> {
        let graph = Graph::from_csv(data_dir)?;
        let landmarks = Landmarks::select(&graph, 8, 0);
        let nodes = NodeIndex::new(&graph);
        let threats = ThreatIndex::new(&graph);
        Ok(Self {
            graph,
            landmarks,
            nodes,
            threats,
        })
    }
}
