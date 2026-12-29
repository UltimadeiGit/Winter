//! Graph storage.
//!
//! Elements live in shared pages, so a snapshot of the whole graph costs little
//! and stays valid while the original moves on. Topology is kept apart from
//! attributes so that matching reads as little memory as possible.

mod bytes;
mod image;

use std::sync::Arc;

pub use bytes::BytesError;
pub use image::{Column, Elements, Group, Image, ImageError, Kept, Losses};

use crate::{
    Direction, Model, TypeId, Value,
    code::Kind,
    model::{ClassTable, Classes},
    paged::Paged,
};

macro_rules! id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name {
            pub(crate) index: u32,
            /// Tells apart the elements that have used this index in turn.
            pub(crate) generation: u32,
        }
    };
}
id!(
    /// A node. Goes stale when the node is deleted, and is never reused.
    NodeId
);
id!(
    /// An edge. Goes stale when the edge is deleted, and is never reused.
    EdgeId
);

/// An object of a plain `class`: a value with an identity, outside the graph.
/// Objects last as long as the graph does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectId(pub(crate) u32);

/// A graph kept inside another, as the value of an attribute or variable. Two
/// that are equal are the same graph, and see each other's changes. They last as
/// long as the graph they are in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GraphId(pub(crate) u32);

pub(crate) const NONE: u32 = u32::MAX;

#[derive(Clone, Copy)]
pub(crate) struct NodeSlot {
    pub generation: u32,
    pub class: TypeId,
    pub alive: bool,
    /// Position in the list of elements with this class.
    place: u32,
    /// The first edge starting and ending here. Undirected edges count as
    /// starting at the end they were created with.
    pub first: [u32; 2],
    last: [u32; 2],
}

#[derive(Clone, Copy)]
pub(crate) struct EdgeSlot {
    pub generation: u32,
    pub class: TypeId,
    pub alive: bool,
    place: u32,
    /// Source and target node.
    pub ends: [u32; 2],
    /// Neighbours in the source's and the target's list of edges.
    pub next: [u32; 2],
    previous: [u32; 2],
}

impl Default for NodeSlot {
    fn default() -> Self {
        Self {
            generation: 0,
            class: TypeId(0),
            alive: false,
            place: 0,
            first: [NONE; 2],
            last: [NONE; 2],
        }
    }
}

impl Default for EdgeSlot {
    fn default() -> Self {
        Self {
            generation: 0,
            class: TypeId(0),
            alive: false,
            place: 0,
            ends: [NONE; 2],
            next: [NONE; 2],
            previous: [NONE; 2],
        }
    }
}

/// Attribute values, by slot. Shared with the class's defaults until written.
pub(crate) type Values = Option<Arc<[Value]>>;

#[derive(Clone, Default)]
pub(crate) struct ObjectSlot {
    pub class: TypeId,
    pub values: Values,
}

const SOURCE: usize = 0;
const TARGET: usize = 1;

/// The places of the nodes and edges that were added, removed or altered. Gaining
/// or losing an edge does not alter a node.
#[derive(Clone, Debug, Default)]
pub struct Changed {
    pub nodes: Vec<u32>,
    pub edges: Vec<u32>,
}

macro_rules! numbers {
    ($name:ident) => {
        impl $name {
            /// How many elements have had this place before it.
            pub fn generation(self) -> u32 {
                self.generation
            }

            /// Place and generation in one number, to write down and read back with
            /// [`Self::from_bits`]. The place is the low half.
            pub fn to_bits(self) -> u64 {
                u64::from(self.generation) << 32 | u64::from(self.index)
            }

            /// An id from [`Self::to_bits`]. It means an element only in a graph that has
            /// one with that place and generation.
            pub fn from_bits(bits: u64) -> Self {
                Self {
                    index: bits as u32,
                    generation: (bits >> 32) as u32,
                }
            }
        }
    };
}
numbers!(NodeId);
numbers!(EdgeId);

