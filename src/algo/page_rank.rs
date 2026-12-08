use alloc::{vec, vec::Vec};

#[cfg(feature = "rayon")]
use rayon::prelude::*;

use super::UnitMeasure;
use crate::visit::{EdgeRef, IntoEdges, NodeCount, NodeIndexable};

/// Page Rank algorithm.
///
/// Computes the ranks of every node in a graph using the [Page Rank algorithm][pr].
///
/// # Arguments
/// * `graph`: a directed graph.
/// * `damping_factor`: a value in range `0.0 <= damping_factor <= 1.0`.
/// * `nb_iter`: number of iterations of the main loop.
///
/// # Returns
/// * A `Vec` mapping each node index to its rank.
///
/// # Panics
/// * The damping factor should be a measure (like `f32` or `f64`) between 0 and 1 (0 and 1 included). Otherwise, it panics.
/// * The node indices must be **compact**: `node_bound() == node_count()`. This
///   implementation indexes nodes densely as `0..node_count()`, which is only
///   valid when no node has been removed (i.e. the live indices form the
///   contiguous range `0..node_count()`). A graph with a removed node in the
///   middle (e.g. a `StableGraph` whose node 1 was removed) has `node_bound() >
///   node_count()` and is rejected with a panic. Supporting such graphs would
///   require changing the public trait bounds, so it is deferred to the next
///   release; see the note in issue #960.
///
/// # Complexity
/// * Time complexity: **O(n(|V| + |E|))**.
/// * Auxiliary space: **O(|V| + |E|)**.
///
/// where **n** is the number of iterations, **|V|** the number of vertices (i.e nodes) and **|E|**
/// the number of edges.
///
/// [pr]: https://en.wikipedia.org/wiki/PageRank
///
/// # Example
/// ```rust
/// use petgraph::{Graph, algo::page_rank};
/// let mut g: Graph<(), usize> = Graph::new();
/// assert_eq!(page_rank(&g, 0.5_f64, 1), vec![]); // empty graphs have no node ranks.
/// let a = g.add_node(());
/// let b = g.add_node(());
/// let c = g.add_node(());
/// let d = g.add_node(());
/// let e = g.add_node(());
/// g.extend_with_edges(&[(0, 1), (0, 3), (1, 2), (1, 3)]);
/// // With the following dot representation.
/// //digraph {
/// //    0 [ label = "()" ]
/// //    1 [ label = "()" ]
/// //    2 [ label = "()" ]
/// //    3 [ label = "()" ]
/// //    4 [ label = "()" ]
/// //    0 -> 1 [ label = "0.0" ]
/// //    0 -> 3 [ label = "0.0" ]
/// //    1 -> 2 [ label = "0.0" ]
/// //    1 -> 3 [ label = "0.0" ]
/// //}
/// let damping_factor = 0.7_f32;
/// let number_iterations = 10;
/// let output_ranks = page_rank(&g, damping_factor, number_iterations);
/// let expected_ranks = vec![0.15048909, 0.20316027, 0.22159518, 0.27426637, 0.15048909];
/// for (got, want) in output_ranks.iter().zip(&expected_ranks) {
///     assert!((got - want).abs() < 1e-6);
/// }
/// ```
#[track_caller]
pub fn page_rank<G, D>(graph: G, damping_factor: D, nb_iter: usize) -> Vec<D>
where
    G: NodeCount + IntoEdges + NodeIndexable,
    D: UnitMeasure + Copy,
{
    let node_count = graph.node_count();
    if node_count == 0 {
        return vec![];
    }
    assert!(
        D::zero() <= damping_factor && damping_factor <= D::one(),
        "Damping factor should be between 0 et 1."
    );
    // The recurrence below indexes nodes densely as 0..node_count(), which is
    // only valid for graphs with compact indices (no removed nodes). A removed
    // node leaves a hole, so node_bound() > node_count(); reject it up front
    // rather than index out of bounds later.
    assert_eq!(
        graph.node_bound(),
        node_count,
        "page_rank: noncompact node indices ({} live of {} slots) \u{2014} a graph with a \
         removed node is not supported on this release; see the `# Panics` docs",
        node_count,
        graph.node_bound()
    );
    let nb = D::from_usize(node_count);

    // Incoming adjacency lists, built in one pass over the edges.
    let mut incoming: Vec<Vec<usize>> = alloc::vec![alloc::vec::Vec::new(); node_count];
    let mut out_degrees = alloc::vec![D::zero(); node_count];
    for edge in graph.edge_references() {
        let source = graph.to_index(edge.source());
        let target = graph.to_index(edge.target());
        incoming[target].push(source);
        out_degrees[source] = out_degrees[source] + D::one();
    }

    let mut ranks = alloc::vec![D::one() / nb; node_count];
    let teleport = (D::one() - damping_factor) / nb;

    for _ in 0..nb_iter {
        // Redistribute the rank of dangling nodes (no out-edges) uniformly.
        let mut dangling = D::zero();
        for i in 0..node_count {
            if out_degrees[i] == D::zero() {
                dangling = dangling + ranks[i];
            }
        }
        let dangling_share = damping_factor * dangling / nb;

        let mut next = alloc::vec![teleport + dangling_share; node_count];
        for (v, slot) in next.iter_mut().enumerate() {
            let mut incoming_sum = D::zero();
            for &w in &incoming[v] {
                incoming_sum = incoming_sum + damping_factor * ranks[w] / out_degrees[w];
            }
            *slot = *slot + incoming_sum;
        }
        // Normalize so the ranks sum to one.
        let sum = next.iter().copied().fold(D::zero(), |acc, r| acc + r);
        if sum != D::zero() {
            for r in next.iter_mut() {
                *r = *r / sum;
            }
        }
        ranks = next;
    }
    ranks
}

