use alloc::vec::Vec;
use core::{
    convert::Infallible,
    fmt::{self, Debug, Display},
};

use fixedbitset::FixedBitSet;
use petgraph_old::{
    Directed, Direction, Undirected,
    csr::IndexType,
    graph::{EdgeIndex, NodeIndex},
    prelude::StableGraph,
    visit::{EdgeIndexable, EdgeRef as _, IntoNodeReferences, NodeIndexable},
};

use crate::{
    edge::{EdgeMut, EdgeRef},
    graph::{
        Cardinality, DensityHint, DirectedGraph, EditableGraph, Graph as NewGraph, UndirectedGraph,
        storable::{StorableGraph, containers::DefaultVec},
    },
    node::{NodeMut, NodeRef},
};

impl<N, E, Ty, Ix: IndexType + Display> NewGraph for StableGraph<N, E, Ty, Ix> {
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
    type EdgeId = EdgeIndex<Ix>;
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
    type NodeId = NodeIndex<Ix>;
}

impl<N, E, Ix: IndexType + Display> DirectedGraph for StableGraph<N, E, Directed, Ix> {
    #[inline]
    fn density_hint(&self) -> DensityHint {
        DensityHint::Dense
    }

    #[inline]
    fn cardinality(&self) -> Cardinality {
        Cardinality {
            order: self.node_count(),
            size: self.edge_count(),
        }
    }

    #[inline]
    fn node_count(&self) -> usize {
        Self::node_count(self)
    }

    #[inline]
    fn edge_count(&self) -> usize {
        Self::edge_count(self)
    }

    // Node Iteration

    fn nodes(&self) -> impl Iterator<Item = NodeRef<'_, Self>> {
        self.node_references()
            .map(|(id, data)| NodeRef::<'_, Self> { id, data })
    }

    /// Mutable iterator over all nodes.
    ///
    /// Performance note: Due to restrictions in the API of
    /// [`StableGraph`](petgraph_old::stable_graph::StableGraph) this is implemented by first
    /// collecting the node ids into a Vec and then combining that with the mutable node weights
    /// iterator. Therefore, this may be inefficient and/or use more memory than expected for large
    /// graphs.
    fn nodes_mut(&mut self) -> impl Iterator<Item = NodeMut<'_, Self>> {
        let node_ids = self.node_indices().collect::<Vec<_>>();
        self.node_weights_mut()
            .zip(node_ids)
            .map(|(data, id)| NodeMut::<'_, Self> { id, data })
    }

