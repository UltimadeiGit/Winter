//! What compiled rules are made of: the functions that they call, and how a program takes them in.
//!
//! [`Program::write_rust`] writes the Rust. It is for programs, so everything here is as small and as
//! plain as it can be, and says `None` wherever a rule would not do what its types promise.

use std::{collections::HashMap, sync::Arc};

use crate::{
    EdgeId, Engine, Graph, NodeId, Program, TypeId, Value,
    code::{Op, Statement, Way},
    graph::NONE,
};

/// A condition. None if anything is not as expected, and then it is worked out the long way.
pub type Truth = fn(&Graph, &[Value]) -> Option<bool>;
/// An expression.
pub type Worth = fn(&Graph, &[Value]) -> Option<Value>;
/// The statements of an `eval`.
pub type Body = fn(&mut Work);

/// A part of a rule that there is Rust for.
#[derive(Clone, Copy, Debug)]
pub enum Piece {
    Truth(Truth),
    Worth(Worth),
    Body(Body),
}

/// Rust that was written for a program, to be given to [`Program::with_compiled`].
#[derive(Debug)]
pub struct Compiled {
    /// The rules and subpatterns that it is for.
    pub rules: &'static [&'static str],
    /// Each with the mark of the Rust that was written for it.
    pub pieces: &'static [(u64, Piece)],
}

/// How much of what was compiled a program could use.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fit {
    pub pieces: usize,
    /// The rules that are no longer what they were compiled from, at least in part. Those
    /// parts are interpreted.
    pub changed: Vec<String>,
}

impl Program {
    /// Uses compiled rules wherever they still say what the program does.
    pub fn with_compiled(mut self, compiled: &Compiled) -> (Self, Fit) {
        let pieces: HashMap<u64, Piece> = compiled.pieces.iter().copied().collect();
        let mut fit = Fit::default();
        for name in compiled.rules {
            let marks = self.marks(name);
            let fits = marks.iter().filter(|(_, mark)| pieces.contains_key(mark));
            let many = fits.count();
            if many < marks.len() || marks.is_empty() {
                fit.changed.push((*name).into());
            }
            fit.pieces += many;
            self.take_in(name, &|place| {
                let (_, mark) = marks.iter().find(|(at, _)| *at == place)?;
                pieces.get(mark).copied()
            });
        }
        (self, fit)
    }

    /// Has every engine that runs this do everything both ways, as Rust and interpreted, and report
    /// the first rule in which the two differ as an error. This is very slow. What is interpreted
    /// counts.
    pub fn compare_compiled(mut self) -> Self {
        self.twin = true;
        self
    }
}

impl Engine {
    pub(crate) fn compare(&mut self, rule: &str, ready: Option<Value>, long: &Value) {
        if let Some(ready) = ready
            && !is_same(&ready, long)
        {
            self.fail(format!(
                "the Rust for {rule} says {ready:?}, and interpreted it is {long:?}"
            ));
        }
    }

    #[cold]
    pub(crate) fn twin_body(
        &mut self,
        program: &Program,
        graph: &mut Graph,
        (rule, ready): (&str, Body),
        body: &[Statement],
    ) {
        let mut copy = graph.snapshot();
        let (values, said) = (self.values.clone(), self.output.len());
        ready(&mut Work {
            engine: self,
            program,
            graph: &mut copy,
            body,
        });
        let wrong = self.error.take();
        let ready = std::mem::replace(&mut self.values, values);
        let ready_said = self.output.split_off(said);
        self.block(program, graph, body);
        let mut values = ready.iter().zip(&self.values);
        let differs = if wrong != self.error {
            Some(format!("goes wrong in another way: {wrong:?}"))
        } else if wrong.is_some() {
            None
        } else if copy.to_bytes() != graph.to_bytes() {
            Some("leaves another graph".into())
        } else if let Some((ready, long)) = values.find(|(a, b)| !is_same(a, b)) {
            Some(format!("has {ready:?} where there is {long:?}"))
        } else {
            (ready_said != self.output[said..]).then(|| "says something else".into())
        };
        if let Some(differs) = differs {
            self.error = None;
            self.fail(format!("the Rust for {rule} {differs}"));
        }
    }
}