impl NodeId {
    /// Where the node is kept. No two living nodes share a place, and places are
    /// used again, so this suits tables with an entry for each node.
    pub fn place(self) -> u32 {
        self.index
    }
}

impl EdgeId {
    /// As [`NodeId::place`].
    pub fn place(self) -> u32 {
        self.index
    }
}

impl ObjectId {
    /// Its number in the graph, from 0 in the order they were made.
    pub fn number(self) -> u32 {
        self.0
    }

    pub fn from_number(number: u32) -> Self {
        Self(number)
    }
}

impl GraphId {
    /// Its number in the graph that holds it, from 0 in the order they were put there.
    pub fn number(self) -> u32 {
        self.0
    }

    pub fn from_number(number: u32) -> Self {
        Self(number)
    }
}

const BUSY: &str = "nothing else is at work in the graph";

#[derive(Clone)]
pub struct Graph {
    model: Arc<Model>,
    pub(crate) nodes: Paged<NodeSlot>,
    pub(crate) edges: Paged<EdgeSlot>,
    pub(crate) node_values: Paged<Values>,
    pub(crate) edge_values: Paged<Values>,
    pub(crate) objects: Paged<ObjectSlot>,
    /// Empty only while rules are at work inside one.
    pub(crate) graphs: Paged<Option<Arc<Graph>>>,
    /// Elements of exactly each class.
    pub(crate) nodes_by_class: Vec<ClassList>,
    pub(crate) edges_by_class: Vec<ClassList>,
    free_nodes: Paged<u32>,
    free_edges: Paged<u32>,
    pub(crate) globals: Vec<Value>,
    /// How many nodes and edges there are.
    pub(crate) alive: [u32; 2],
    /// How many times a node or an edge has been deleted.
    pub(crate) deletions: u64,
    /// Where the random numbers used by rules have got to. Being part of the
    /// graph, it makes a copy develop just as the original would.
    pub(crate) random: u64,
}

impl Graph {
    pub fn new(model: Arc<Model>) -> Self {
        Self {
            nodes: Paged::default(),
            edges: Paged::default(),
            node_values: Paged::default(),
            edge_values: Paged::default(),
            objects: Paged::default(),
            graphs: Paged::default(),
            nodes_by_class: vec![ClassList::default(); model.nodes.len()],
            edges_by_class: vec![ClassList::default(); model.edges.len()],
            free_nodes: Paged::default(),
            free_edges: Paged::default(),
            globals: Vec::new(),
            alive: [0; 2],
            deletions: 0,
            random: 0,
            model,
        }
    }

    pub fn model(&self) -> &Arc<Model> {
        &self.model
    }

    /// A copy that neither sees nor affects later changes to this one. Costs
    /// far less than the graph's size; both sides then pay a little extra the
    /// first time they write to each part. Keep one to be able to go back.
    pub fn snapshot(&self) -> Self {
        self.clone()
    }

    /// Sets where the random numbers used by rules start from.
    pub fn seed(&mut self, seed: u64) {
        self.random = seed;
    }

