use std::vec;

use fixedbitset::FixedBitSet;
use geo::{BoundingRect, Contains, Coord, LineString, Point, Polygon};
use rstar::{AABB, RTree, primitives::GeomWithData};

use crate::graph::Graph;

/// A node position [lon, lat] with the node index attached.
type NodePoint = GeomWithData<[f32; 2], u32>;

/// R-Tree over node coordinates for "which nodes are inside this rectangle" queries.
pub struct ThreatIndex {
    tree: RTree<NodePoint>,
    num_nodes: usize,
}

impl ThreatIndex {
    pub fn new(g: &Graph) -> Self {
        let points = (0..g.num_nodes())
            .map(|v| GeomWithData::new([g.lon[v], g.lat[v]], v as u32))
            .collect();
        Self {
            tree: RTree::bulk_load(points),
            num_nodes: g.num_nodes(),
        }
    }

    /// Nodes inside any ot the polygons. Vertices are (lat, lon), as the frontend sends them.
    pub fn blocked_nodes(&self, polygons: &[Vec<(f32, f32)>]) -> FixedBitSet {
        let mut blocked = FixedBitSet::with_capacity(self.num_nodes);

        for ring in polygons {
            if ring.len() < 3 {
                continue; // not a polygon
            }

            // geo works in (x, y) = (lon, lat)
            let coords: Vec<Coord<f32>> = ring
                .iter()
                .map(|&(lat, lon)| Coord { x: lon, y: lat })
                .collect();
            let polygon = Polygon::new(LineString::from(coords), vec![]);

            // 1. cheap: nodes inside the polygon's bounding box (R-Tree)
            let Some(rect) = polygon.bounding_rect() else {
                continue;
            };

            let bbox =
                AABB::from_corners([rect.min().x, rect.min().y], [rect.max().x, rect.max().y]);

            // 2. exact: point-in-polygon only for those candidates
            for p in self.tree.locate_in_envelope(bbox) {
                let [lon, lat] = *p.geom();
                if polygon.contains(&Point::new(lon, lat)) {
                    blocked.insert(p.data as usize);
                }
            }
        }
        blocked
    }
}