    /// Nodes with degree 0 (no incident edges).
    ///
    /// Due to restrictions in the API of [`StableGraph`](petgraph_old::stable_graph::StableGraph)
    /// this is implemented by filtering [`Self::nodes`], which may be inefficient for large
    /// graphs.
    #[inline]
    fn isolated_nodes(&self) -> impl Iterator<Item = NodeRef<'_, Self>> {
        self.nodes().filter(|node| self.degree(node.id) == 0)
    }

    // Edge iteration

    fn edges(&self) -> impl Iterator<Item = EdgeRef<'_, Self>> {
        self.edge_indices()
            .zip(self.edge_weights())
            .map(|(edge_id, data)| {
                let (source, target) = self.edge_endpoints(edge_id).unwrap();
                EdgeRef::<'_, Self> {
                    id: edge_id,
                    source,
                    target,
                    data,
                }
            })
    }

    /// Mutable iterator over all edges.
    ///
    /// Performance note: Due to restrictions in the API of
    /// [`StableGraph`](petgraph_old::stable_graph::StableGraph) this is implemented by first
    /// collecting edges endpoints and ids into a Vec and then combining that with the mutable
    /// edge weights iterator. Therefore, this may be inefficient and/or use more memory than
    /// expected for large graphs.
    fn edges_mut(&mut self) -> impl Iterator<Item = EdgeMut<'_, Self>> {
        // This returns the EdgeWeights corresponding to the correct EdgeIndexes because StableGraph
        // internally stores them in order.
        let edge_info = self
            .edge_indices()
            .map(|edge_id| {
                let (source, target) = self.edge_endpoints(edge_id).unwrap();
                (edge_id, source, target)
            })
            .collect::<Vec<_>>();
        self.edge_weights_mut()
            .zip(edge_info)
            .map(|(data, (edge_id, source, target))| EdgeMut::<'_, Self> {
                id: edge_id,
                source,
                target,
                data,
            })
    }

    // Lookup
    #[inline]
    fn node(&self, id: Self::NodeId) -> Option<NodeRef<'_, Self>> {
        self.node_weight(id)
            .map(|data| NodeRef::<'_, Self> { id, data })
    }

    #[inline]
    fn node_mut(&mut self, id: Self::NodeId) -> Option<NodeMut<'_, Self>> {
        self.node_weight_mut(id)
            .map(|data| NodeMut::<'_, Self> { id, data })
    }

    #[inline]
    fn edge(&self, id: Self::EdgeId) -> Option<EdgeRef<'_, Self>> {
        let (source, target) = self.edge_endpoints(id)?;
        self.edge_weight(id).map(|data| EdgeRef::<'_, Self> {
            id,
            source,
            target,
            data,
        })
    }

    #[inline]
    fn edge_mut(&mut self, id: Self::EdgeId) -> Option<EdgeMut<'_, Self>> {
        let (source, target) = self.edge_endpoints(id)?;
        self.edge_weight_mut(id).map(|data| EdgeMut::<'_, Self> {
            id,
            source,
            target,
            data,
        })
    }

    // Degree

    /// Number of incoming edges.
    ///
    /// Performance note: Due to restrictions in the API of
    /// [`StableGraph`](petgraph_old::stable_graph::StableGraph) this iterates over the incoming
    /// neighbors to count them, which may be inefficient for large graphs.
    #[inline]
    fn in_degree(&self, node: Self::NodeId) -> usize {
        self.neighbors_directed(node, Direction::Incoming).count()
    }

    /// Number of outgoing edges.
    ///
    /// Performance note: Due to restrictions in the API of
    /// [`StableGraph`](petgraph_old::stable_graph::StableGraph) this iterates over the outgoing
    /// neighbors to count them, which may be inefficient for large graphs.
    #[inline]
    fn out_degree(&self, node: Self::NodeId) -> usize {
        self.neighbors_directed(node, Direction::Outgoing).count()
    }

    /// Number of incident edges.
    ///
    /// Performance note: Due to restrictions in the API of
    /// [`StableGraph`](petgraph_old::stable_graph::StableGraph) this iterates over all
    /// neighbors to count them, which may be inefficient for large graphs.
    ///
    /// If the graph has self-loops, they are counted twice.
    #[inline]
    fn degree(&self, node: Self::NodeId) -> usize {
        self.neighbors_undirected(node)
            .map(|n| if n == node { 2 } else { 1 })
            .sum()
    }

    // Edges by direction
    #[inline]
    fn incoming_edges(&self, node: Self::NodeId) -> impl Iterator<Item = EdgeRef<'_, Self>> {
        self.edges_directed(node, Direction::Incoming)
            .map(|old_edge_ref| EdgeRef::<'_, Self> {
                id: old_edge_ref.id(),
                source: old_edge_ref.source(),
                target: old_edge_ref.target(),
                data: old_edge_ref.weight(),
            })
    }

    /// Mutable iterator over incoming edges. That is, edges where `target == node`.
    ///
    /// Performance note: Due to restrictions in the API of
    /// [`StableGraph`](petgraph_old::stable_graph::StableGraph) this is implemented by
    /// filtering [`Self::edges_mut`], which may be inefficient for large graphs.
    #[inline]
    fn incoming_edges_mut(
        &mut self,
        node: Self::NodeId,
    ) -> impl Iterator<Item = EdgeMut<'_, Self>> {
        self.edges_mut().filter(move |edge| edge.target == node)
    }

    #[inline]
    fn outgoing_edges(&self, node: Self::NodeId) -> impl Iterator<Item = EdgeRef<'_, Self>> {
        self.edges_directed(node, Direction::Outgoing)
            .map(|old_edge_ref| EdgeRef::<'_, Self> {
                id: old_edge_ref.id(),
                source: old_edge_ref.source(),
                target: old_edge_ref.target(),
                data: old_edge_ref.weight(),
            })
    }

    /// Mutable iterator over outgoing edges. That is, edges where `source == node`.
    ///
    /// Performance note: Due to restrictions in the API of
    /// [`StableGraph`](petgraph_old::stable_graph::StableGraph) this is implemented by
    /// filtering [`Self::edges_mut`], which may be inefficient for large graphs.
    #[inline]
    fn outgoing_edges_mut(
        &mut self,
        node: Self::NodeId,
    ) -> impl Iterator<Item = EdgeMut<'_, Self>> {
        self.edges_mut().filter(move |edge| edge.source == node)
    }

    #[inline]
    fn incident_edges(&self, node: Self::NodeId) -> impl Iterator<Item = EdgeRef<'_, Self>> {
        self.edges_directed(node, Direction::Incoming)
            .chain(
                self.edges_directed(node, Direction::Outgoing)
                    .filter(move |old_edge_ref| {
                        old_edge_ref.source() != node || old_edge_ref.target() != node
                    }),
            )
            .map(|old_edge_ref| EdgeRef::<'_, Self> {
                id: old_edge_ref.id(),
                source: old_edge_ref.source(),
                target: old_edge_ref.target(),
                data: old_edge_ref.weight(),
            })
    }

    /// Mutable iterator over incident edges of node. That is, all edges where node is either
    /// source or target.
    ///
    /// Performance note: Due to restrictions in the API of
    /// [`StableGraph`](petgraph_old::stable_graph::StableGraph) this is implemented by
    /// filtering [`Self::edges_mut`], which may be inefficient for large graphs.
    #[inline]
    fn incident_edges_mut(
        &mut self,
        node: Self::NodeId,
    ) -> impl Iterator<Item = EdgeMut<'_, Self>> {
        self.edges_mut()
            .filter(move |edge| edge.source == node || edge.target == node)
    }

    // Adjacency
    #[inline]
    fn predecessors(&self, node: Self::NodeId) -> impl Iterator<Item = Self::NodeId> {
        self.neighbors_directed(node, Direction::Incoming)
    }

    #[inline]
    fn successors(&self, node: Self::NodeId) -> impl Iterator<Item = Self::NodeId> {
        self.neighbors_directed(node, Direction::Outgoing)
    }

    #[inline]
    fn adjacencies(&self, node: Self::NodeId) -> impl Iterator<Item = Self::NodeId> {
        self.neighbors_directed(node, Direction::Incoming).chain(
            self.neighbors_directed(node, Direction::Outgoing)
                .filter(move |&n| n != node),
        )
    }

    // Edges between nodes
    #[inline]
    fn edges_between(
        &self,
        source: Self::NodeId,
        target: Self::NodeId,
    ) -> impl Iterator<Item = EdgeRef<'_, Self>> {
        self.edges_connecting(source, target)
            .map(|edge| EdgeRef::<'_, Self> {
                id: edge.id(),
                source: edge.source(),
                target: edge.target(),
                data: edge.weight(),
            })
    }

    /// Mutable iterator over all edges between source and target. Note that this only considers
    /// edges where the provided source and target are actually the source and target of the edge.
    /// For an undirected equivalent, see [`Self::edges_connecting_mut`].
    ///
    /// Performance note: Due to restrictions in the API of
    /// [`StableGraph`](petgraph_old::stable_graph::StableGraph) this is implemented by
    /// filtering [`Self::edges_mut`], which may be inefficient for large graphs.
    #[inline]
    fn edges_between_mut(
        &mut self,
        source: Self::NodeId,
        target: Self::NodeId,
    ) -> impl Iterator<Item = EdgeMut<'_, Self>> {
        self.edges_mut()
            .filter(move |edge| edge.source == source && edge.target == target)
    }

    #[inline]
    fn edges_connecting(
        &self,
        lhs: Self::NodeId,
        rhs: Self::NodeId,
    ) -> impl Iterator<Item = EdgeRef<'_, Self>> {
        self.edges_connecting(lhs, rhs)
            .chain(
                self.edges_connecting(rhs, lhs)
                    .filter(move |edge| edge.source() != edge.target()),
            )
            .map(|edge| EdgeRef::<'_, Self> {
                id: edge.id(),
                source: edge.source(),
                target: edge.target(),
                data: edge.weight(),
            })
    }

    /// Mutable iterator over all edges connecting lhs and rhs, regardless of direction.
    ///
    /// Performance note: Due to restrictions in the API of
    /// [`StableGraph`](petgraph_old::stable_graph::StableGraph) this is implemented by
    /// filtering [`Self::edges_mut`], which may be inefficient for large graphs.
    #[inline]
    fn edges_connecting_mut(
        &mut self,
        lhs: Self::NodeId,
        rhs: Self::NodeId,
    ) -> impl Iterator<Item = EdgeMut<'_, Self>> {
        self.edges_mut().filter(move |edge| {
            (edge.source == lhs && edge.target == rhs) || (edge.source == rhs && edge.target == lhs)
        })
    }

    // Existence checks
    #[inline]
    fn contains_node(&self, node: Self::NodeId) -> bool {
        self.contains_node(node)
    }

    #[inline]
    fn contains_edge(&self, edge: Self::EdgeId) -> bool {
        self.edge_weight(edge).is_some()
    }

    #[inline]
    fn is_adjacent(&self, source: Self::NodeId, target: Self::NodeId) -> bool {
        self.contains_edge(source, target)
    }

    #[inline]
    fn is_empty(&self) -> bool {
        self.node_count() == 0
    }

    // Sources and sinks

    /// Nodes with `in_degree = 0`.
    #[inline]
    fn sources(&self) -> impl Iterator<Item = NodeRef<'_, Self>> {
        self.nodes().filter(|node| self.in_degree(node.id) == 0)
    }

    /// Nodes with `out_degree = 0`.
    #[inline]
    fn sinks(&self) -> impl Iterator<Item = NodeRef<'_, Self>> {
        self.nodes().filter(|node| self.out_degree(node.id) == 0)
    }
}