    pub(crate) fn next_random(&mut self) -> u64 {
        // SplitMix64.
        self.random = self.random.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut x = self.random;
        x = (x ^ x >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ x >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
        x ^ x >> 31
    }

    /// Attribute values, including those of an element that has been deleted,
    /// until its place is used again. Rewrites may still read what they delete.
    pub(crate) fn last_node_values(&self, node: NodeId) -> Option<&Arc<[Value]>> {
        let slot = self.nodes.get_checked(node.index)?;
        let gone = !slot.alive && slot.generation == node.generation.wrapping_add(1);
        (slot.generation == node.generation || gone)
            .then(|| self.node_values.get(node.index).as_ref())?
    }

    pub(crate) fn last_edge_values(&self, edge: EdgeId) -> Option<&Arc<[Value]>> {
        let slot = self.edges.get_checked(edge.index)?;
        let gone = !slot.alive && slot.generation == edge.generation.wrapping_add(1);
        (slot.generation == edge.generation || gone)
            .then(|| self.edge_values.get(edge.index).as_ref())?
    }

    // Nodes

    /// # Panics
    /// If the class is abstract.
    pub fn add_node(&mut self, class: TypeId) -> NodeId {
        let values = defaults(&self.model.nodes, class);
        let index = match self.free_nodes.pop() {
            None => {
                self.node_values.push(values);
                self.nodes.push(NodeSlot::default())
            }
            Some(index) => {
                *self.node_values.get_mut(index) = values;
                index
            }
        };
        let place = self.list_node(class, index);
        self.alive[0] += 1;
        let slot = self.nodes.get_mut(index);
        *slot = NodeSlot {
            generation: slot.generation,
            class,
            alive: true,
            place,
            first: [NONE; 2],
            last: [NONE; 2],
        };
        NodeId {
            index,
            generation: slot.generation,
        }
    }

    /// Deletes a node and every edge touching it. Does nothing if it is gone.
    pub fn delete_node(&mut self, node: NodeId) {
        if !self.has_node(node) {
            return;
        }
        for end in [SOURCE, TARGET] {
            loop {
                let index = self.nodes.get(node.index).first[end];
                if index == NONE {
                    break;
                }
                self.delete_edge(self.edge_id(index));
            }
        }
        self.unlist_node(node.index);
        let slot = self.nodes.get_mut(node.index);
        slot.alive = false;
        slot.generation += 1;
        self.alive[0] -= 1;
        self.deletions += 1;
        self.free_nodes.push(node.index);
    }

    #[inline]
    pub fn has_node(&self, node: NodeId) -> bool {
        // A dead slot has already moved on to its next generation.
        node.index < self.nodes.len() && {
            let slot = self.nodes.get(node.index);
            slot.alive && slot.generation == node.generation
        }
    }

    #[inline]
    pub fn node_class(&self, node: NodeId) -> TypeId {
        self.node(node).class
    }

    /// Changes a node's class. Attributes the two classes share keep their
    /// values, and the rest take their defaults.
    ///
    /// # Panics
    /// If the class is abstract.
    pub fn retype_node(&mut self, node: NodeId, class: TypeId) {
        let old = self.node(node).class;
        let values = converted(
            &self.model.nodes,
            self.node_values.get(node.index),
            old,
            class,
        );
        *self.node_values.get_mut(node.index) = values;
        self.unlist_node(node.index);
        let place = self.list_node(class, node.index);
        let slot = self.nodes.get_mut(node.index);
        slot.class = class;
        slot.place = place;
    }

    pub fn node_count(&self) -> usize {
        self.alive[0] as usize
    }

    pub(crate) fn list(&self, kind: Kind, class: TypeId) -> &ClassList {
        match kind {
            Kind::Node => &self.nodes_by_class[class.index()],
            Kind::Edge => &self.edges_by_class[class.index()],
        }
    }

    pub(crate) fn list_mut(&mut self, kind: Kind, class: TypeId) -> &mut ClassList {
        match kind {
            Kind::Node => &mut self.nodes_by_class[class.index()],
            Kind::Edge => &mut self.edges_by_class[class.index()],
        }
    }

    /// Whether there is nothing of any of these classes.
    pub(crate) fn has_none(&self, kind: Kind, classes: &[TypeId]) -> bool {
        classes
            .iter()
            .all(|class| self.list(kind, *class).len() == 0)
    }

    /// The class of an element, and its place in the list of that class.
    pub(crate) fn listed(&self, kind: Kind, index: u32) -> (TypeId, u32) {
        match kind {
            Kind::Node => {
                let slot = self.nodes.get(index);
                (slot.class, slot.place)
            }
            Kind::Edge => {
                let slot = self.edges.get(index);
                (slot.class, slot.place)
            }
        }
    }

    /// How many nodes there are of exactly one class.
    pub fn exactly_nodes(&self, class: TypeId) -> usize {
        self.nodes_by_class[class.index()].len() as usize
    }

    /// How many edges there are of exactly one class.
    pub fn exactly_edges(&self, class: TypeId) -> usize {
        self.edges_by_class[class.index()].len() as usize
    }

    /// Every node of a class or anything derived from it.
    pub fn nodes_of(&self, class: TypeId) -> impl Iterator<Item = NodeId> + '_ {
        self.model
            .nodes
            .subclasses(class)
            .iter()
            .flat_map(|c| self.nodes_by_class[c.index()].iter())
            .map(|&index| self.node_id(index))
    }

