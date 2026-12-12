//! # `petgraph-dino`: **D**irected and undirected **in**dex-**o**ptimized graphs.
//!
//! A general-purpose, powerful and efficient [`GraphStorage`] implementation that is designed to
//! handle graphs with parallel edges and self-loops.
//!
//! ## Overview
//!
//! Graphs are a fundamental data structure in various domains, including, but not limited to,
//! network analysis, computational biology, and social network analysis.
//! This library is centered around the [`DinoStorage`] type, an implementation of the
//! [`GraphStorage`] trait from [`petgraph-core`](petgraph_core),
//! which offers powerful capabilities to manage both directed and undirected graphs with parallel
//! edges and self-loops.
//! Indices into the graph are stable and are managed by the graph itself, meaning that they cannot
//! be freely chosen by the user.
//! Convenient aliases are provided for directed and undirected graphs, namely [`DinoGraph`],
//! [`DiDinoGraph`] for directed graphs, and [`UnDinoGraph`] for undirected graphs.
//!
//! [`DiDinoGraph`], and by extension [`DinoStorage`], are general purpose implementations,
//! designed to cater to a wide range of graph-related applications and use cases.
//!
//! ## Features
//!
//! - **General-purpose**: [`DinoStorage`] is designed to cater to a wide range of graph-related
//!   applications and use cases.
//! - **Parallel edges**: [`DinoStorage`] supports parallel edges, i.e., multiple edges between the
//!   same pair of nodes.
//! - **Self-loops**: [`DinoStorage`] supports self-loops, i.e., edges that connect a node to
//!   itself.
//! - **Managed indices**: Indices into the graph are stable and are managed by the graph itself, so
//!   they cannot be freely chosen by the user.
//! - **Directed and undirected graphs**: [`DinoStorage`] supports both directed and undirected
//!   graphs.
//! - **Generational Arena**: Edges and nodes are stored in an generational arena modelled after the
//!   excellent [`alot`] crate, which offers stable indices for a minimal overhead of two bytes per
//!   entry.
//! - **Compressed Bitmaps**: Using roaring bitmaps, `petgraph-dino` is able to efficiently store a
//!   lookup of relationships and is able to query them in constant time, while using a minimal
//!   amount of memory.
//!
//! ## Usage
//!
//! Add this to your `Cargo.toml`:
//!
//! ```toml
//! [dependencies]
//! petgraph-dino = "0.1.0"
//! ```
//!
//! ## Examples
//!
//! ### Creating a graph
//!
//!
//! use petgraph_core::{
//!     Graph,
//!     edge::marker::{Directed, Undirected},
//! };
//! use petgraph_dino::{DiDinoGraph, DinoGraph, DinoStorage, UnDinoGraph};
//!
//! // when inserting nodes and edges the weights can be inferred, in this case we're not doing that
//! // so need to specify the types explicitly.
//!
//! let mut digraph = DiDinoGraph::<(), ()>::new();
//! // or:
//! let mut digraph = DinoGraph::<(), (), Directed>::new();
//! // or:
//! let mut digraph = Graph::<DinoStorage<(), (), Directed>>::new();
//!
//! let mut ungraph = UnDinoGraph::<(), ()>::new();
//! // or:
//! let mut ungraph = DinoGraph::<(), (), Undirected>::new();
//! // or:
//! let mut ungraph = Graph::<DinoStorage<(), (), Undirected>>::new();
//! 
//!
//! ### Inserting and removing nodes and edges
//!
//!
//! use petgraph_dino::DiDinoGraph;
//!
//! let mut graph = DiDinoGraph::new();
//!
//! let a = *graph.insert_node("A").id();
//! let b = *graph.insert_node("B").id();
//! let c = *graph.insert_node("C").id();
//!
//! let ab = *graph.insert_edge("A → B", &a, &b).id();
//! let bc = *graph.insert_edge("B → C", &b, &c).id();
//! let ca = *graph.insert_edge("C → A", &c, &a).id();
//!
//! assert_eq!(graph.num_nodes(), 3);
//! assert_eq!(graph.num_edges(), 3);
//!
//! assert_eq!(graph.remove_node(&a).unwrap().weight, "A");
//!
//! assert_eq!(graph.num_nodes(), 2);
//! assert_eq!(graph.num_edges(), 1);
//!
//!
//! ### Iterating over nodes and edges
// TODO
//!
#![warn(missing_docs)]
#![no_std]

