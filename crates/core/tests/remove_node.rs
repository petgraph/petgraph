#![cfg(feature = "test-utils")]

extern crate alloc;

use alloc::vec::Vec;

use petgraph_core::{
    graph::EditableGraph,
    utils::test_graphs::{directed::DirectedTestGraph, undirected::UndirectedTestGraph},
};

macro_rules! test_remove_node {
    ($test_name:ident, $graph:ident, $graph_trait:ident, $directed:expr) => {
        #[test]
        fn $test_name() {
            use petgraph_core::graph::$graph_trait;

            // Enumerate all small graphs with self-loops and no parallel edges.
            // Use fewer nodes under Miri to keep exhaustive testing affordable.
            let node_count = if cfg!(miri) { 2 } else { 3 };
            let endpoints: Vec<_> = (0..node_count)
                .flat_map(|source| (0..node_count).map(move |target| (source, target)))
                .filter(|&(source, target)| $directed || source <= target)
                .collect();

            for configuration in 0..1_usize << endpoints.len() {
                for removed in 0..node_count {
                    let mut graph = $graph::<usize, usize>::new();
                    let nodes: Vec<_> = (0..node_count)
                        .map(|data| EditableGraph::add_node(&mut graph, data).unwrap())
                        .collect();
                    let mut expected_edges = Vec::new();
                    for (data, &(source, target)) in endpoints.iter().enumerate() {
                        if configuration & (1 << data) == 0 {
                            continue;
                        }
                        EditableGraph::add_edge(&mut graph, nodes[source], nodes[target], data)
                            .unwrap();
                        expected_edges.push((data, source, target));
                    }

                    assert_eq!(
                        EditableGraph::remove_node(&mut graph, nodes[removed]).unwrap(),
                        removed,
                    );
                    expected_edges
                        .retain(|&(_, source, target)| source != removed && target != removed);

                    // Compare data rather than IDs, allowing a backend to move
                    // surviving nodes or edges when an earlier node is removed.
                    let mut actual_nodes: Vec<_> = graph.nodes().map(|node| *node.data).collect();
                    actual_nodes.sort_unstable();
                    assert_eq!(
                        actual_nodes,
                        (0..node_count)
                            .filter(|&node| node != removed)
                            .collect::<Vec<_>>()
                    );
                    assert_eq!(graph.node_count(), node_count - 1);
                    assert_eq!(graph.edge_count(), expected_edges.len());

                    let mut actual_edges: Vec<_> = graph
                        .edges()
                        .map(|edge| {
                            let mut source = *graph.node(edge.source).unwrap().data;
                            let mut target = *graph.node(edge.target).unwrap().data;
                            if !$directed && source > target {
                                core::mem::swap(&mut source, &mut target);
                            }
                            (*edge.data, source, target)
                        })
                        .collect();
                    actual_edges.sort_unstable();
                    assert_eq!(
                        actual_edges, expected_edges,
                        "configuration {configuration}, removed {removed}"
                    );
                }
            }
        }
    };
}

test_remove_node!(
    directed_node_removal,
    DirectedTestGraph,
    DirectedGraph,
    true
);
test_remove_node!(
    undirected_node_removal,
    UndirectedTestGraph,
    UndirectedGraph,
    false
);