    // Edges

    /// # Panics
    /// If the class is abstract, or either node is gone.
    pub fn add_edge(&mut self, class: TypeId, source: NodeId, target: NodeId) -> EdgeId {
        let (source, target) = (self.live(source), self.live(target));
        let values = defaults(&self.model.edges, class);
        let index = match self.free_edges.pop() {
            None => {
                self.edge_values.push(values);
                self.edges.push(EdgeSlot::default())
            }
            Some(index) => {
                *self.edge_values.get_mut(index) = values;
                index
            }
        };
        let place = self.list_edge(class, index);
        self.alive[1] += 1;
        let slot = self.edges.get_mut(index);
        slot.class = class;
        slot.alive = true;
        slot.place = place;
        let generation = slot.generation;
        self.link(index, SOURCE, source);
        self.link(index, TARGET, target);
        EdgeId { index, generation }
    }

    /// Does nothing if the edge is gone.
    pub fn delete_edge(&mut self, edge: EdgeId) {
        if !self.has_edge(edge) {
            return;
        }
        self.unlink(edge.index, SOURCE);
        self.unlink(edge.index, TARGET);
        self.unlist_edge(edge.index);
        let slot = self.edges.get_mut(edge.index);
        slot.alive = false;
        slot.generation += 1;
        self.alive[1] -= 1;
        self.deletions += 1;
        self.free_edges.push(edge.index);
    }

    #[inline]
    pub fn has_edge(&self, edge: EdgeId) -> bool {
        edge.index < self.edges.len() && {
            let slot = self.edges.get(edge.index);
            slot.alive && slot.generation == edge.generation
        }
    }

    #[inline]
    pub fn edge_class(&self, edge: EdgeId) -> TypeId {
        self.edge(edge).class
    }

    #[inline]
    pub fn source(&self, edge: EdgeId) -> NodeId {
        self.node_id(self.edge(edge).ends[SOURCE])
    }

    #[inline]
    pub fn target(&self, edge: EdgeId) -> NodeId {
        self.node_id(self.edge(edge).ends[TARGET])
    }

    /// Moves the start of an edge to another node.
    pub fn set_source(&mut self, edge: EdgeId, node: NodeId) {
        self.redirect(edge, SOURCE, node);
    }

    /// Moves the end of an edge to another node.
    pub fn set_target(&mut self, edge: EdgeId, node: NodeId) {
        self.redirect(edge, TARGET, node);
    }

    /// As [`Graph::retype_node`].
    pub fn retype_edge(&mut self, edge: EdgeId, class: TypeId) {
        let old = self.edge(edge).class;
        let values = converted(
            &self.model.edges,
            self.edge_values.get(edge.index),
            old,
            class,
        );
        *self.edge_values.get_mut(edge.index) = values;
        self.unlist_edge(edge.index);
        let place = self.list_edge(class, edge.index);
        let slot = self.edges.get_mut(edge.index);
        slot.class = class;
        slot.place = place;
    }

    pub fn edge_count(&self) -> usize {
        self.alive[1] as usize
    }