/// Equal to the last bit.
fn is_same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Double(a), Value::Double(b)) => a.to_bits() == b.to_bits(),
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(&**b).all(|(a, b)| is_same(a, b))
        }
        (a, b) => a == b,
    }
}

/// What an `eval` works with.
pub struct Work<'a> {
    pub(crate) engine: &'a mut Engine,
    pub(crate) program: &'a Program,
    pub(crate) graph: &'a mut Graph,
    /// The statements that the Rust was written for.
    pub(crate) body: &'a [Statement],
}

impl Work<'_> {
    /// What an expression is worked out from.
    #[inline(always)]
    pub fn see(&self) -> (&Graph, &[Value]) {
        (self.graph, &self.engine.values[self.engine.base..])
    }

    #[inline(always)]
    pub fn set(&mut self, slot: u32, value: Value) {
        self.engine.set(slot, value);
    }

    /// False if the node is gone or has no such attribute.
    #[inline(always)]
    pub fn put_node(&mut self, node: NodeId, slot: usize, value: Value) -> bool {
        match self.graph.node_place(node, slot) {
            Some(place) => {
                *place = value;
                true
            }
            None => false,
        }
    }

    /// As [`Self::put_node`].
    #[inline(always)]
    pub fn put_edge(&mut self, edge: EdgeId, slot: usize, value: Value) -> bool {
        match self.graph.edge_place(edge, slot) {
            Some(place) => {
                *place = value;
                true
            }
            None => false,
        }
    }

    #[inline(always)]
    pub fn put_global(&mut self, number: usize, value: Value) {
        *self.graph.global_mut(number) = value;
    }

    /// Interprets a statement. Whether that went wrong, after which nothing more may be done.
    #[inline(never)]
    pub fn long(&mut self, path: &[usize]) -> bool {
        let statement = find(self.body, path);
        self.engine.one(self.program, self.graph, statement);
        self.engine.error.is_some()
    }

    /// Interprets the condition of a statement. None if that went wrong.
    #[inline(never)]
    pub fn long_truth(&mut self, path: &[usize]) -> Option<bool> {
        let (Statement::If(condition, ..) | Statement::While(condition, _)) = find(self.body, path)
        else {
            unreachable!("only these have a condition");
        };
        let truth = self.engine.truth(self.program, self.graph, condition);
        self.engine.error.is_none().then_some(truth)
    }

    /// A variable was given something that is not of its type, which only a game can put in an
    /// attribute.
    #[cold]
    pub fn refuse(&mut self, slot: u32) {
        let value = self.engine.get(slot).clone();
        self.engine.fail(format!(
            "a variable got {value:?}, which is not of the type declared"
        ));
    }
}

/// The statement at the end of a path: its number in the body, then which body of that
/// statement and its number there, and so on.
fn find<'a>(body: &'a [Statement], path: &[usize]) -> &'a Statement {
    let statement = &body[path[0]];
    let Some(&inner) = path.get(1) else {
        return statement;
    };
    let body = match (statement, inner) {
        (Statement::If(_, then, _), 0) => then,
        (Statement::If(_, _, otherwise), _) => otherwise,
        (
            Statement::ForRange(.., body)
            | Statement::ForEach(.., body)
            | Statement::While(_, body),
            _,
        ) => body,
        _ => unreachable!("nothing else has a body"),
    };
    find(body, &path[2..])
}

// What expressions read

#[inline(always)]
pub fn at(values: &[Value], slot: usize) -> Option<&Value> {
    values.get(slot)
}

#[inline(always)]
pub fn double(value: &Value) -> Option<f64> {
    match value {
        Value::Double(d) => Some(*d),
        _ => None,
    }
}

#[inline(always)]
pub fn int(value: &Value) -> Option<i32> {
    match value {
        Value::Int(i) => Some(*i),
        _ => None,
    }
}

