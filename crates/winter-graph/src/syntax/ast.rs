//! Source files, as written: names are not looked up yet.

use super::{Name, Position};
use crate::Direction;

#[derive(Clone, Debug, Default)]
pub struct Model {
    pub classes: Vec<Class>,
    pub enums: Vec<Enum>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassKind {
    Node,
    Edge,
    Object,
}

#[derive(Clone, Debug)]
pub struct Class {
    pub kind: ClassKind,
    pub name: Name,
    pub direction: Direction,
    pub is_abstract: bool,
    pub is_const: bool,
    pub parents: Vec<Name>,
    pub attributes: Vec<AttributeDeclaration>,
    /// New defaults for inherited attributes.
    pub overrides: Vec<(Name, Expr)>,
}

#[derive(Clone, Debug)]
pub struct AttributeDeclaration {
    pub name: Name,
    pub value_type: TypeName,
    pub default: Option<Expr>,
}

#[derive(Clone, Debug)]
pub struct Enum {
    pub name: Name,
    pub items: Vec<(Name, Option<i32>)>,
}

/// `int`, `Room`, `array<Room>`, `match<rule>`.
#[derive(Clone, Debug)]
pub struct TypeName {
    pub name: Name,
    pub arguments: Vec<TypeName>,
}

/// A whole rule file, with everything it includes.
#[derive(Clone, Debug, Default)]
pub struct Rules {
    pub model: Model,
    pub globals: Vec<Variable>,
    pub rules: Vec<Rule>,
    pub subpatterns: Vec<Subpattern>,
    pub functions: Vec<Function>,
    pub procedures: Vec<Procedure>,
}

#[derive(Clone, Debug)]
pub struct Variable {
    pub name: Name,
    pub value_type: TypeName,
    /// Whether it was declared `ref` rather than `var`.
    pub by_reference: bool,
}

#[derive(Clone, Debug)]
pub struct Rule {
    pub name: Name,
    /// A `test`: it matches but never changes anything.
    pub is_test: bool,
    pub parameters: Vec<Parameter>,
    pub returns: Vec<TypeName>,
    pub pattern: Pattern,
}

#[derive(Clone, Debug)]
pub struct Subpattern {
    pub name: Name,
    pub parameters: Vec<Parameter>,
    pub pattern: Pattern,
}

#[derive(Clone, Debug)]
pub struct Function {
    pub name: Name,
    pub parameters: Vec<Parameter>,
    pub returns: TypeName,
    pub body: Vec<Statement>,
}

#[derive(Clone, Debug)]
pub struct Procedure {
    pub name: Name,
    pub parameters: Vec<Parameter>,
    pub returns: Vec<TypeName>,
    pub body: Vec<Statement>,
}

#[derive(Clone, Debug)]
pub enum Parameter {
    Node(Name, TypeName),
    Edge(Name, TypeName, Shape),
    Variable(Variable),
}

impl Parameter {
    pub fn name(&self) -> &Name {
        let (Self::Node(name, _) | Self::Edge(name, ..) | Self::Variable(Variable { name, .. })) =
            self;
        name
    }
}

/// How an edge is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// `-->`
    Forward,
    /// `<--`
    Backward,
    /// `<-->`: directed, either way round.
    EitherWay,
    /// `--`
    Undirected,
    /// `?--?`: any edge at all.
    Any,
}

#[derive(Clone, Debug, Default)]
pub struct Pattern {
    pub items: Vec<PatternItem>,
    /// `def` variables and `yield` blocks after the `---`.
    pub late_items: Vec<PatternItem>,
    pub rewrite: Option<Rewrite>,
}

