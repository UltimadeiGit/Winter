//! Rewriting in the background while the game carries on.
//!
//! A job works on a snapshot in its own thread. When the game is ready, the
//! job's changes are merged into the live graph in one go. Changes made to the
//! live graph in the meantime are kept, unless both sides changed the same
//! thing, in which case nothing is merged and the caller decides what to do.

use std::{any::Any, collections::HashMap, fmt, sync::Arc, thread};

use crate::{EdgeId, Graph, GraphId, NodeId, ObjectId, Value};

/// A rewrite running on another thread. Dropping it lets the thread finish but
/// throws its work away.
pub struct Job<T> {
    start: Graph,
    thread: thread::JoinHandle<(Graph, T)>,
}

/// Where elements created by a job ended up. The job's own numbers for them
/// mean nothing in the live graph.
#[derive(Debug, Default)]
pub struct Moved {
    nodes: HashMap<NodeId, NodeId>,
    edges: HashMap<EdgeId, EdgeId>,
    objects: HashMap<ObjectId, ObjectId>,
    graphs: HashMap<GraphId, GraphId>,
}

/// Something both the job and the live graph changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Conflict {
    Node(NodeId),
    Edge(EdgeId),
    Object(ObjectId),
    /// A graph inside the graph.
    Graph(GraphId),
    Global(usize),
}

pub enum JobError {
    /// The live graph is unchanged. Usually worth running the job again.
    Conflict(Conflict),
    /// The job panicked, with this message.
    Failed(Box<dyn Any + Send>),
}

impl fmt::Debug for JobError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl fmt::Display for JobError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Conflict(what) => {
                write!(f, "the graph and a background job both changed {what:?}")
            }
            Self::Failed(panic) => {
                let message = panic.downcast_ref::<String>().map(String::as_str);
                let message = message.or_else(|| panic.downcast_ref::<&str>().copied());
                write!(
                    f,
                    "a background job failed: {}",
                    message.unwrap_or("no reason given")
                )
            }
        }
    }
}

impl std::error::Error for JobError {}

impl Graph {
    /// Starts changing a copy of this graph on another thread.
    pub fn in_background<T: Send + 'static>(
        &self,
        work: impl FnOnce(&mut Graph) -> T + Send + 'static,
    ) -> Job<T> {
        let start = self.snapshot();
        let mut graph = self.snapshot();
        // Recursive patterns need more stack than a thread usually gets.
        let builder = thread::Builder::new()
            .name("graph job".into())
            .stack_size(64 << 20);
        let thread = builder
            .spawn(move || {
                let result = work(&mut graph);
                (graph, result)
            })
            .expect("a thread can be started");
        Job { start, thread }
    }
}

impl<T> Job<T> {
    /// Whether [`Job::merge_into`] would return without waiting.
    pub fn is_finished(&self) -> bool {
        self.thread.is_finished()
    }

    /// Takes the job's graph as it is, leaving the live graph out of it. For
    /// looking ahead: what would happen if things were left alone.
    pub fn into_result(self) -> Result<(Graph, T), JobError> {
        self.thread.join().map_err(JobError::Failed)
    }

    /// Brings the job's changes into the live graph, waiting for it if needed.
    ///
    /// The time this takes depends on how much the job changed, not on how long
    /// it ran. A conflict means both sides changed, deleted or built upon the
    /// same thing. Something the job only looked at may have changed unnoticed.
    pub fn merge_into(self, live: &mut Graph) -> Result<(T, Moved), JobError> {
        let (done, result) = self.thread.join().map_err(JobError::Failed)?;
        let changes = Changes::find(&self.start, &done);
        changes
            .check(&self.start, &done, live)
            .map_err(JobError::Conflict)?;
        Ok((result, changes.apply(&self.start, &done, live)))
    }
}

