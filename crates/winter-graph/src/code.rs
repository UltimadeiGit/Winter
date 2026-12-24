//! Rules after checking: names have become numbers, and types are settled.

use std::{collections::HashMap, sync::Arc};

use crate::{Model, TypeId, Value, ValueType};

/// Where a variable or element is kept, counted from the start of the frame of
/// the rule, subpattern, function or procedure it belongs to.
pub(crate) type Slot = u32;

/// A set of classes, one bit each.
#[derive(Clone, Debug)]
pub(crate) struct ClassSet(pub Arc<[u64]>);

impl ClassSet {
    #[inline]
    pub fn has(&self, class: TypeId) -> bool {
        self.0[class.index() / 64] >> (class.index() % 64) & 1 == 1
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Node,
    Edge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Compare {
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Arithmetic {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Way {
    Out,
    In,
    Both,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Builtin {
    Random,
    RandomBelow,
    /// With the edge and node classes to follow.
    Reachable(Way),
    Count(Way),
    Edges(Way),
    Adjacent(Way),
    AllNodes,
    AllEdges,
    Source,
    Target,
    Opposite,
    Min,
    Max,
    Abs,
    Floor,
    Ceil,
    Round,
    Sqrt,
    Sin,
    Cos,
    Tan,
    Arctan,
    Pow,
    Log,
    Sign,
    Size,
    Empty,
    Peek,
    IndexOf,
}

#[derive(Clone, Debug)]
pub(crate) enum Op {
    Const(Value),
    Slot(Slot),
    Global(u32),
    NodeAttribute(Box<Op>, u32),
    EdgeAttribute(Box<Op>, u32),
    ObjectAttribute(Box<Op>, u32),
    Index(Box<Op>, Box<Op>),
    Array(Vec<Op>),
    New(TypeId, Vec<(u32, Op)>),
    /// Without anything, of the graph the rule is at work in.
    CopyGraph(Option<Box<Op>>),
    ToDouble(Box<Op>),
    ToInt(Box<Op>),
    ToText(Box<Op>),
    Not(Box<Op>),
    Negate(Box<Op>),
    And(Box<Op>, Box<Op>),
    Or(Box<Op>, Box<Op>),
    Choose(Box<Op>, Box<Op>, Box<Op>),
    Equal(Box<Op>, Box<Op>),
    NotEqual(Box<Op>, Box<Op>),
    Compare(Compare, Box<Op>, Box<Op>),
    /// These two are for operands known to be doubles, which is most of what
    /// simulations work out.
    CompareDoubles(Compare, Box<Op>, Box<Op>),
    DoubleArithmetic(Arithmetic, Box<Op>, Box<Op>),
    /// Whether one class derives from another.
    Derives(Compare, Kind, Box<Op>, Box<Op>),
    Arithmetic(Arithmetic, Box<Op>, Box<Op>),
    Concatenate(Box<Op>, Box<Op>),
    In(Box<Op>, Box<Op>),
    TypeOf(Box<Op>),
    Call(usize, Vec<Op>),
    Builtin(Builtin, Vec<Op>),
}

impl Op {
    /// Calls `found` with every slot this reads.
    pub fn slots(&self, found: &mut dyn FnMut(Slot)) {
        let mut each = |ops: &[&Op]| ops.iter().for_each(|op| op.slots(found));
        match self {
            Op::Slot(slot) => found(*slot),
            Op::Const(_) | Op::Global(_) | Op::CopyGraph(None) => {}
            Op::NodeAttribute(a, _)
            | Op::EdgeAttribute(a, _)
            | Op::ObjectAttribute(a, _)
            | Op::ToDouble(a)
            | Op::ToInt(a)
            | Op::ToText(a)
            | Op::Not(a)
            | Op::Negate(a)
            | Op::TypeOf(a)
            | Op::CopyGraph(Some(a)) => each(&[a]),
            Op::Index(a, b)
            | Op::And(a, b)
            | Op::Or(a, b)
            | Op::Equal(a, b)
            | Op::NotEqual(a, b)
            | Op::Compare(_, a, b)
            | Op::CompareDoubles(_, a, b)
            | Op::DoubleArithmetic(_, a, b)
            | Op::Derives(_, _, a, b)
            | Op::Arithmetic(_, a, b)
            | Op::Concatenate(a, b)
            | Op::In(a, b) => each(&[a, b]),
            Op::Choose(a, b, c) => each(&[a, b, c]),
            Op::Array(all) | Op::Call(_, all) | Op::Builtin(_, all) => {
                all.iter().for_each(|op| op.slots(found))
            }
            Op::New(_, values) => values.iter().for_each(|(_, op)| op.slots(found)),
        }
    }
}

/// Somewhere a value can be put.
#[derive(Clone, Debug)]
pub(crate) enum Place {
    Slot(Slot),
    Global(u32),
    NodeAttribute(Op, u32),
    EdgeAttribute(Op, u32),
    ObjectAttribute(Op, u32),
    Index(Box<Place>, Op),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Change {
    AddNode,
    AddEdge,
    Remove,
    RetypeNode,
    RetypeEdge,
    SetSource,
    SetTarget,
    Emit,
    CloneNode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ArrayChange {
    Add,
    AddAll,
    Remove,
    Clear,
}

#[derive(Clone, Debug)]
pub(crate) enum Statement {
    Set(Place, Op),
    Call(usize, Vec<Op>, Vec<Place>),
    Change(Change, Vec<Op>, Vec<Place>),
    ChangeArray(ArrayChange, Place, Vec<Op>),
    If(Op, Vec<Statement>, Vec<Statement>),
    ForRange(Slot, Op, Op, Vec<Statement>),
    ForEach(Slot, Op, Vec<Statement>),
    While(Op, Vec<Statement>),
    Break,
    Continue,
    Return(Vec<Op>),
    Execute(Sequence),
}

#[derive(Clone, Debug)]
pub(crate) enum Sequence {
    Apply {
        rule: usize,
        arguments: Vec<Op>,
        outputs: Vec<Place>,
        how: crate::syntax::ast::Apply,
    },
    Value(Op),
    Assign(Place, Op),
    Store(Box<Sequence>, Place),
    Literal(bool),
    Not(Box<Sequence>),
    /// `a ;> b ;> c`: one after another, whatever comes of them but the last.
    Each(Vec<Sequence>),
    Binary {
        operator: crate::syntax::ast::Join,
        random: bool,
        sides: Box<[Sequence; 2]>,
    },
    Repeat {
        body: Box<Sequence>,
        least: u32,
        most: Option<u32>,
    },
    If(Box<Sequence>, Box<Sequence>, Option<Box<Sequence>>),
    While(Box<Sequence>, Box<Sequence>),
    ForMatches {
        slot: Slot,
        rule: usize,
        arguments: Vec<Op>,
        body: Box<Sequence>,
    },
    ForEach {
        slot: Slot,
        container: Op,
        body: Box<Sequence>,
    },
    Weighted(Vec<(f64, Sequence)>),
    /// Runs with another graph as the current one.
    Within {
        graph: Op,
        /// Things outside, and where to keep their attributes while in there.
        keep: Vec<(Op, Slot)>,
        body: Box<Sequence>,
    },
    Compute(Vec<Statement>),
}

/// A node or edge to be found.
#[derive(Clone, Debug)]
pub(crate) struct Element {
    pub slot: Slot,
    pub kind: Kind,
    pub accepts: ClassSet,
    /// The accepted classes that can have elements.
    pub classes: Vec<TypeId>,
    /// Elements this one is allowed to be the same as.
    pub may_equal: Vec<Slot>,
    /// `x:T<y>`: this is `y`, seen as a more particular class.
    pub cast_from: Option<Slot>,
    /// `typeof(y)`: must be of whatever class `y` turns out to be.
    pub like: Option<Slot>,
}

/// An edge drawn between two nodes, either of which may be left open.
#[derive(Clone, Debug)]
pub(crate) struct Link {
    pub edge: Slot,
    pub ends: [Option<Slot>; 2],
    /// Whether the nodes may be the other way round.
    pub either_way: bool,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Pattern {
    pub elements: Vec<Element>,
    /// Pairs of things given to the pattern that are allowed to be the same.
    pub given_may_equal: Vec<(Slot, Slot)>,
    pub links: Vec<Link>,
    pub checks: Vec<Op>,
    pub defines: Vec<(Slot, Op)>,
    pub absences: Vec<Absence>,
    pub parts: Vec<Part>,
    pub yields: Vec<Vec<Statement>>,
}

/// `negative` and `independent`.
#[derive(Clone, Debug)]
pub(crate) struct Absence {
    pub pattern: Pattern,
    /// Outside elements that those inside must differ from.
    pub mentioned: Vec<(Kind, Slot)>,
    /// True for `independent`.
    pub wanted: bool,
}

#[derive(Clone, Debug)]
pub(crate) enum Part {
    /// The slot records which case matched.
    Alternative(Slot, Vec<Pattern>),
    Iterated(Repeated),
    Use {
        site: u16,
        subpattern: usize,
        arguments: Vec<Op>,
    },
}

#[derive(Clone, Debug)]
pub(crate) struct Repeated {
    pub site: u16,
    /// The slots belonging to one repetition.
    pub slots: [Slot; 2],
    pub least: u32,
    pub most: Option<u32>,
    pub pattern: Pattern,
}

#[derive(Clone, Debug)]
pub(crate) enum NewClass {
    Fixed(TypeId),
    Like(Slot),
    CloneOf(Slot),
}

#[derive(Clone, Debug)]
pub(crate) struct NewElement {
    pub slot: Slot,
    pub class: NewClass,
    pub values: Vec<(u32, Op)>,
    /// For edges.
    pub ends: [Slot; 2],
}

#[derive(Clone, Debug)]
pub(crate) struct Retype {
    pub slot: Slot,
    pub from: Vec<Slot>,
    pub class: NewClass,
    pub values: Vec<(u32, Op)>,
    /// Where to keep the old attribute values, if anything reads them.
    pub keep: Vec<(Slot, Slot)>,
}

#[derive(Clone, Debug)]
pub(crate) enum Here {
    Evaluate(Vec<Statement>),
    Emit(Vec<Op>),
    Apply {
        site: u16,
        subpattern: usize,
        arguments: Vec<Op>,
        outputs: Vec<Slot>,
    },
}

#[derive(Clone, Debug)]
pub(crate) enum Later {
    Execute(Sequence),
    Emit(Vec<Op>),
}

#[derive(Clone, Debug)]
#[expect(clippy::large_enum_variant, reason = "there are only ever a few")]
pub(crate) enum PartRewrite {
    Alternative(Slot, Vec<Rewrite>),
    Iterated {
        site: u16,
        slots: [Slot; 2],
        rewrite: Rewrite,
    },
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Rewrite {
    /// Whether there is nothing in here but `evaluate`.
    pub only_evaluates: bool,
    pub defines: Vec<(Slot, Op)>,
    pub nodes: Vec<NewElement>,
    pub node_retypes: Vec<Retype>,
    pub edge_retypes: Vec<Retype>,
    /// Edge, which end, and the node to move it to.
    pub moves: Vec<(Slot, usize, Slot)>,
    pub edges: Vec<NewElement>,
    pub parts: Vec<PartRewrite>,
    pub here: Vec<Here>,
    pub evaluate: Vec<Vec<Statement>>,
    pub delete: Vec<Slot>,
    pub returns: Vec<Op>,
    pub later: Vec<Later>,
    /// In a subpattern: the results handed back.
    pub outputs: Vec<Slot>,
    /// In a subpattern: where the rewrite's arguments go.
    pub parameters: Vec<Slot>,
}

#[derive(Clone, Debug)]
pub(crate) struct Parameter {
    /// For nodes and edges.
    pub accepts: Option<(Kind, ClassSet)>,
}

#[derive(Clone, Debug)]
pub(crate) struct Rule {
    pub name: Arc<str>,
    pub parameters: Vec<Parameter>,
    pub frame: usize,
    pub pattern: Pattern,
    pub rewrite: Rewrite,
    /// Whether applying it to one match could spoil another.
    pub changes: bool,
    /// Names of what it matches, for reading from outside.
    pub names: HashMap<Arc<str>, Slot>,
}

#[derive(Clone, Debug)]
pub(crate) struct Routine {
    pub frame: usize,
    pub body: Vec<Statement>,
}

/// Checked rules, ready to run. Shared freely between threads; each needs its
/// own [`Engine`](crate::Engine) to run them.
#[derive(Debug)]
pub struct Program {
    pub(crate) model: Arc<Model>,
    pub(crate) rules: Vec<Rule>,
    pub(crate) rule_names: HashMap<Arc<str>, usize>,
    pub(crate) subpatterns: Vec<Rule>,
    pub(crate) functions: Vec<Routine>,
    pub(crate) procedures: Vec<Routine>,
    pub(crate) globals: Vec<(Arc<str>, ValueType)>,
}

impl Program {
    pub fn model(&self) -> &Arc<Model> {
        &self.model
    }

    pub fn rule_names(&self) -> impl Iterator<Item = &str> {
        self.rules.iter().map(|r| &*r.name)
    }

    /// The number of a global variable, for [`Graph::global`](crate::Graph::global).
    pub fn global(&self, name: &str) -> Option<usize> {
        self.globals.iter().position(|(n, _)| &**n == name)
    }

    /// An empty graph with this program's global variables.
    pub fn new_graph(&self) -> crate::Graph {
        let mut graph = crate::Graph::new(self.model.clone());
        for (_, value_type) in &self.globals {
            graph.add_global(self.model.initial(value_type));
        }
        graph
    }
}
