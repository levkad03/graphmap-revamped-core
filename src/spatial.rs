use kiddo::{ImmutableKdTree, SquaredEuclidean};

use crate::graph::Graph;

/// lat/lon in degrees -> a point on a unit sphere.
/// The closest point in terms of a straight line in 3D is the same as the closest point along a great-circle arc.
pub fn to_xyz(lat: f32, lon: f32) -> [f32; 3] {
    let (lat, lon) = (lat.to_radians(), lon.to_radians());
    [lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin()]
}

/// Index for nearest node search.
pub struct NodeIndex {
    tree: ImmutableKdTree<f32, 3>,
}

impl NodeIndex {
    pub fn new(g: &Graph) -> Self {
        let points: Vec<[f32; 3]> = g
            .lat
            .iter()
            .zip(&g.lon)
            .map(|(&lat, &lon)| to_xyz(lat, lon))
            .collect();

        // item in the tree = position of a point in a cross-section = node number
        let tree = ImmutableKdTree::new_from_slice(&points).expect("graph has no nodes");

        Self { tree }
    }

    pub fn nearest(&self, lat: f32, lon: f32) -> u32 {
        self.tree
            .query(&to_xyz(lat, lon))
            .nearest_one::<SquaredEuclidean<f32>>()
            .execute()
            .item
    }
}