// TODO: benchmark a linked-list based implementation (mirroring current `Graph` implementation)
//  & overhead
// Using such an approach would allow us to reduce heap allocations in favor of slower iteration
// speed.

extern crate alloc;

pub(crate) mod closure;
mod directed;
mod edge;
mod iter;
mod node;
pub(crate) mod slab;
// #[cfg(test)]
// mod tests;
// mod undirected;

use core::{
    convert::Infallible,
    error::Error,
    fmt::{Debug, Display},
};

use edge::DinoEdge;
use petgraph_core::graph::{Directed, EditableGraph, Graph, Undirected};

use crate::{
    __private::DinoGraphCommon,
    closure::Closures,
    edge::DinoEdgeId,
    node::{DinoNodeId, Node},
    slab::Slab,
};

/// Alias for a [`Graph`] that uses [`DinoStorage`] as its backing storage.
///
/// [`DinoGraph`] is a convenient alias for [`Graph`] that uses [`DinoStorage`] as its backing
/// storage.
///
/// It allows you to work with graphs supporting parallel edges and self-loops, and both directed
/// and undirected graphs.
///
/// # Type Parameters
///
/// - `N`: The type of the node weight.
/// - `E`: The type of the edge weight.
/// - `D`: The directionality of the graph, either [`Directed`] or [`Undirected`].
///
/// # Example
///
///
/// use petgraph_core::edge::marker::Directed;
/// use petgraph_dino::DinoGraph;
///
/// #[derive(Debug)]
/// struct Node;
///
/// #[derive(Debug)]
/// struct Edge;
///
/// type Graph = DinoGraph<Node, Edge, Directed>;
///
/// let mut graph = Graph::new();
///
/// let a = *graph.insert_node(Node).id();
/// let b = *graph.insert_node(Node).id();
///
/// let ab = *graph.insert_edge(Edge, &a, &b).id();
///
pub type OldDinoGraph<N, E, D> = DinoGraph<N, E, D>;

/// Alias for a directed [`Graph`] that uses [`DinoStorage`] as its backing storage.
///
/// [`DiDinoGraph`] is a convenient alias for a directed [`Graph`] that uses [`DinoStorage`] as
/// its backing storage.
///
/// It allows you to work with graphs supporting parallel edges and self-loops and directed edges
/// only.
///
/// # Type Parameters
///
/// - `N`: The type of the node weight.
/// - `E`: The type of the edge weight.
///
/// # Example
///
///
/// use petgraph_core::edge::marker::Directed;
/// use petgraph_dino::DiDinoGraph;
///
/// #[derive(Debug)]
/// struct Node;
///
/// #[derive(Debug)]
/// struct Edge;
///
/// type Graph = DiDinoGraph<Node, Edge>;
///
/// let mut graph = Graph::new();
///
/// let a = *graph.insert_node(Node).id();
/// let b = *graph.insert_node(Node).id();
///
/// let ab = *graph.insert_edge(Edge, &a, &b).id();
///
pub type DiDinoGraph<N, E> = DinoGraph<N, E, Directed>;

/// Alias for an undirected [`Graph`] that uses [`DinoStorage`] as its backing storage.
///
/// [`UnDinoGraph`] is a convenient alias for an undirected [`Graph`] that uses [`DinoStorage`]
/// as its backing storage.
///
/// It allows you to work with graphs supporting parallel edges and self-loops and undirected edges
/// only.
///
/// # Type Parameters
///
/// - `N`: The type of the node weight.
/// - `E`: The type of the edge weight.
///
/// # Example
///
///
/// use petgraph_core::edge::marker::Directed;
/// use petgraph_dino::UnDinoGraph;
///
/// #[derive(Debug)]
/// struct Node;
///
/// #[derive(Debug)]
/// struct Edge;
///
/// type Graph = UnDinoGraph<Node, Edge>;
///
/// let mut graph = Graph::new();
///
/// let a = *graph.insert_node(Node).id();
/// let b = *graph.insert_node(Node).id();
///
/// let ab = *graph.insert_edge(Edge, &a, &b).id();
///
pub type UnDinoGraph<N, E> = DinoGraph<N, E, Undirected>;