    /// Every edge of a class or anything derived from it.
    pub fn edges_of(&self, class: TypeId) -> impl Iterator<Item = EdgeId> + '_ {
        self.model
            .edges
            .subclasses(class)
            .iter()
            .flat_map(|c| self.edges_by_class[c.index()].iter())
            .map(|&index| self.edge_id(index))
    }

    /// The directed edges leaving a node.
    pub fn outgoing(&self, node: NodeId) -> impl Iterator<Item = EdgeId> + '_ {
        self.around(node, SOURCE).filter(|&e| self.is_directed(e))
    }

    /// The directed edges arriving at a node.
    pub fn incoming(&self, node: NodeId) -> impl Iterator<Item = EdgeId> + '_ {
        self.around(node, TARGET).filter(|&e| self.is_directed(e))
    }

    /// Every edge touching a node, whatever its direction. A loop counts once.
    pub fn incident(&self, node: NodeId) -> impl Iterator<Item = EdgeId> + '_ {
        let arriving = self.around(node, TARGET);
        self.around(node, SOURCE)
            .chain(arriving.filter(move |&e| self.source(e) != node))
    }

    // Attributes and variables

    /// The slot comes from [`Class::slot`](crate::Class::slot), and is the same
    /// for every class that has the attribute.
    #[inline]
    pub fn node_value(&self, node: NodeId, slot: usize) -> &Value {
        debug_assert!(self.has_node(node), "{node:?} is gone");
        &self
            .node_values
            .get(node.index)
            .as_ref()
            .expect("the class has attributes")[slot]
    }

    pub fn node_value_mut(&mut self, node: NodeId, slot: usize) -> &mut Value {
        assert!(self.has_node(node), "{node:?} is gone");
        writable(self.node_values.get_mut(node.index), slot)
    }

    /// None if the node is gone, or has been given a class without this attribute.
    #[inline]
    pub(crate) fn node_place(&mut self, node: NodeId, slot: usize) -> Option<&mut Value> {
        self.has_node(node)
            .then(|| self.node_values.get_mut(node.index).as_mut())?
            .and_then(|values| Arc::make_mut(values).get_mut(slot))
    }

    #[inline]
    pub(crate) fn edge_place(&mut self, edge: EdgeId, slot: usize) -> Option<&mut Value> {
        self.has_edge(edge)
            .then(|| self.edge_values.get_mut(edge.index).as_mut())?
            .and_then(|values| Arc::make_mut(values).get_mut(slot))
    }

    #[inline]
    pub fn edge_value(&self, edge: EdgeId, slot: usize) -> &Value {
        debug_assert!(self.has_edge(edge), "{edge:?} is gone");
        &self
            .edge_values
            .get(edge.index)
            .as_ref()
            .expect("the class has attributes")[slot]
    }

    pub fn edge_value_mut(&mut self, edge: EdgeId, slot: usize) -> &mut Value {
        assert!(self.has_edge(edge), "{edge:?} is gone");
        writable(self.edge_values.get_mut(edge.index), slot)
    }

    pub fn add_object(&mut self, class: TypeId) -> ObjectId {
        let values = defaults(&self.model.objects, class);
        ObjectId(self.objects.push(ObjectSlot { class, values }))
    }

    pub fn object_class(&self, object: ObjectId) -> TypeId {
        self.objects.get(object.0).class
    }

    pub fn object_value(&self, object: ObjectId, slot: usize) -> &Value {
        &self
            .objects
            .get(object.0)
            .values
            .as_ref()
            .expect("the class has attributes")[slot]
    }

    pub fn object_value_mut(&mut self, object: ObjectId, slot: usize) -> &mut Value {
        writable(&mut self.objects.get_mut(object.0).values, slot)
    }

    /// Puts a graph inside this one. Copies share memory until they are changed,
    /// so a thousand of the same graph cost little more than one.
    pub fn add_graph(&mut self, graph: Graph) -> GraphId {
        self.add_shared_graph(Arc::new(graph))
    }

    pub(crate) fn add_shared_graph(&mut self, graph: Arc<Graph>) -> GraphId {
        GraphId(self.graphs.push(Some(graph)))
    }

    pub fn graph(&self, id: GraphId) -> &Graph {
        self.graphs.get(id.0).as_ref().expect(BUSY)
    }

    /// To change a graph inside this one. Rules applied to it directly see its
    /// own global variables; those that enter it by `in` see the outer ones.
    pub fn graph_mut(&mut self, id: GraphId) -> &mut Graph {
        Arc::make_mut(self.graphs.get_mut(id.0).as_mut().expect(BUSY))
    }

    /// Works inside a graph of this one, as `in` does in the language: with this
    /// graph's global variables and random numbers, which belong to the rules
    /// whichever graph they are in. None if something is at work in it already.
    pub fn within<R>(&mut self, id: GraphId, work: impl FnOnce(&mut Self) -> R) -> Option<R> {
        let mut shared = self.graphs.get_mut(id.0).take()?;
        let inner = Arc::make_mut(&mut shared);
        std::mem::swap(&mut inner.globals, &mut self.globals);
        std::mem::swap(&mut inner.random, &mut self.random);
        let result = work(inner);
        std::mem::swap(&mut inner.globals, &mut self.globals);
        std::mem::swap(&mut inner.random, &mut self.random);
        *self.graphs.get_mut(id.0) = Some(shared);
        Some(result)
    }

    /// Adds a global variable and returns its number.
    pub fn add_global(&mut self, value: Value) -> usize {
        self.globals.push(value);
        self.globals.len() - 1
    }

    pub fn global(&self, number: usize) -> &Value {
        &self.globals[number]
    }

    pub fn global_mut(&mut self, number: usize) -> &mut Value {
        &mut self.globals[number]
    }

    // Telling what has changed

    /// What differs from an earlier snapshot of this graph. The time it takes
    /// depends on how much was written to since, not on the size of the graph.
    pub fn changes_since(&self, earlier: &Self) -> Changed {
        let sorted = |mut places: Vec<u32>| {
            places.sort_unstable();
            places.dedup();
            places
        };
        let mut nodes: Vec<u32> = self.nodes.changed_since(&earlier.nodes).collect();
        nodes.extend(self.node_values.changed_since(&earlier.node_values));
        let mut edges: Vec<u32> = self.edges.changed_since(&earlier.edges).collect();
        edges.extend(self.edge_values.changed_since(&earlier.edge_values));
        let is_old = |place: u32, len: u32| place < len;
        let mut changed = Changed {
            nodes: sorted(nodes),
            edges: sorted(edges),
        };
        changed.nodes.retain(|&n| {
            !is_old(n, earlier.nodes.len()) || !crate::job::same_node(earlier, self, n)
        });
        changed.edges.retain(|&e| {
            !is_old(e, earlier.edges.len()) || !crate::job::same_edge(earlier, self, e)
        });
        changed
    }

    /// The node at a place, if there is one.
    pub fn node_at(&self, place: u32) -> Option<NodeId> {
        let slot = self.nodes.get_checked(place)?;
        slot.alive.then(|| self.node_id(place))
    }

    pub fn edge_at(&self, place: u32) -> Option<EdgeId> {
        let slot = self.edges.get_checked(place)?;
        slot.alive.then(|| self.edge_id(place))
    }

    // Internals

    #[inline]
    pub(crate) fn node_id(&self, index: u32) -> NodeId {
        NodeId {
            index,
            generation: self.nodes.get(index).generation,
        }
    }

    #[inline]
    pub(crate) fn edge_id(&self, index: u32) -> EdgeId {
        EdgeId {
            index,
            generation: self.edges.get(index).generation,
        }
    }

    #[inline]
    fn node(&self, node: NodeId) -> &NodeSlot {
        let slot = self.nodes.get(node.index);
        assert!(
            slot.alive && slot.generation == node.generation,
            "{node:?} is gone"
        );
        slot
    }

    #[inline]
    fn edge(&self, edge: EdgeId) -> &EdgeSlot {
        let slot = self.edges.get(edge.index);
        assert!(
            slot.alive && slot.generation == edge.generation,
            "{edge:?} is gone"
        );
        slot
    }

    fn live(&self, node: NodeId) -> u32 {
        self.node(node);
        node.index
    }

    fn is_directed(&self, edge: EdgeId) -> bool {
        self.model.edges[self.edge(edge).class].direction == Direction::Directed
    }

    /// The edges with one particular end at a node.
    fn around(&self, node: NodeId, end: usize) -> impl Iterator<Item = EdgeId> + '_ {
        let mut next = self.node(node).first[end];
        std::iter::from_fn(move || {
            let index = next;
            (index != NONE).then(|| {
                next = self.edges.get(index).next[end];
                self.edge_id(index)
            })
        })
    }

    /// Adds an edge after the others at a node, so that they are always gone
    /// through from the oldest to the newest, as in GrGen.
    fn link(&mut self, edge: u32, end: usize, node: u32) {
        let slot = self.nodes.get_mut(node);
        let previous = std::mem::replace(&mut slot.last[end], edge);
        if previous == NONE {
            slot.first[end] = edge;
        } else {
            self.edges.get_mut(previous).next[end] = edge;
        }
        let slot = self.edges.get_mut(edge);
        slot.ends[end] = node;
        slot.next[end] = NONE;
        slot.previous[end] = previous;
    }

    fn unlink(&mut self, edge: u32, end: usize) {
        let EdgeSlot {
            ends,
            next,
            previous,
            ..
        } = *self.edges.get(edge);
        if previous[end] == NONE {
            self.nodes.get_mut(ends[end]).first[end] = next[end];
        } else {
            self.edges.get_mut(previous[end]).next[end] = next[end];
        }
        if next[end] == NONE {
            self.nodes.get_mut(ends[end]).last[end] = previous[end];
        } else {
            self.edges.get_mut(next[end]).previous[end] = previous[end];
        }
    }

    fn redirect(&mut self, edge: EdgeId, end: usize, node: NodeId) {
        self.edge(edge);
        let node = self.live(node);
        self.unlink(edge.index, end);
        self.link(edge.index, end, node);
    }

    fn list_node(&mut self, class: TypeId, index: u32) -> u32 {
        let (place, moved) = self.nodes_by_class[class.index()].add(index);
        if let Some((moved, place)) = moved {
            self.nodes.get_mut(moved).place = place;
        }
        place
    }

    fn list_edge(&mut self, class: TypeId, index: u32) -> u32 {
        let (place, moved) = self.edges_by_class[class.index()].add(index);
        if let Some((moved, place)) = moved {
            self.edges.get_mut(moved).place = place;
        }
        place
    }

    fn unlist_node(&mut self, index: u32) {
        let NodeSlot { class, place, .. } = *self.nodes.get(index);
        let moves = self.nodes_by_class[class.index()].remove(place);
        for (moved, place) in moves.into_iter().flatten() {
            self.nodes.get_mut(moved).place = place;
        }
    }

    fn unlist_edge(&mut self, index: u32) {
        let EdgeSlot { class, place, .. } = *self.edges.get(index);
        let moves = self.edges_by_class[class.index()].remove(place);
        for (moved, place) in moves.into_iter().flatten() {
            self.edges.get_mut(moved).place = place;
        }
    }

    /// Makes the next search of a node's edges begin after this one.
    pub(crate) fn resume_after(&mut self, node: u32, end: usize, edge: u32) {
        let next = self.edges.get(edge).next[end];
        if next == NONE {
            return;
        }
        let NodeSlot { first, last, .. } = *self.nodes.get(node);
        self.edges.get_mut(last[end]).next[end] = first[end];
        self.edges.get_mut(first[end]).previous[end] = last[end];
        self.edges.get_mut(edge).next[end] = NONE;
        self.edges.get_mut(next).previous[end] = NONE;
        let slot = self.nodes.get_mut(node);
        slot.first[end] = next;
        slot.last[end] = edge;
    }
}