#[derive(Default)]
struct Changes {
    deleted_nodes: Vec<u32>,
    deleted_edges: Vec<u32>,
    created_nodes: Vec<u32>,
    created_edges: Vec<u32>,
    changed_nodes: Vec<u32>,
    changed_edges: Vec<u32>,
    changed_objects: Vec<u32>,
    created_objects: Vec<u32>,
    changed_graphs: Vec<u32>,
    created_graphs: Vec<u32>,
    globals: Vec<usize>,
}

/// Whether an element is the same one, unaltered, in two graphs. A node's edges
/// are not part of it.
pub(crate) fn same_node(a: &Graph, b: &Graph, index: u32) -> bool {
    let (x, y) = (a.nodes.get(index), b.nodes.get(index));
    (x.generation, x.alive, x.class) == (y.generation, y.alive, y.class)
        && same(a.node_values.get(index), b.node_values.get(index))
}

pub(crate) fn same_edge(a: &Graph, b: &Graph, index: u32) -> bool {
    let (x, y) = (a.edges.get(index), b.edges.get(index));
    (x.generation, x.alive, x.class, x.ends) == (y.generation, y.alive, y.class, y.ends)
        && same(a.edge_values.get(index), b.edge_values.get(index))
}

fn same_object(a: &Graph, b: &Graph, index: u32) -> bool {
    same(&a.objects.get(index).values, &b.objects.get(index).values)
}

fn same_graph(a: &Graph, b: &Graph, index: u32) -> bool {
    match (a.graphs.get(index), b.graphs.get(index)) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b) || same_inside(a, b),
        _ => false,
    }
}

/// Whether two copies of a graph hold the same. Working in one gives it memory of
/// its own, even if nothing in it is changed. Random numbers do not count, as
/// they do not for the graph a job works on.
fn same_inside(a: &Graph, b: &Graph) -> bool {
    let changed = b.changes_since(a);
    a.nodes.len() == b.nodes.len()
        && a.edges.len() == b.edges.len()
        && a.objects.len() == b.objects.len()
        && a.graphs.len() == b.graphs.len()
        && changed.nodes.is_empty()
        && changed.edges.is_empty()
        && b.objects
            .changed_since(&a.objects)
            .all(|i| same_object(a, b, i))
        && b.graphs
            .changed_since(&a.graphs)
            .all(|i| same_graph(a, b, i))
        && a.globals == b.globals
}

fn same(a: &Option<Arc<[Value]>>, b: &Option<Arc<[Value]>>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b) || a == b,
        (None, None) => true,
        _ => false,
    }
}

impl Changes {
    fn find(start: &Graph, done: &Graph) -> Self {
        let mut changes = Self::default();
        let mut nodes: Vec<u32> = done.nodes.changed_since(&start.nodes).collect();
        nodes.extend(done.node_values.changed_since(&start.node_values));
        nodes.sort_unstable();
        nodes.dedup();
        for index in nodes {
            let new = done.nodes.get(index);
            let old = (index < start.nodes.len())
                .then(|| start.nodes.get(index))
                .filter(|n| n.alive);
            match old {
                Some(old) if new.alive && old.generation == new.generation => {
                    if !same_node(start, done, index) {
                        changes.changed_nodes.push(index);
                    }
                    continue;
                }
                Some(_) => changes.deleted_nodes.push(index),
                None => {}
            }
            if new.alive {
                changes.created_nodes.push(index);
            }
        }
        let mut edges: Vec<u32> = done.edges.changed_since(&start.edges).collect();
        edges.extend(done.edge_values.changed_since(&start.edge_values));
        edges.sort_unstable();
        edges.dedup();
        for index in edges {
            let new = done.edges.get(index);
            let old = (index < start.edges.len())
                .then(|| start.edges.get(index))
                .filter(|e| e.alive);
            match old {
                Some(old) if new.alive && old.generation == new.generation => {
                    if !same_edge(start, done, index) {
                        changes.changed_edges.push(index);
                    }
                    continue;
                }
                Some(_) => changes.deleted_edges.push(index),
                None => {}
            }
            if new.alive {
                changes.created_edges.push(index);
            }
        }
        for index in done.objects.changed_since(&start.objects) {
            if index >= start.objects.len() {
                changes.created_objects.push(index);
            } else if !same_object(start, done, index) {
                changes.changed_objects.push(index);
            }
        }
        for index in done.graphs.changed_since(&start.graphs) {
            if index >= start.graphs.len() {
                changes.created_graphs.push(index);
            } else if !same_graph(start, done, index) {
                changes.changed_graphs.push(index);
            }
        }
        changes.globals = (0..done.globals.len())
            .filter(|&g| start.globals.get(g) != Some(&done.globals[g]))
            .collect();
        changes
    }