/// Parallel Page Rank algorithm.
///
/// Computes the same ranks as [`page_rank`] but parallelises the main loop
/// over the nodes using rayon. The recurrence is identical, so the two
/// functions agree to within the chosen tolerance.
///
/// # Panics
/// As in [`page_rank`]: the damping factor must be a measure in `[0, 1]` and
/// the node indices must be compact (`node_bound() == node_count()`).
#[cfg(feature = "rayon")]
pub fn parallel_page_rank<G, D>(
    graph: G,
    damping_factor: D,
    nb_iter: usize,
    tol: Option<D>,
) -> Vec<D>
where
    G: NodeCount + IntoEdges + NodeIndexable + core::marker::Sync,
    D: UnitMeasure + Copy + core::marker::Send + core::marker::Sync,
{
    let node_count = graph.node_count();
    if node_count == 0 {
        return vec![];
    }
    assert!(
        D::zero() <= damping_factor && damping_factor <= D::one(),
        "Damping factor should be between 0 et 1."
    );
    let mut tolerance = D::default_tol();
    if let Some(_tol) = tol {
        tolerance = _tol;
    }
    // Same compact-index requirement as `page_rank` (see its `# Panics`).
    assert_eq!(
        graph.node_bound(),
        node_count,
        "parallel_page_rank: noncompact node indices ({} live of {} slots) \u{2014} a graph with \
         a removed node is not supported on this release; see the `# Panics` docs",
        node_count,
        graph.node_bound()
    );
    let nb = D::from_usize(node_count);

    // Incoming adjacency lists, built in one pass over the edges.
    let mut incoming: Vec<Vec<usize>> = alloc::vec![alloc::vec::Vec::new(); node_count];
    let mut out_degrees = alloc::vec![D::zero(); node_count];
    for edge in graph.edge_references() {
        let source = graph.to_index(edge.source());
        let target = graph.to_index(edge.target());
        incoming[target].push(source);
        out_degrees[source] = out_degrees[source] + D::one();
    }

    let mut ranks: Vec<D> = (0..node_count)
        .into_par_iter()
        .map(|_| D::one() / nb)
        .collect();
    let teleport = (D::one() - damping_factor) / nb;

    for _ in 0..nb_iter {
        // Redistribute the rank of dangling nodes (no out-edges) uniformly.
        let mut dangling = D::zero();
        for i in 0..node_count {
            if out_degrees[i] == D::zero() {
                dangling = dangling + ranks[i];
            }
        }
        let dangling_share = damping_factor * dangling / nb;

        let mut next: Vec<D> = (0..node_count)
            .into_par_iter()
            .map(|v| {
                let mut incoming_sum = D::zero();
                for &w in &incoming[v] {
                    incoming_sum = incoming_sum + damping_factor * ranks[w] / out_degrees[w];
                }
                teleport + dangling_share + incoming_sum
            })
            .collect();
        // Normalize so the ranks sum to one (mirrors the serial version).
        let sum = next.iter().copied().fold(D::zero(), |acc, r| acc + r);
        if sum != D::zero() {
            for r in next.iter_mut() {
                *r = *r / sum;
            }
        }
        let squared_norm_2 = next
            .par_iter()
            .zip(&ranks)
            .map(|(new, old)| (*new - *old) * (*new - *old))
            .sum::<D>();
        if squared_norm_2 <= tolerance {
            return ranks;
        } else {
            ranks = next;
        }
    }
    ranks
}