#[inline(always)]
pub fn truth(value: &Value) -> Option<bool> {
    match value {
        Value::Boolean(b) => Some(*b),
        _ => None,
    }
}

/// The number of an item of this enum.
#[inline(always)]
pub fn item(value: &Value, of: u16) -> Option<i32> {
    match value {
        Value::Enum(id, number) if *id == of => Some(*number),
        _ => None,
    }
}

#[inline(always)]
pub fn node(value: &Value) -> Option<NodeId> {
    match value {
        Value::Node(node) => Some(*node),
        _ => None,
    }
}

#[inline(always)]
pub fn edge(value: &Value) -> Option<EdgeId> {
    match value {
        Value::Edge(edge) => Some(*edge),
        _ => None,
    }
}

/// The attributes of a node, which may have been deleted just now.
#[inline(always)]
pub fn of_node(graph: &Graph, node: NodeId) -> Option<&[Value]> {
    Some(graph.last_node_values(node)?)
}

#[inline(always)]
pub fn of_edge(graph: &Graph, edge: EdgeId) -> Option<&[Value]> {
    Some(graph.last_edge_values(edge)?)
}

#[inline(always)]
pub fn of_object<'a>(graph: &'a Graph, value: &Value) -> Option<&'a [Value]> {
    match value {
        Value::Object(object) => graph.objects.get(object.0).values.as_deref(),
        _ => None,
    }
}

/// An item of an array.
#[inline(always)]
pub fn in_array(array: &Value, index: i32) -> Option<&Value> {
    match array {
        Value::Array(items) => items.get(index as usize),
        _ => None,
    }
}

#[inline(always)]
pub fn items(array: &Value) -> &[Value] {
    match array {
        Value::Array(items) => items,
        _ => &[],
    }
}

#[inline(always)]
pub fn array(value: &Value) -> Option<&[Value]> {
    match value {
        Value::Array(items) => Some(items),
        _ => None,
    }
}

/// Whether a value is this text.
#[inline(always)]
pub fn is_text(value: &Value, text: &str) -> bool {
    matches!(value, Value::String(this) if **this == *text)
}

/// How long an array or a text is.
#[inline(always)]
pub fn size(value: &Value) -> Option<i32> {
    match value {
        Value::Array(items) => Some(items.len() as i32),
        Value::String(text) => Some(text.chars().count() as i32),
        Value::Null => Some(0),
        _ => None,
    }
}

#[inline(always)]
pub fn source(graph: &Graph, edge: EdgeId) -> Option<NodeId> {
    graph.has_edge(edge).then(|| graph.source(edge))
}

#[inline(always)]
pub fn target(graph: &Graph, edge: EdgeId) -> Option<NodeId> {
    graph.has_edge(edge).then(|| graph.target(edge))
}

// Classes

#[inline(always)]
pub fn class_of_node(graph: &Graph, node: NodeId) -> u16 {
    graph.nodes.get(node.index).class.0
}

#[inline(always)]
pub fn class_of_edge(graph: &Graph, edge: EdgeId) -> u16 {
    graph.edges.get(edge.index).class.0
}

/// Whether a class is in a set, which has a bit for each.
#[inline(always)]
pub fn among(class: u16, set: &[u64]) -> bool {
    set.get(usize::from(class / 64))
        .is_some_and(|bits| bits >> (class % 64) & 1 == 1)
}

// Neighbours

/// The edges at a node, and the nodes beyond them, by their places.
#[derive(Clone)]
struct Around<'a> {
    graph: &'a Graph,
    /// The directed classes among those wanted, if one way matters.
    edges: &'static [u64],
    nodes: &'static [u64],
    next: u32,
    end: usize,
    /// The other end is to come.
    second: Option<u32>,
}

impl<'a> Around<'a> {
    #[inline(always)]
    fn new(
        graph: &'a Graph,
        node: NodeId,
        way: Way,
        edges: &'static [u64],
        nodes: &'static [u64],
    ) -> Option<Self> {
        graph.has_node(node).then(|| {
            let first = graph.nodes.get(node.index).first;
            let end = usize::from(way == Way::In);
            Self {
                graph,
                edges,
                nodes,
                next: first[end],
                end,
                second: (way == Way::Both).then_some(first[1]),
            }
        })
    }
}

