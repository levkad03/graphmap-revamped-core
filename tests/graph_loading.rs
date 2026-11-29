use std::path::Path;

use graphmap_core::graph::Graph;

#[test]
#[ignore = "needs data/ from scripts/export_graph.py"]
fn loads_exported_graph() {
    let g = Graph::from_csv(Path::new("data")).expect("firstly run scripts/export_graph.py");

    assert_eq!(g.num_nodes(), 57_121);
    assert_eq!(g.num_edges(), 129_147);
    assert_eq!(g.first_out.len(), g.num_nodes() + 1);
    assert_eq!(*g.first_out.last().unwrap() as usize, g.num_edges());

    // Every edge of strongly connected component has at least one outgoing edge.
    for v in 0..g.num_nodes() as u32 {
        assert!(
            g.out_edges(v).next().is_some(),
            "node {v} has no outgoing edges"
        );
    }
}
