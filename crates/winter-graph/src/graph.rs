//! Graph storage.
//!
//! Elements live in shared pages, so a snapshot of the whole graph costs little
//! and stays valid while the original moves on. Topology is kept apart from
//! attributes so that matching reads as little memory as possible.

use std::sync::Arc;

use crate::{
    Direction, Model, TypeId, Value,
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

const NONE: u32 = u32::MAX;

#[derive(Clone, Copy)]
pub(crate) struct NodeSlot {
    pub generation: u32,
    pub class: TypeId,
    pub alive: bool,
    /// Position in the list of elements with this class.
    place: u32,
    /// The first edge starting and ending here. Undirected edges count as
    /// starting at the end they were created with.
    first: [u32; 2],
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
    next: [u32; 2],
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

#[derive(Clone)]
pub struct Graph {
    model: Arc<Model>,
    pub(crate) nodes: Paged<NodeSlot>,
    pub(crate) edges: Paged<EdgeSlot>,
    pub(crate) node_values: Paged<Values>,
    pub(crate) edge_values: Paged<Values>,
    pub(crate) objects: Paged<ObjectSlot>,
    /// Elements of exactly each class.
    nodes_by_class: Vec<Paged<u32>>,
    edges_by_class: Vec<Paged<u32>>,
    free_nodes: Paged<u32>,
    free_edges: Paged<u32>,
    pub(crate) globals: Vec<Value>,
}

impl Graph {
    pub fn new(model: Arc<Model>) -> Self {
        Self {
            nodes: Paged::default(),
            edges: Paged::default(),
            node_values: Paged::default(),
            edge_values: Paged::default(),
            objects: Paged::default(),
            nodes_by_class: vec![Paged::default(); model.nodes.len()],
            edges_by_class: vec![Paged::default(); model.edges.len()],
            free_nodes: Paged::default(),
            free_edges: Paged::default(),
            globals: Vec::new(),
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
        let place = enlist(&mut self.nodes_by_class, class, index);
        let slot = self.nodes.get_mut(index);
        *slot = NodeSlot {
            generation: slot.generation,
            class,
            alive: true,
            place,
            first: [NONE; 2],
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
        *self.node_values.get_mut(node.index) = None;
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
        let place = enlist(&mut self.nodes_by_class, class, node.index);
        let slot = self.nodes.get_mut(node.index);
        slot.class = class;
        slot.place = place;
    }

    pub fn node_count(&self) -> usize {
        self.nodes_by_class
            .iter()
            .map(|list| list.len() as usize)
            .sum()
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
        let place = enlist(&mut self.edges_by_class, class, index);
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
        *self.edge_values.get_mut(edge.index) = None;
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
        let place = enlist(&mut self.edges_by_class, class, edge.index);
        let slot = self.edges.get_mut(edge.index);
        slot.class = class;
        slot.place = place;
    }

    pub fn edge_count(&self) -> usize {
        self.edges_by_class
            .iter()
            .map(|list| list.len() as usize)
            .sum()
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

    fn link(&mut self, edge: u32, end: usize, node: u32) {
        let first = &mut self.nodes.get_mut(node).first[end];
        let next = std::mem::replace(first, edge);
        if next != NONE {
            self.edges.get_mut(next).previous[end] = edge;
        }
        let slot = self.edges.get_mut(edge);
        slot.ends[end] = node;
        slot.next[end] = next;
        slot.previous[end] = NONE;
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
        if next[end] != NONE {
            self.edges.get_mut(next[end]).previous[end] = previous[end];
        }
    }

    fn redirect(&mut self, edge: EdgeId, end: usize, node: NodeId) {
        self.edge(edge);
        let node = self.live(node);
        self.unlink(edge.index, end);
        self.link(edge.index, end, node);
    }

    fn unlist_node(&mut self, index: u32) {
        let NodeSlot { class, place, .. } = *self.nodes.get(index);
        if let Some(moved) = unlist(&mut self.nodes_by_class, class, place) {
            self.nodes.get_mut(moved).place = place;
        }
    }

    fn unlist_edge(&mut self, index: u32) {
        let EdgeSlot { class, place, .. } = *self.edges.get(index);
        if let Some(moved) = unlist(&mut self.edges_by_class, class, place) {
            self.edges.get_mut(moved).place = place;
        }
    }
}

fn enlist(lists: &mut [Paged<u32>], class: TypeId, index: u32) -> u32 {
    lists[class.index()].push(index)
}

/// Returns the element that moved into the gap, if one did.
fn unlist(lists: &mut [Paged<u32>], class: TypeId, place: u32) -> Option<u32> {
    let list = &mut lists[class.index()];
    let last = list.pop().expect("the element is listed");
    (place < list.len()).then(|| {
        *list.get_mut(place) = last;
        last
    })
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