/// The elements of one class, in the order searches go through them: newest
/// first, except that a search that stopped at a match is resumed from there by
/// the next. That is what GrGen does, and it spares a rule applied over and over
/// from going through everything that did not match again.
#[derive(Clone)]
pub(crate) struct ClassList {
    items: Paged<u32>,
    /// Searches go down from here, and then from the end down to here.
    start: u32,
}

impl Default for ClassList {
    fn default() -> Self {
        Self {
            items: Paged::default(),
            start: NONE,
        }
    }
}

impl ClassList {
    pub fn len(&self) -> u32 {
        self.items.len()
    }

    pub fn iter(&self) -> impl Iterator<Item = &u32> {
        self.items.iter()
    }

    /// The place that is looked at after `step` others.
    #[inline]
    pub fn place(&self, step: u32) -> u32 {
        let len = self.len();
        let start = self.start.min(len);
        if step < start {
            start - 1 - step
        } else {
            len - 1 - (step - start)
        }
    }

    /// After how many others a place is looked at: the reverse of [`Self::place`].
    pub fn step(&self, place: u32) -> u32 {
        let len = self.len();
        let start = self.start.min(len);
        if place < start {
            start - 1 - place
        } else {
            start + (len - 1 - place)
        }
    }

    #[inline]
    pub fn get(&self, place: u32) -> u32 {
        *self.items.get(place)
    }