impl<N, E, Ix: IndexType + Display> UndirectedGraph for StableGraph<N, E, Undirected, Ix> {
    #[inline]
    fn density_hint(&self) -> DensityHint {
        DensityHint::Dense
    }

    // Cardinality
    #[inline]
    fn cardinality(&self) -> Cardinality {
        Cardinality {
            order: self.node_count(),
            size: self.edge_count(),
        }
    }

    #[inline]
    fn node_count(&self) -> usize {
        self.node_count()
    }

    #[inline]
    fn edge_count(&self) -> usize {
        self.edge_count()
    }

    // Node iteration

    fn nodes(&self) -> impl Iterator<Item = NodeRef<'_, Self>> {
        self.node_references()
            .map(|(id, data)| NodeRef::<'_, Self> { id, data })
    }

    /// Mutable iterator over all nodes.
    ///
    /// Performance note: Due to restrictions in the API of
    /// [`StableGraph`](petgraph_old::stable_graph::StableGraph) this is implemented by first
    /// collecting the node ids into a Vec and then combining that with the mutable node weights
    /// iterator. Therefore, this may be inefficient and/or use more memory than expected for large
    /// graphs.
    fn nodes_mut(&mut self) -> impl Iterator<Item = NodeMut<'_, Self>> {
        let node_ids = self.node_indices().collect::<Vec<_>>();
        self.node_weights_mut()
            .zip(node_ids)
            .map(|(data, id)| NodeMut::<'_, Self> { id, data })
    }