    fn check(&self, start: &Graph, done: &Graph, live: &Graph) -> Result<(), Conflict> {
        for &index in self.changed_nodes.iter().chain(&self.deleted_nodes) {
            if !same_node(start, live, index) {
                return Err(Conflict::Node(start.node_id(index)));
            }
        }
        for &index in self.changed_edges.iter().chain(&self.deleted_edges) {
            if !same_edge(start, live, index) {
                return Err(Conflict::Edge(start.edge_id(index)));
            }
        }
        // Deleting a node takes its edges with it, so there must be none that
        // the job did not know about.
        for &index in &self.deleted_nodes {
            let node = start.node_id(index);
            for edge in live.incident(node) {
                let known = start.has_edge(edge)
                    && [start.source(edge), start.target(edge)].contains(&node);
                if !known {
                    return Err(Conflict::Node(node));
                }
            }
        }
        // Edges the job made or moved need both their ends.
        for &index in self.created_edges.iter().chain(&self.changed_edges) {
            for end in done.edges.get(index).ends {
                let node = done.node_id(end);
                if start.has_node(node) && !live.has_node(node) {
                    return Err(Conflict::Node(node));
                }
            }
        }
        for &index in &self.changed_objects {
            if !same_object(start, live, index) {
                return Err(Conflict::Object(ObjectId(index)));
            }
        }
        for &index in &self.changed_graphs {
            if !same_graph(start, live, index) {
                return Err(Conflict::Graph(GraphId(index)));
            }
        }
        for &global in &self.globals {
            if start.globals.get(global) != live.globals.get(global) {
                return Err(Conflict::Global(global));
            }
        }
        Ok(())
    }

    fn apply(&self, start: &Graph, done: &Graph, live: &mut Graph) -> Moved {
        let mut moved = Moved::default();
        for &index in &self.deleted_edges {
            live.delete_edge(start.edge_id(index));
        }
        // Create everything before copying values, which may refer to it.
        for &index in &self.created_objects {
            let object = live.add_object(done.objects.get(index).class);
            moved.objects.insert(ObjectId(index), object);
        }
        for &index in &self.created_graphs {
            let shared = done.graphs.get(index).clone();
            let graph = GraphId(live.graphs.push(shared));
            moved.graphs.insert(GraphId(index), graph);
        }
        for &index in &self.changed_graphs {
            *live.graphs.get_mut(index) = done.graphs.get(index).clone();
        }
        for &index in &self.created_nodes {
            let node = live.add_node(done.nodes.get(index).class);
            moved.nodes.insert(done.node_id(index), node);
        }
        for &index in &self.created_edges {
            let slot = *done.edges.get(index);
            let [source, target] = slot.ends.map(|end| moved.node(done.node_id(end)));
            let edge = live.add_edge(slot.class, source, target);
            moved.edges.insert(done.edge_id(index), edge);
        }
        for &index in &self.changed_nodes {
            let node = done.node_id(index);
            let class = done.nodes.get(index).class;
            if live.node_class(node) != class {
                live.retype_node(node, class);
            }
        }
        for &index in &self.changed_edges {
            let edge = done.edge_id(index);
            let slot = *done.edges.get(index);
            if live.edge_class(edge) != slot.class {
                live.retype_edge(edge, slot.class);
            }
            let [source, target] = slot.ends.map(|end| moved.node(done.node_id(end)));
            if live.source(edge) != source {
                live.set_source(edge, source);
            }
            if live.target(edge) != target {
                live.set_target(edge, target);
            }
        }
        // Only now have the edges that were moved off these nodes left them.
        for &index in &self.deleted_nodes {
            live.delete_node(start.node_id(index));
        }
        for &index in self.changed_nodes.iter().chain(&self.created_nodes) {
            let node = moved.node(done.node_id(index));
            *live.node_values.get_mut(node.index) =
                moved.values(start, done.node_values.get(index));
        }
        for &index in self.changed_edges.iter().chain(&self.created_edges) {
            let edge = moved.edge(done.edge_id(index));
            *live.edge_values.get_mut(edge.index) =
                moved.values(start, done.edge_values.get(index));
        }
        for &index in self.changed_objects.iter().chain(&self.created_objects) {
            let object = moved.object(ObjectId(index));
            live.objects.get_mut(object.0).values =
                moved.values(start, &done.objects.get(index).values);
        }
        for &global in &self.globals {
            let value = moved
                .value(start, &done.globals[global])
                .unwrap_or_else(|| done.globals[global].clone());
            match live.globals.get_mut(global) {
                Some(slot) => *slot = value,
                None => live.globals.push(value),
            }
        }
        moved
    }
}

