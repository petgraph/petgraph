#![cfg(all(feature = "matrix_graph", feature = "std"))]
#![forbid(unsafe_code)]

use petgraph::matrix_graph::{DiMatrix, MatrixGraph, NodeIndex};
use petgraph::Directed;
use std::collections::hash_map::RandomState;

#[test]
fn k1104_directed_growth_preserves_owned_edges() {
    let mut graph = DiMatrix::<(), String>::with_capacity(3);
    let a = graph.add_node(());
    let b = graph.add_node(());
    let c = graph.add_node(());
    graph.add_edge(b, a, "ba".to_owned());
    graph.add_edge(c, c, "cc".to_owned());

    let d = graph.add_node(());
    graph.add_edge(c, d, "cd".to_owned()); // Exact capacity 3 grows to 4.
    let e = graph.add_node(());
    graph.add_edge(d, e, "de".to_owned()); // Capacity 4 grows to 8.

    assert_eq!(graph.edge_count(), 4);
    assert_eq!(graph.edge_weight(b, a), "ba");
    assert_eq!(graph.edge_weight(c, c), "cc");
    assert_eq!(graph.edge_weight(c, d), "cd");
    assert_eq!(graph.edge_weight(d, e), "de");
    assert!(!graph.has_edge(a, b));
    assert_eq!(graph.node_count(), 5);
}

#[test]
fn k1104_legacy_non_live_indices_still_extend() {
    let mut graph = DiMatrix::<(), String>::default();
    let a = graph.add_node(());
    let b = graph.add_node(());
    graph.add_edge(a, b, "ab".to_owned());
    let absent = NodeIndex::new(5);
    assert_eq!(
        graph.add_or_update_edge(a, absent, "new".to_owned()),
        Ok(None)
    );
    assert_eq!(graph.node_count(), 2);
    assert!(!graph.has_node(absent));
    assert_eq!(graph.edge_weight(a, b), "ab");
    assert_eq!(graph.edge_weight(a, absent), "new");
    assert_eq!(graph.edge_count(), 2);
}

type WideGraph = MatrixGraph<(), (), RandomState, Directed, Option<()>, usize>;

#[test]
#[should_panic(expected = "adjacency matrix capacity overflow")]
fn k1104_checked_rounded_square_rejects_overflow() {
    let mut graph = WideGraph::default();
    let a = graph.add_node(());
    let b = graph.add_node(());
    graph.add_edge(a, b, ());
    let far = NodeIndex::new(1usize << (usize::BITS / 2 - 1));
    let _ = graph.add_or_update_edge(a, far, ());
}

#[test]
#[should_panic(expected = "node capacity overflow")]
fn k1104_checked_index_increment_rejects_overflow() {
    let mut graph = WideGraph::default();
    let a = graph.add_node(());
    let b = graph.add_node(());
    graph.add_edge(a, b, ());
    let _ = graph.add_or_update_edge(a, NodeIndex::new(usize::MAX), ());
}