    /// Nodes with degree 0 (no incident edges).
    ///
    /// Due to restrictions in the API of [`StableGraph`](petgraph_old::stable_graph::StableGraph)
    /// this is implemented by filtering [`Self::nodes`], which may be inefficient for large
    /// graphs.
    #[inline]
    fn isolated_nodes(&self) -> impl Iterator<Item = NodeRef<'_, Self>> {
        self.nodes().filter(|node| self.degree(node.id) == 0)
    }

    // Edge iteration

    fn edges(&self) -> impl Iterator<Item = EdgeRef<'_, Self>> {
        self.edge_indices()
            .zip(self.edge_weights())
            .map(|(edge_id, data)| {
                let (source, target) = self.edge_endpoints(edge_id).unwrap();
                EdgeRef::<'_, Self> {
                    id: edge_id,
                    source,
                    target,
                    data,
                }
            })
    }

    fn edges_mut(&mut self) -> impl Iterator<Item = EdgeMut<'_, Self>> {
        // This returns the EdgeWeights corresponding to the correct EdgeIndexes because StableGraph
        // internally stores them in order.
        let edge_info = self
            .edge_indices()
            .map(|edge_id| {
                let (source, target) = self.edge_endpoints(edge_id).unwrap();
                (edge_id, source, target)
            })
            .collect::<Vec<_>>();
        self.edge_weights_mut()
            .zip(edge_info)
            .map(|(data, (edge_id, source, target))| EdgeMut::<'_, Self> {
                id: edge_id,
                source,
                target,
                data,
            })
    }

    // Lookup
    #[inline]
    fn node(&self, id: Self::NodeId) -> Option<NodeRef<'_, Self>> {
        self.node_weight(id)
            .map(|data| NodeRef::<'_, Self> { id, data })
    }

    #[inline]
    fn node_mut(&mut self, id: Self::NodeId) -> Option<NodeMut<'_, Self>> {
        self.node_weight_mut(id)
            .map(|data| NodeMut::<'_, Self> { id, data })
    }

    #[inline]
    fn edge(&self, id: Self::EdgeId) -> Option<EdgeRef<'_, Self>> {
        let (source, target) = self.edge_endpoints(id)?;
        self.edge_weight(id).map(|data| EdgeRef::<'_, Self> {
            id,
            source,
            target,
            data,
        })
    }

    #[inline]
    fn edge_mut(&mut self, id: Self::EdgeId) -> Option<EdgeMut<'_, Self>> {
        let (source, target) = self.edge_endpoints(id)?;
        self.edge_weight_mut(id).map(|data| EdgeMut::<'_, Self> {
            id,
            source,
            target,
            data,
        })
    }

    // Degree
    #[inline]
    fn degree(&self, node: Self::NodeId) -> usize {
        self.neighbors(node)
            .map(|n| if n == node { 2 } else { 1 })
            .sum()
    }

    // Incidence
    #[inline]
    fn incident_edges(&self, node: Self::NodeId) -> impl Iterator<Item = EdgeRef<'_, Self>> {
        self.edges_directed(node, Direction::Incoming)
            .map(|old_edge_ref| EdgeRef::<'_, Self> {
                id: old_edge_ref.id(),
                source: old_edge_ref.source(),
                target: old_edge_ref.target(),
                data: old_edge_ref.weight(),
            })
    }

    #[inline]
    fn incident_edges_mut(
        &mut self,
        node: Self::NodeId,
    ) -> impl Iterator<Item = EdgeMut<'_, Self>> {
        self.edges_mut()
            .filter(move |edge| edge.source == node || edge.target == node)
    }

    // Adjacency
    #[inline]
    fn adjacencies(&self, node: Self::NodeId) -> impl Iterator<Item = Self::NodeId> {
        self.neighbors(node)
    }

    // Edges between nodes
    #[inline]
    fn edges_connecting(
        &self,
        lhs: Self::NodeId,
        rhs: Self::NodeId,
    ) -> impl Iterator<Item = EdgeRef<'_, Self>> {
        self.edges_connecting(lhs, rhs)
            .map(|edge| EdgeRef::<'_, Self> {
                id: edge.id(),
                source: edge.source(),
                target: edge.target(),
                data: edge.weight(),
            })
    }

    #[inline]
    fn edges_connecting_mut(
        &mut self,
        lhs: Self::NodeId,
        rhs: Self::NodeId,
    ) -> impl Iterator<Item = EdgeMut<'_, Self>> {
        self.edges_mut().filter(move |edge| {
            (edge.source == lhs && edge.target == rhs) || (edge.source == rhs && edge.target == lhs)
        })
    }

    // Existence checks
    #[inline]
    fn contains_node(&self, id: Self::NodeId) -> bool {
        self.contains_node(id)
    }

    #[inline]
    fn contains_edge(&self, id: Self::EdgeId) -> bool {
        self.edge_weight(id).is_some()
    }

    #[inline]
    fn is_adjacent(&self, lhs: Self::NodeId, rhs: Self::NodeId) -> bool {
        self.contains_edge(lhs, rhs)
    }

    #[inline]
    fn is_empty(&self) -> bool {
        self.node_count() == 0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceOrTargetNotFound {
    SourceNodeDoesNotExist,
    TargetNodeDoesNotExist,
}

impl Display for SourceOrTargetNotFound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SourceNodeDoesNotExist => {
                write!(f, "source node does not exist")
            }
            Self::TargetNodeDoesNotExist => {
                write!(f, "target node does not exist")
            }
        }
    }
}

