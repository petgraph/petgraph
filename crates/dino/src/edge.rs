use petgraph_core::{edge::Edge, id::Id};

use crate::{
    node::DinoNodeId,
    slab::{EntryId, Key},
};

/// TODO: Change
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DinoEdgeId(u32);

impl Key for DinoEdgeId {
    fn from_id(id: EntryId) -> Self {
        Self(id.raw())
    }

    fn into_id(self) -> EntryId {
        EntryId::new_unchecked(self.0 as usize)
    }
}

impl core::fmt::Display for DinoEdgeId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl core::fmt::Debug for DinoEdgeId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let id = self.into_id();

        f.debug_struct("DinoEdgeId")
            .field("idx", &id.index())
            .field("gen", &id.generation().get())
            .field("raw", &id.raw())
            .finish()
    }
}

impl Id for DinoEdgeId {}

pub(crate) type DinoEdge<T> = Edge<DinoEdgeId, T, DinoNodeId>;

pub(crate) type EdgeSlab<T> = crate::slab::Slab<DinoEdgeId, DinoEdge<T>>;