impl Iterator for Around<'_> {
    type Item = (u32, u32);

    #[inline]
    fn next(&mut self) -> Option<(u32, u32)> {
        loop {
            while self.next != NONE {
                let index = self.next;
                let slot = self.graph.edges.get(index);
                self.next = slot.next[self.end];
                let beyond = slot.ends[1 - self.end];
                // With both ways asked for, a loop was there already.
                let again =
                    self.end == 1 && self.second == Some(NONE) && slot.ends[0] == slot.ends[1];
                if !again
                    && among(slot.class.0, self.edges)
                    && among(self.graph.nodes.get(beyond).class.0, self.nodes)
                {
                    return Some((index, beyond));
                }
            }
            match self.second {
                Some(first) if self.end == 0 => {
                    (self.next, self.end, self.second) = (first, 1, Some(NONE));
                }
                _ => return None,
            }
        }
    }
}

const WAYS: [Way; 3] = [Way::Out, Way::In, Way::Both];

/// The edges at a node. `WAY` is 0 for those that leave it, 1 for those that arrive, 2 for both.
#[inline(always)]
pub fn edges<'a, const WAY: usize>(
    graph: &'a Graph,
    node: NodeId,
    edges: &'static [u64],
    nodes: &'static [u64],
) -> Option<impl Iterator<Item = EdgeId> + 'a> {
    let around = Around::new(graph, node, WAYS[WAY], edges, nodes)?;
    Some(around.map(|(edge, _)| graph.edge_id(edge)))
}

/// The nodes beyond the edges at a node, each once.
#[inline(always)]
pub fn adjacent<'a, const WAY: usize>(
    graph: &'a Graph,
    node: NodeId,
    edges: &'static [u64],
    nodes: &'static [u64],
) -> Option<impl Iterator<Item = NodeId> + 'a> {
    let all = Around::new(graph, node, WAYS[WAY], edges, nodes)?;
    let mut around = all.clone();
    Some(std::iter::from_fn(move || {
        loop {
            let (edge, node) = around.next()?;
            let mut before = all.clone().take_while(|(e, _)| *e != edge);
            if before.all(|(_, n)| n != node) {
                return Some(graph.node_id(node));
            }
        }
    }))
}

#[inline(always)]
pub fn nodes(graph: &Graph, class: u16) -> impl Iterator<Item = NodeId> + '_ {
    graph.nodes_of(TypeId(class))
}

#[inline(always)]
pub fn all_edges(graph: &Graph, class: u16) -> impl Iterator<Item = EdgeId> + '_ {
    graph.edges_of(TypeId(class))
}

/// How many nodes there are of a class and those derived from it.
#[inline(always)]
pub fn count_nodes(graph: &Graph, class: u16) -> i32 {
    let classes = graph.model().nodes.subclasses(TypeId(class));
    classes.iter().map(|c| graph.exactly_nodes(*c) as i32).sum()
}

/// From one number to another, both included, and down if the second is less.
#[inline(always)]
pub fn range(from: i32, to: i32) -> impl Iterator<Item = i32> {
    let step = if to < from { -1 } else { 1 };
    let many = (i64::from(to) - i64::from(from)).abs();
    (0..=many).map(move |i| (i64::from(from) + step * i) as i32)
}

// Sums

pub use crate::value::{least, most};
pub use libm::{atan, cos, log, pow, sin, tan};

#[inline(always)]
pub fn sign(x: f64) -> f64 {
    if x == 0.0 { 0.0 } else { x.signum() }
}

/// An expression or a condition that there is Rust for, and what it was written from.
#[derive(Clone, Debug)]
pub(crate) struct Ready {
    pub rule: Arc<str>,
    pub piece: Piece,
    pub long: Op,
}

/// A class from its number.
#[inline(always)]
pub fn class(number: u16) -> TypeId {
    TypeId(number)
}