impl core::error::Error for SourceOrTargetNotFound {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotFoundError<T> {
    pub id: T,
}

impl<T> Display for NotFoundError<T>
where
    T: Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "id {} does not exist", self.id)
    }
}

impl<T: Display + Debug> core::error::Error for NotFoundError<T> {}

impl<N, E, Dir, Ix> EditableGraph for StableGraph<N, E, Dir, Ix>
where
    Dir: petgraph_old::EdgeType,
    Ix: IndexType + Display,
{
    type AddEdgeError = SourceOrTargetNotFound;
    type AddNodeError = Infallible;
    type OwnedEdgeData = E;
    type OwnedNodeData = N;
    type RemoveEdgeError = NotFoundError<EdgeIndex<Ix>>;
    type RemoveNodeError = NotFoundError<NodeIndex<Ix>>;

    fn add_node(&mut self, data: Self::OwnedNodeData) -> Result<Self::NodeId, Self::AddNodeError> {
        Ok(self.add_node(data))
    }

    fn add_edge(
        &mut self,
        source: Self::NodeId,
        target: Self::NodeId,
        data: Self::OwnedEdgeData,
    ) -> Result<Self::EdgeId, Self::AddEdgeError> {
        if !self.contains_node(source) {
            return Err(SourceOrTargetNotFound::SourceNodeDoesNotExist);
        }
        if !self.contains_node(target) {
            return Err(SourceOrTargetNotFound::TargetNodeDoesNotExist);
        }
        Ok(self.add_edge(source, target, data))
    }

    fn remove_node(
        &mut self,
        id: Self::NodeId,
    ) -> Result<Self::OwnedNodeData, Self::RemoveNodeError> {
        self.remove_node(id).ok_or(NotFoundError { id })
    }

    fn remove_edge(
        &mut self,
        id: Self::EdgeId,
    ) -> Result<Self::OwnedEdgeData, Self::RemoveEdgeError> {
        self.remove_edge(id).ok_or(NotFoundError { id })
    }
}

