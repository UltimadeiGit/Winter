//! Rules after checking: names have become numbers, and types are settled.

use std::{collections::HashMap, sync::Arc};

use crate::{
    Model, TypeId, Value, ValueType,
    compiled::{Body, Ready},
    flat::Flat,
};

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

impl Compare {
    #[inline]
    pub fn holds(self, a: f64, b: f64) -> bool {
        match self {
            Compare::Less => a < b,
            Compare::LessEqual => a <= b,
            Compare::Greater => a > b,
            Compare::GreaterEqual => a >= b,
        }
    }
}

impl Arithmetic {
    #[inline]
    pub fn of(self, a: f64, b: f64) -> f64 {
        match self {
            Arithmetic::Add => a + b,
            Arithmetic::Subtract => a - b,
            Arithmetic::Multiply => a * b,
            Arithmetic::Divide => a / b,
            Arithmetic::Remainder => a % b,
        }
    }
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
    /// A condition, and a faster way to the same answer.
    Flat(Box<(Flat, Op)>),
    /// The same, with Rust that was written for it.
    Ready(Box<Ready>),
}

impl Op {
    /// Calls `found` with every slot this reads.
    pub fn slots(&self, found: &mut dyn FnMut(Slot)) {
        match self {
            Op::Slot(slot) => found(*slot),
            _ => self.parts(&mut |op| op.slots(found)),
        }
    }

    /// Whether working it out changes nothing, not even which random numbers come
    /// next. `quiet` says so of each function.
    pub fn is_quiet(&self, quiet: &[bool]) -> bool {
        let mut all = match self {
            Op::New(..) | Op::CopyGraph(_) => false,
            Op::Builtin(Builtin::Random | Builtin::RandomBelow, _) => false,
            Op::Call(function, _) => quiet[*function],
            _ => true,
        };
        self.parts(&mut |op| all = all && op.is_quiet(quiet));
        all
    }

    /// Calls `found` with everything this is worked out from, but not with what
    /// those are worked out from in turn.
    pub(crate) fn parts(&self, found: &mut dyn FnMut(&Op)) {
        let mut each = |ops: &[&Op]| ops.iter().for_each(|op| found(op));
        match self {
            Op::Slot(_) | Op::Const(_) | Op::Global(_) | Op::CopyGraph(None) => {}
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
            Op::Flat(both) => each(&[&both.1]),
            Op::Ready(ready) => each(&[&ready.long]),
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
            Op::Array(all) | Op::Call(_, all) | Op::Builtin(_, all) => all.iter().for_each(found),
            Op::New(_, values) => values.iter().for_each(|(_, op)| found(op)),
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
    /// Statements that there is Rust for, with the name of their rule.
    Ready(Arc<str>, Body, Vec<Statement>),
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
    /// Whether nobody could tell if some of the search was left out: its conditions,
    /// and all of its `negative`s, change nothing. Says nothing of `parts` and
    /// `yields`, which wait until all elements are found.
    pub is_quiet: bool,
}

impl Pattern {
    /// Finds a faster way for each condition that has one, here and in everything nested.
    fn flatten(&mut self, functions: &[Routine], quiet: &[bool]) {
        for check in &mut self.checks {
            // The planner looks for equality, as it can name an element.
            if !matches!(check, Op::Equal(..) | Op::Flat(_))
                && let Some(flat) = Flat::new(check, functions, quiet)
            {
                let long = std::mem::replace(check, Op::Const(Value::Null));
                *check = Op::Flat(Box::new((flat, long)));
            }
        }
        for part in &mut self.parts {
            match part {
                Part::Alternative(_, cases) => {
                    cases.iter_mut().for_each(|c| c.flatten(functions, quiet))
                }
                Part::Iterated(repeated) => repeated.pattern.flatten(functions, quiet),
                Part::Use { .. } => {}
            }
        }
        for absence in &mut self.absences {
            absence.pattern.flatten(functions, quiet);
        }
    }

    /// Fills in `is_quiet` here and in everything nested.
    fn find_quiet(&mut self, quiet: &[bool]) {
        for part in &mut self.parts {
            match part {
                Part::Alternative(_, cases) => cases.iter_mut().for_each(|c| c.find_quiet(quiet)),
                Part::Iterated(repeated) => repeated.pattern.find_quiet(quiet),
                Part::Use { .. } => {}
            }
        }
        for absence in &mut self.absences {
            absence.pattern.find_quiet(quiet);
        }
        let mut ops = (self.checks.iter()).chain(self.defines.iter().map(|(_, op)| op));
        self.is_quiet = ops.all(|op| op.is_quiet(quiet))
            && self.absences.iter().all(|absence| {
                let inner = &absence.pattern;
                inner.is_quiet && inner.parts.is_empty() && inner.yields.is_empty()
            });
    }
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
    /// What each slot of the frame holds, where that is known.
    pub types: Vec<Option<ValueType>>,
    pub pattern: Pattern,
    pub rewrite: Rewrite,
    /// Whether applying it to one match could spoil another.
    pub changes: bool,
    /// Names of what it matches, for reading from outside.
    pub names: HashMap<Arc<str>, Slot>,
}

#[derive(Clone, Debug)]
pub(crate) struct Routine {
    pub name: Arc<str>,
    /// How many of the first slots are given to it.
    pub parameters: usize,
    pub returns: Vec<ValueType>,
    pub frame: usize,
    /// As in a rule.
    pub types: Vec<Option<ValueType>>,
    pub body: Vec<Statement>,
}

impl Routine {
    /// What it returns, if returning that is all it does.
    #[inline]
    pub fn value(&self) -> Option<&Op> {
        match &self.body[..] {
            [Statement::Return(values)] => match &values[..] {
                [value] => Some(value),
                _ => None,
            },
            _ => None,
        }
    }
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
    /// Whether whoever runs it compares compiled rules with interpreted ones.
    pub(crate) twin: bool,
}

impl Statement {
    fn is_quiet(&self, quiet: &[bool]) -> bool {
        let op = |op: &Op| op.is_quiet(quiet);
        let all = |body: &[Statement]| body.iter().all(|s| s.is_quiet(quiet));
        match self {
            Statement::Set(Place::Slot(_), value) => op(value),
            Statement::ChangeArray(_, Place::Slot(_), values) | Statement::Return(values) => {
                values.iter().all(op)
            }
            Statement::If(condition, then, otherwise) => {
                op(condition) && all(then) && all(otherwise)
            }
            Statement::ForRange(_, from, to, body) => op(from) && op(to) && all(body),
            Statement::ForEach(_, of, body) | Statement::While(of, body) => op(of) && all(body),
            Statement::Break | Statement::Continue => true,
            _ => false,
        }
    }
}

impl Program {
    /// Finds out which patterns can be searched in part, and which conditions can be
    /// worked out faster. For all rules at once, as it depends on the functions they
    /// call and those on each other.
    pub(crate) fn prepare(&mut self) {
        // All are taken to be until something is found in them, so that those that
        // call themselves can be too.
        let mut quiet = vec![true; self.functions.len()];
        loop {
            let still = |f: &Routine| f.body.iter().all(|s| s.is_quiet(&quiet));
            let next: Vec<bool> = self.functions.iter().map(still).collect();
            if next == quiet {
                break;
            }
            quiet = next;
        }
        for rule in self.rules.iter_mut().chain(&mut self.subpatterns) {
            rule.pattern.find_quiet(&quiet);
            rule.pattern.flatten(&self.functions, &quiet);
        }
    }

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