/// [`GraphStorage`] implementation that supports parallel edges and self-loops.
///
/// It uses roaring bitmaps to efficiently store a lookup of relationships and is able to query them
/// in constant time, while using a minimal amount of memory.
/// Nodes and edges are stored in a generational arena modelled after the excellent [`alot`] crate,
/// which offers stable indices for a minimal overhead of two bytes per entry.
///
/// # Type Parameters
///
/// - `N`: The type of the node weight.
/// - `E`: The type of the edge weight.
/// - `D`: The directionality of the graph, either [`Directed`] or [`Undirected`].
///
/// # Capabilities
///
/// > This is a template, which you should use to describe the capabilities of your graph storage
/// > implementation.
///
/// | Capability       | Note              |
/// |------------------|-------------------|
/// | Node Identifiers | Managed           |
/// | Edge Identifiers | Managed           |
/// | Node Weights     | ✓                 |
/// | Edge Weights     | ✓                 |
/// | Parallel Edges   | ✓                 |
/// | Self Loops       | ✓                 |
///
/// ## Space/Time Complexity
///
/// | Operation        | Time Complexity | Space Complexity |
/// |------------------|-----------------|------------------|
/// | Node By Id       | N/A             | N/A              |
/// | Edge By Id       | N/A             | N/A              |
/// | Edge Between     | N/A             | N/A              |
/// | Contains Node    | N/A             | N/A              |
/// | Contains Edge    | N/A             | N/A              |
/// | Insert Node      | N/A             | N/A              |
/// | Insert Edge      | N/A             | N/A              |
/// | Remove Node      | N/A             | N/A              |
/// | Remove Edge      | N/A             | N/A              |
/// | Node Count       | N/A             | N/A              |
/// | Edge Count       | N/A             | N/A              |
/// | Node Iter        | N/A             | N/A              |
/// | Edge Iter        | N/A             | N/A              |
/// | Node Neighbours  | N/A             | N/A              |
/// | Node Connections | N/A             | N/A              |
/// | External Nodes   | N/A             | N/A              |
///
/// ### Directed Graphs
///
/// | Operation                     | Time Complexity | Space Complexity |
/// |-------------------------------|-----------------|------------------|
/// | Edge Between                  | N/A             | N/A              |
/// | Directed Edge Neighbours      | N/A             | N/A              |
/// | Undirected Edge Neighbours    | N/A             | N/A              |
/// | Directed Edge Connections     | N/A             | N/A              |
/// | Undirected Edge Connections   | N/A             | N/A              |
///
///
/// # Example
///
///
/// use petgraph_core::edge::marker::Directed;
/// use petgraph_dino::DinoStorage;
///
/// #[derive(Debug)]
/// struct Node;
///
/// #[derive(Debug)]
/// struct Edge;
///
/// type Graph = petgraph_core::Graph<DinoStorage<Node, Edge, Directed>>;
///
/// let mut graph = Graph::new();
///
/// let a = *graph.insert_node(Node).id();
/// let b = *graph.insert_node(Node).id();
///
/// let ab = *graph.insert_edge(Edge, &a, &b).id();
///
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DinoGraph<N, E, D = Directed> {
    nodes: Slab<DinoNodeId, Node<N>>,
    edges: Slab<DinoEdgeId, DinoEdge<E>>,

    directionality: core::marker::PhantomData<D>,
}

impl<N, E, D> DinoGraph<N, E, D> {
    /// Creates a new, empty [`DinoStorage`].
    ///
    /// # Example
    ///
    /// 
    /// use petgraph_core::edge::marker::Directed;
    /// use petgraph_dino::DinoStorage;
    ///
    /// let storage = DinoStorage::<(), (), Directed>::new();
    /// 
    #[must_use]
    pub fn new() -> Self {
        Self {
            nodes: Slab::new(),
            edges: Slab::new(),
            directionality: core::marker::PhantomData,
        }
    }
}