impl<N, E, Dir, Ix> StorableGraph for StableGraph<N, E, Dir, Ix>
where
    Dir: petgraph_old::EdgeType,
    Ix: IndexType + Display,
{
    type EdgeDataContainer<Data: Clone> = DefaultVec<Data>;
    type EdgeVisitContainer = FixedBitSet;
    type NodeDataContainer<Data: Clone> = DefaultVec<Data>;
    type NodeVisitContainer = FixedBitSet;

    fn node_visit_container(&self) -> Self::NodeVisitContainer {
        FixedBitSet::with_capacity(self.node_bound())
    }

    fn node_data_container<Data: Clone>(
        &self,
        default_value: Data,
    ) -> Self::NodeDataContainer<Data> {
        DefaultVec::new_with_capacity(default_value, self.node_bound())
    }

    fn edge_visit_container(&self) -> Self::EdgeVisitContainer {
        FixedBitSet::with_capacity(self.edge_bound())
    }

    fn edge_data_container<Data: Clone>(
        &self,
        default_value: Data,
    ) -> Self::EdgeDataContainer<Data> {
        DefaultVec::new_with_capacity(default_value, self.edge_bound())
    }
}

#[cfg(test)]
#[cfg(feature = "test-utils")]
mod test {

    use super::{Directed, StableGraph, Undirected};