#[derive(Clone, Debug)]
pub enum PatternItem {
    Path(Path),
    /// `name:Subpattern(arguments)`
    Use {
        name: Option<Name>,
        subpattern: Name,
        arguments: Vec<Expr>,
    },
    /// `if { ...; }`
    Conditions(Vec<Expr>),
    /// `hom(a, b)`
    MayCoincide(Vec<Name>),
    Nested(Position, Nesting, Pattern),
    Alternative(Vec<(Name, Pattern)>),
    Define(Definition),
    Yield(Vec<Statement>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nesting {
    Negative,
    Independent,
    /// Any number of times.
    Iterated,
    /// At least once.
    Multiple,
    Optional,
}

/// Nodes joined by edges: `a -e-> b <-- c`.
#[derive(Clone, Debug)]
pub struct Path {
    /// None where an edge is left hanging.
    pub first: Option<Element>,
    pub steps: Vec<(EdgeElement, Option<Element>)>,
}

#[derive(Clone, Debug)]
pub struct EdgeElement {
    /// None for a bare `-->`.
    pub element: Option<Element>,
    pub shape: Shape,
    /// Marked with `!` to have its start moved, as the arrow is drawn.
    pub moves_left: bool,
    pub moves_right: bool,
    pub at: Position,
}

/// A mention of a node or edge. With no class, it was declared elsewhere.
#[derive(Clone, Debug)]
pub struct Element {
    /// None when anonymous.
    pub name: Option<Name>,
    pub class: Option<ElementClass>,
    /// `@(attribute = value)`
    pub values: Vec<(Name, Expr)>,
    pub at: Position,
}

#[derive(Clone, Debug)]
pub struct ElementClass {
    pub base: ClassSource,
    /// `Class\Other`: classes it must not be.
    pub except: Vec<Name>,
    /// `Class<x>`: elements this one is made from. More than one merges them.
    pub from: Vec<Name>,
}

#[derive(Clone, Debug)]
pub enum ClassSource {
    Named(Name),
    /// `typeof(x)`
    SameAs(Name),
    /// `clone<x>`
    CloneOf,
}

/// A `def` variable, node or edge.
#[derive(Clone, Debug)]
pub struct Definition {
    pub parameter: Parameter,
    pub value: Option<Expr>,
}

#[derive(Clone, Debug)]
pub struct Rewrite {
    /// `replace`: whatever is not mentioned is deleted.
    pub replaces: bool,
    /// From `modify(--- def x:T)` in a subpattern's header.
    pub parameters: Vec<Parameter>,
    pub yielded: Vec<Definition>,
    pub items: Vec<RewriteItem>,
    /// What comes after the `---`.
    pub late_items: Vec<RewriteItem>,
}

#[derive(Clone, Debug)]
pub enum RewriteItem {
    Path(Path),
    Delete(Vec<Name>),
    Evaluate {
        at: Position,
        here: bool,
        body: Vec<Statement>,
    },
    Emit {
        at: Position,
        here: bool,
        values: Vec<Expr>,
    },
    Execute(Position, Sequence),
    /// `name(arguments --- yield variables)`
    Apply {
        name: Name,
        arguments: Vec<Expr>,
        yields: Vec<Name>,
    },
    Define(Definition),
    Return(Position, Vec<Expr>),
}

#[derive(Clone, Debug)]
pub enum Statement {
    Define(Definition),
    /// `yields` for `yield x = ...`, which hands the value outwards.
    Assign {
        target: Expr,
        value: Expr,
        yields: bool,
    },
    /// `(a, def b:T) = procedure(...)`, or a call for its effect alone.
    Call {
        targets: Vec<Target>,
        call: Expr,
    },
    If {
        condition: Expr,
        then: Vec<Statement>,
        otherwise: Vec<Statement>,
    },
    /// `for(i:int in [from:to])`, both ends included.
    ForRange {
        variable: Variable,
        from: Expr,
        to: Expr,
        body: Vec<Statement>,
    },
    /// `for(x:T in container)`
    ForEach {
        variable: Variable,
        container: Expr,
        body: Vec<Statement>,
    },
    While {
        condition: Expr,
        body: Vec<Statement>,
    },
    Break(Position),
    Continue(Position),
    Return(Position, Vec<Expr>),
    Execute(Position, Sequence),
}

#[derive(Clone, Debug)]
pub enum Target {
    Define(Definition),
    Existing(Expr),
}

#[derive(Clone, Debug)]
pub struct Expr {
    pub kind: ExprKind,
    pub at: Position,
}

#[derive(Clone, Debug)]
pub enum ExprKind {
    Literal(Literal),
    /// A variable, element or class.
    Name(Name),
    /// `::name`
    Global(Name),
    EnumItem(Name, Name),
    Attribute(Box<Expr>, Name),
    Index(Box<Expr>, Box<Expr>),
    Call(Name, Vec<Expr>),
    Method(Box<Expr>, Name, Vec<Expr>),
    /// `new T@(...)`
    New(Name, Vec<(Name, Expr)>),
    /// `array<T>[...]`
    Array(TypeName, Vec<Expr>),
    Cast(TypeName, Box<Expr>),
    Unary(Unary, Box<Expr>),
    Binary(Binary, Box<Expr>, Box<Expr>),
    Choose(Box<Expr>, Box<Expr>, Box<Expr>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Literal {
    Null,
    Boolean(bool),
    Int(i32),
    Double(f64),
    String(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unary {
    Not,
    Complement,
    Negate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Binary {
    Or,
    And,
    BitOr,
    BitXor,
    BitAnd,
    Except,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    In,
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
}

/// Controls which rules apply, and in what order.
#[derive(Clone, Debug)]
pub enum Sequence {
    /// `(outputs) = rule(arguments)`. With no brackets it may turn out to be a
    /// boolean variable.
    Apply {
        outputs: Vec<SequenceVariable>,
        rule: Name,
        arguments: Vec<Expr>,
        how: Apply,
    },
    /// `x:T`
    Declare(Variable),
    /// `target = value`
    Assign {
        target: SequenceVariable,
        value: Expr,
    },
    /// `s => x`: keeps whether `s` succeeded.
    Store(Box<Sequence>, SequenceVariable),
    Literal(bool),
    Not(Box<Sequence>),
    /// `random` for a leading `$`, which picks the order at random.
    Binary {
        operator: Join,
        random: bool,
        left: Box<Sequence>,
        right: Box<Sequence>,
    },
    /// `s*`, `s+`, `s[least:most]`
    Repeat {
        body: Box<Sequence>,
        least: u32,
        most: Option<u32>,
    },
    If {
        condition: Box<Sequence>,
        then: Box<Sequence>,
        otherwise: Option<Box<Sequence>>,
    },
    While {
        condition: Box<Sequence>,
        body: Box<Sequence>,
    },
    /// `for{m:match<r> in [?r]; ...}`
    ForMatches {
        variable: Variable,
        rule: Name,
        arguments: Vec<Expr>,
        body: Box<Sequence>,
    },
    /// `for{x:T in container; ...}`
    ForEach {
        variable: Variable,
        container: Expr,
        body: Box<Sequence>,
    },
    /// `in graph { s }`
    Within {
        graph: Expr,
        body: Box<Sequence>,
    },
    /// `$.(0.6 a, 0.4 b)`
    Weighted(Vec<(f64, Sequence)>),
    /// `{ ... }`
    Compute(Vec<Statement>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Apply {
    First,
    /// `?r`
    TestOnly,
    /// `[?rule]`: finds every match, but changes nothing.
    TestAll,
    /// `[r]`
    All,
    /// `$[r]`: this many of the matches, picked at random.
    Random(u32),
}

/// A variable in a sequence, declared on the spot when it has a type.
#[derive(Clone, Debug)]
pub struct SequenceVariable {
    pub name: Name,
    pub value_type: Option<TypeName>,
    pub is_global: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Join {
    /// `;>`: both, keeping the right's result.
    ThenRight,
    /// `<;`: both, keeping the left's result.
    ThenLeft,
    /// `||` and `&&` skip the right when the left decides.
    LazyOr,
    LazyAnd,
    /// `|`, `^` and `&` always do both.
    Or,
    Xor,
    And,
}