impl<N, E, D> Default for DinoGraph<N, E, D> {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum AddEdgeError {
    /// The source node was not found.
    SourceNotFound,
    /// The target node was not found.
    TargetNotFound,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct NodeNotFoundError {}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct EdgeNotFoundError {}

impl Display for AddEdgeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::SourceNotFound => f.write_str("source node not found"),
            Self::TargetNotFound => f.write_str("target node not found"),
        }
    }
}

impl Display for NodeNotFoundError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("node not found")
    }
}

impl Display for EdgeNotFoundError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("edge not found")
    }
}

impl Error for AddEdgeError {}
impl Error for NodeNotFoundError {}
impl Error for EdgeNotFoundError {}

impl<N, E, D> Graph for DinoGraph<N, E, D> {
    type EdgeData<'graph>
        = E
    where
        Self: 'graph;
    type EdgeDataMut<'graph>
        = &'graph mut E
    where
        Self: 'graph;
    type EdgeDataRef<'graph>
        = &'graph E
    where
        Self: 'graph;
    type EdgeId = DinoEdgeId;
    type NodeData<'graph>
        = N
    where
        Self: 'graph;
    type NodeDataMut<'graph>
        = &'graph mut N
    where
        Self: 'graph;
    type NodeDataRef<'graph>
        = &'graph N
    where
        Self: 'graph;
    type NodeId = DinoNodeId;
}

mod __private {
    use petgraph_core::graph::Graph;

    use crate::node::DinoNodeId;

    pub trait DinoGraphCommon: Graph {
        fn sort_source_target(source: DinoNodeId, target: DinoNodeId) -> (DinoNodeId, DinoNodeId);
    }
}

impl<N, E> EditableGraph for DinoGraph<N, E, Directed>
where
    Self: DinoGraphCommon<NodeId = DinoNodeId, EdgeId = DinoEdgeId>,
{
    type AddEdgeError = AddEdgeError;
    type AddNodeError = Infallible;
    type OwnedEdgeData = E;
    type OwnedNodeData = N;
    type RemoveEdgeError = EdgeNotFoundError;
    type RemoveNodeError = NodeNotFoundError;

    fn add_node(&mut self, data: Self::OwnedNodeData) -> Result<Self::NodeId, Self::AddNodeError> {
        Ok(self.nodes.insert_with_key(|id| Node::new(id, data)))
    }

    fn add_edge(
        &mut self,
        source: Self::NodeId,
        target: Self::NodeId,
        data: Self::OwnedEdgeData,
    ) -> Result<Self::EdgeId, Self::AddEdgeError> {
        // TODO: option to disallow self-loops and parallel edges
        if !self.nodes.contains_key(source) {
            return Err(AddEdgeError::SourceNotFound);
        } else if !self.nodes.contains_key(target) {
            return Err(AddEdgeError::TargetNotFound);
        }

        // undirected edges in the graph are stored in a canonical form, where the source node id is
        // always smaller than the target node id
        let (source, target) = Self::sort_source_target(source, target);

        let id = self.edges.insert_with_key(|id| DinoEdge {
            id,
            data,
            source,
            target,
        });

        let edge = self
            .edges
            .get_mut(id)
            .expect("the edge was just inserted, so it should exist");

        Closures::create_edge(edge, &mut self.nodes);

        Ok(edge.id)
    }

    fn remove_node(
        &mut self,
        id: Self::NodeId,
    ) -> Result<Self::OwnedNodeData, Self::RemoveNodeError> {
        let node = self.nodes.remove(id).ok_or_else(|| NodeNotFoundError {})?;

        for edge in node.closures.incident_edges() {
            if let Some(edge) = self.edges.remove(edge) {
                Closures::remove_edge(&edge, &mut self.nodes);
            }
        }

        let (_, weight) = Closures::remove_node(node, &mut self.nodes);

        Ok(weight)
    }

    fn remove_edge(
        &mut self,
        id: Self::EdgeId,
    ) -> Result<Self::OwnedEdgeData, Self::RemoveEdgeError> {
        let edge = self.edges.remove(id).ok_or_else(|| EdgeNotFoundError {})?;
        Closures::remove_edge(&edge, &mut self.nodes);

        Ok(edge.data)
    }
}

impl<N, E, D> DinoGraph<N, E, D>
where
    Self: DinoGraphCommon,
{
    fn next_edge_id(&self) -> DinoEdgeId {
        self.edges.next_key()
    }
}