    mod directed {
        use super::*;
        use crate::{
            test_directed_editable_graph, test_directed_editable_graph_parallel_edges,
            test_directed_editable_graph_self_loops, test_directed_graph,
            test_directed_graph_parallel_edges, test_directed_graph_self_loops,
            test_directed_storable_graph, test_directed_storable_graph_parallel_edges,
            test_directed_storable_graph_self_loops,
        };
        test_directed_graph!(StableGraph::<(), (), Directed>::new,);
        test_directed_graph_parallel_edges!(StableGraph::<(), (), Directed>::new,);
        test_directed_graph_self_loops!(StableGraph::<(), (), Directed>::new,);

        test_directed_editable_graph!(StableGraph::<(), (), Directed>::new,);
        test_directed_editable_graph_parallel_edges!(StableGraph::<(), (), Directed>::new,);
        test_directed_editable_graph_self_loops!(StableGraph::<(), (), Directed>::new,);

        test_directed_storable_graph!(StableGraph::<(), (), Directed>::new,);
        test_directed_storable_graph_parallel_edges!(StableGraph::<(), (), Directed>::new,);
        test_directed_storable_graph_self_loops!(StableGraph::<(), (), Directed>::new,);
    }

    mod undirected {
        use super::*;
        use crate::{
            test_undirected_editable_graph, test_undirected_editable_graph_parallel_edges,
            test_undirected_editable_graph_self_loops, test_undirected_graph,
            test_undirected_graph_parallel_edges, test_undirected_graph_self_loops,
            test_undirected_storable_graph, test_undirected_storable_graph_parallel_edges,
            test_undirected_storable_graph_self_loops,
        };

        test_undirected_graph!(StableGraph::<(), (), Undirected>::default,);
        test_undirected_graph_parallel_edges!(StableGraph::<(), (), Undirected>::default,);
        test_undirected_graph_self_loops!(StableGraph::<(), (), Undirected>::default,);

        test_undirected_editable_graph!(StableGraph::<(), (), Undirected>::default,);
        test_undirected_editable_graph_parallel_edges!(StableGraph::<(), (), Undirected>::default,);
        test_undirected_editable_graph_self_loops!(StableGraph::<(), (), Undirected>::default,);

        test_undirected_storable_graph!(StableGraph::<(), (), Undirected>::default,);
        test_undirected_storable_graph_parallel_edges!(StableGraph::<(), (), Undirected>::default,);
        test_undirected_storable_graph_self_loops!(StableGraph::<(), (), Undirected>::default,);
    }
}