    pub fn resume_after(&mut self, place: u32) {
        self.start = if place == 0 { NONE } else { place };
    }

    /// Adds an element where the next search begins. Returns its place, and the
    /// element that had to make room for it with its new place.
    fn add(&mut self, index: u32) -> (u32, Option<(u32, u32)>) {
        if self.start >= self.len() {
            self.start = NONE;
            return (self.items.push(index), None);
        }
        let place = self.start;
        self.start += 1;
        let moved = std::mem::replace(self.items.get_mut(place), index);
        (place, Some((moved, self.items.push(moved))))
    }

    /// Removes an element, and returns those that moved with their new places.
    fn remove(&mut self, place: u32) -> [Option<(u32, u32)>; 2] {
        let last = self.items.pop().expect("the element is listed");
        let len = self.len();
        if place >= len {
            return [None; 2];
        }
        if self.start > len || place >= self.start {
            *self.items.get_mut(place) = last;
            return [Some((last, place)), None];
        }
        // Keep what has been searched apart from what has not.
        let edge = self.start - 1;
        self.start = if edge == 0 { NONE } else { edge };
        if place == edge {
            *self.items.get_mut(place) = last;
            return [Some((last, place)), None];
        }
        let next = *self.items.get(edge);
        *self.items.get_mut(place) = next;
        if edge < len {
            *self.items.get_mut(edge) = last;
            return [Some((next, place)), Some((last, edge))];
        }
        [Some((next, place)), None]
    }
}

fn defaults<C: ClassTable>(classes: &C, class: TypeId) -> Values {
    let class = &classes.table()[class];
    assert!(!class.is_abstract, "{} is abstract", class.name);
    class.defaults.clone()
}

fn converted(classes: &Classes, values: &Values, from: TypeId, to: TypeId) -> Values {
    let mut new = defaults(classes, to);
    if let (Some(old), Some(new)) = (values, &mut new) {
        for kept in classes[from]
            .attributes
            .iter()
            .filter(|a| classes[to].has(a))
        {
            if new[kept.slot] != old[kept.slot] {
                Arc::make_mut(new)[kept.slot] = old[kept.slot].clone();
            }
        }
    }
    new
}

fn writable(values: &mut Values, slot: usize) -> &mut Value {
    &mut Arc::make_mut(values.as_mut().expect("the class has attributes"))[slot]
}