impl Moved {
    /// What the job called `node`, as the live graph knows it. The node must
    /// still have existed when the job ended.
    pub fn node(&self, node: NodeId) -> NodeId {
        self.nodes.get(&node).copied().unwrap_or(node)
    }

    pub fn edge(&self, edge: EdgeId) -> EdgeId {
        self.edges.get(&edge).copied().unwrap_or(edge)
    }

    pub fn object(&self, object: ObjectId) -> ObjectId {
        self.objects.get(&object).copied().unwrap_or(object)
    }

    fn values(&self, start: &Graph, values: &Option<Arc<[Value]>>) -> Option<Arc<[Value]>> {
        let values = values.as_ref()?;
        // Most values mention nothing new, and can go on being shared.
        if values.iter().all(|v| self.value(start, v).is_none()) {
            return Some(values.clone());
        }
        let moved = values
            .iter()
            .map(|v| self.value(start, v).unwrap_or_else(|| v.clone()));
        Some(moved.collect())
    }

    /// The replacement for a value that mentions something new.
    fn value(&self, start: &Graph, value: &Value) -> Option<Value> {
        // Something the job created and deleted again exists nowhere, but the
        // live graph may have since given out the same number.
        match value {
            Value::Node(node)
                if !start
                    .nodes
                    .get_checked(node.index)
                    .is_some_and(|slot| knew(slot.generation, slot.alive, node.generation)) =>
            {
                Some(self.nodes.get(node).map_or(Value::Null, |&n| n.into()))
            }
            Value::Edge(edge)
                if !start
                    .edges
                    .get_checked(edge.index)
                    .is_some_and(|slot| knew(slot.generation, slot.alive, edge.generation)) =>
            {
                Some(self.edges.get(edge).map_or(Value::Null, |&e| e.into()))
            }
            Value::Object(object) => self.objects.get(object).map(|&o| o.into()),
            Value::Graph(graph) => self.graphs.get(graph).map(|&g| g.into()),
            Value::Array(items) if items.iter().any(|i| self.value(start, i).is_some()) => {
                let items = items
                    .iter()
                    .map(|i| self.value(start, i).unwrap_or_else(|| i.clone()));
                Some(Value::Array(Arc::new(items.collect())))
            }
            _ => None,
        }
    }
}

/// Whether an element had come into being by the time of a slot's state.
fn knew(current: u32, alive: bool, generation: u32) -> bool {
    generation < current || generation == current && alive
}
