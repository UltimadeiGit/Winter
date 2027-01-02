//! Writes Rust for conditions, expressions and `eval`s, and for the functions that they call.
//!
//! What it writes calls [`crate::compiled`], and does exactly what the interpreter would or says
//! `None`. Whatever can't be written this way is left to the interpreter.

use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    fmt::Write as _,
};

use crate::{
    Direction, Program, TypeId, Value, ValueType,
    code::*,
    compiled::{Piece, Ready},
    model::Classes,
};

/// How something is held in the Rust.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Held {
    Double,
    Int,
    Truth,
    /// As the item's number.
    Item(u16),
    /// A node or an edge that is certainly there, and not null.
    Node,
    Edge,
    /// A class of nodes or of edges, as its number.
    Class(Kind),
    /// Any value, such as an array or a node that may be null.
    Any,
    /// The same, borrowed.
    Lent,
}

impl Held {
    fn of(value_type: &ValueType) -> Self {
        match value_type {
            ValueType::Double => Held::Double,
            ValueType::Int => Held::Int,
            ValueType::Boolean => Held::Truth,
            ValueType::Enum(id) => Held::Item(*id),
            _ => Held::Any,
        }
    }

    fn rust(self) -> &'static str {
        match self {
            Held::Double => "f64",
            Held::Int | Held::Item(_) => "i32",
            Held::Truth => "bool",
            Held::Node => "NodeId",
            Held::Edge => "EdgeId",
            Held::Class(_) => "u16",
            Held::Any => "Value",
            Held::Lent => "&Value",
        }
    }

    /// Rust for a whole value of something held like this.
    fn value(self, rust: &str) -> String {
        match self {
            Held::Double => format!("Value::Double({rust})"),
            Held::Int => format!("Value::Int({rust})"),
            Held::Truth => format!("Value::Boolean({rust})"),
            Held::Item(id) => format!("Value::Enum({id}, {rust})"),
            Held::Node => format!("Value::Node({rust})"),
            Held::Edge => format!("Value::Edge({rust})"),
            Held::Class(Kind::Node) => format!("Value::NodeType(class({rust}))"),
            Held::Class(Kind::Edge) => format!("Value::EdgeType(class({rust}))"),
            Held::Any => rust.into(),
            Held::Lent => format!("{rust}.clone()"),
        }
    }

    /// Rust that reads a value as this, and gives up if it is something else.
    fn read(self, value: &str) -> Option<String> {
        Some(match self {
            Held::Double => format!("double({value})?"),
            Held::Int => format!("int({value})?"),
            Held::Truth => format!("truth({value})?"),
            Held::Item(id) => format!("item({value}, {id})?"),
            Held::Node => format!("node({value})?"),
            Held::Edge => format!("edge({value})?"),
            Held::Class(_) => return None,
            Held::Any => format!("{value}.clone()"),
            Held::Lent => value.into(),
        })
    }
}

/// A function in Rust: how it takes and gives things, its text, and which others it calls.
struct Written {
    takes: Vec<Held>,
    gives: Held,
    text: String,
    calls: BTreeSet<usize>,
}

/// The names that can be seen at some place.
struct Scope<'a> {
    types: &'a [Option<ValueType>],
    /// What is held in a variable of the Rust. The rest is in the frame, if there is one.
    held: HashMap<Slot, Held>,
    framed: bool,
    /// Slots that the interpreter may set, which are only ever in the frame.
    loose: HashSet<Slot>,
    /// What the function gives back.
    gives: Held,
    calls: BTreeSet<usize>,
}

/// Something in a rule that there can be Rust for.
enum Spot<'a> {
    Truth(&'a mut Op),
    Worth(&'a mut Op),
    Body(&'a mut Vec<Statement>),
}

struct Writer<'a> {
    program: &'a Program,
    /// None for those that can't be written, and while they are being written.
    functions: RefCell<BTreeMap<usize, Option<Written>>>,
}

/// A part of a rule in Rust.
struct Text {
    place: usize,
    kind: &'static str,
    text: String,
    calls: BTreeSet<usize>,
}

impl Program {
    /// Rust for these rules and subpatterns, for [`Self::with_compiled`]: a module with a `static`
    /// called `COMPILED`. `graph` is the path of this crate there.
    pub fn write_rust<'a>(&self, rules: impl IntoIterator<Item = &'a str>, graph: &str) -> String {
        let writer = Writer::new(self);
        let mut out = format!(
            "// Written by Winter from a program's rules.\nuse {graph}::{{Graph, NodeId, EdgeId, Value, compiled::*}};\n\n"
        );
        let (mut names, mut calls) = (Vec::new(), BTreeSet::new());
        let mut pieces = BTreeMap::new();
        for name in rules {
            let texts = writer.rule(name);
            if !texts.is_empty() {
                names.push(name);
            }
            for text in texts {
                let mark = writer.mark(&text);
                pieces.entry(mark).or_insert_with(|| {
                    calls.extend(writer.all_calls(&text.calls));
                    text
                });
            }
        }
        let functions = writer.functions.borrow();
        for number in calls {
            let function = functions[&number].as_ref().expect("it is called");
            let _ = writeln!(out, "{}", writer.headed(number, function));
        }
        for (mark, text) in &pieces {
            let heading = match text.kind {
                "Truth" => "(g: &Graph, f: &[Value]) -> Option<bool>",
                "Worth" => "(g: &Graph, f: &[Value]) -> Option<Value>",
                _ => "(w: &mut Work)",
            };
            let _ = writeln!(out, "fn p_{mark:016x}{heading} {{\n{}}}", text.text);
        }
        let _ = writeln!(
            out,
            "\npub static COMPILED: Compiled = Compiled {{\n    rules: &{names:?},\n    pieces: &["
        );
        for (mark, text) in &pieces {
            let kind = text.kind;
            let _ = writeln!(
                out,
                "        (0x{mark:016x}, Piece::{kind}(p_{mark:016x})),"
            );
        }
        out.push_str("    ],\n};\n");
        out
    }

    /// The mark of the Rust for each place in a rule that there is some for.
    pub(crate) fn marks(&self, name: &str) -> Vec<(usize, u64)> {
        let writer = Writer::new(self);
        let texts = writer.rule(name);
        texts.iter().map(|t| (t.place, writer.mark(t))).collect()
    }

    /// Puts Rust into the places of a rule, each numbered as in [`Self::marks`].
    pub(crate) fn take_in(&mut self, name: &str, pieces: &dyn Fn(usize) -> Option<Piece>) {
        let rules = self.rules.iter_mut().chain(&mut self.subpatterns);
        let mut place = 0;
        for rule in rules.filter(|r| &*r.name == name) {
            let name = rule.name.clone();
            spots(rule, &mut |spot| {
                let piece = pieces(place);
                place += 1;
                match (spot, piece) {
                    (Spot::Truth(op) | Spot::Worth(op), Some(piece)) => {
                        let long = std::mem::replace(op, Op::Const(Value::Null));
                        *op = Op::Ready(Box::new(Ready {
                            rule: name.clone(),
                            piece,
                            long,
                        }));
                    }
                    (Spot::Body(body), Some(Piece::Body(ready))) => {
                        let long = std::mem::take(body);
                        body.push(Statement::Ready(name.clone(), ready, long));
                    }
                    _ => {}
                }
            });
        }
    }
}

// ---- What there is in a rule

fn spots(rule: &mut Rule, visit: &mut dyn FnMut(Spot)) {
    in_pattern(&mut rule.pattern, visit);
    in_rewrite(&mut rule.rewrite, visit);
}

fn worth(op: &mut Op, visit: &mut dyn FnMut(Spot)) {
    let of = match &*op {
        Op::NodeAttribute(of, _) | Op::EdgeAttribute(of, _) => of,
        of => of,
    };
    // These are read where they are.
    if !matches!(of, Op::Slot(_) | Op::Const(_) | Op::Global(_)) {
        visit(Spot::Worth(op));
    }
}

fn in_pattern(pattern: &mut Pattern, visit: &mut dyn FnMut(Spot)) {
    let elements: Vec<Slot> = pattern.elements.iter().map(|e| e.slot).collect();
    for check in &mut pattern.checks {
        // The planner looks for an element that is said to be something.
        let is_name = |op: &Op| matches!(op, Op::Slot(slot) if elements.contains(slot));
        if !matches!(check, Op::Equal(a, b) if is_name(a) || is_name(b)) {
            visit(Spot::Truth(check));
        }
    }
    (pattern.defines.iter_mut()).for_each(|(_, op)| worth(op, visit));
    for absence in &mut pattern.absences {
        in_pattern(&mut absence.pattern, visit);
    }
    for part in &mut pattern.parts {
        match part {
            Part::Alternative(_, cases) => cases.iter_mut().for_each(|c| in_pattern(c, visit)),
            Part::Iterated(repeated) => in_pattern(&mut repeated.pattern, visit),
            Part::Use { arguments, .. } => arguments.iter_mut().for_each(|a| worth(a, visit)),
        }
    }
}

fn in_rewrite(rewrite: &mut Rewrite, visit: &mut dyn FnMut(Spot)) {
    (rewrite.defines.iter_mut()).for_each(|(_, op)| worth(op, visit));
    let new = rewrite.nodes.iter_mut().chain(&mut rewrite.edges);
    new.flat_map(|n| &mut n.values)
        .for_each(|(_, op)| worth(op, visit));
    let retyped = (rewrite.node_retypes.iter_mut()).chain(&mut rewrite.edge_retypes);
    (retyped.flat_map(|r| &mut r.values)).for_each(|(_, op)| worth(op, visit));
    for part in &mut rewrite.parts {
        match part {
            PartRewrite::Alternative(_, cases) => {
                cases.iter_mut().for_each(|c| in_rewrite(c, visit))
            }
            PartRewrite::Iterated { rewrite, .. } => in_rewrite(rewrite, visit),
        }
    }
    for here in &mut rewrite.here {
        match here {
            Here::Evaluate(body) => visit(Spot::Body(body)),
            Here::Emit(_) => {}
            Here::Apply { arguments, .. } => arguments.iter_mut().for_each(|a| worth(a, visit)),
        }
    }
    (rewrite.evaluate.iter_mut()).for_each(|body| visit(Spot::Body(body)));
    (rewrite.returns.iter_mut()).for_each(|op| worth(op, visit));
    for later in &mut rewrite.later {
        if let Later::Execute(sequence) = later {
            in_sequence(sequence, visit);
        }
    }
}

fn in_sequence(sequence: &mut Sequence, visit: &mut dyn FnMut(Spot)) {
    match sequence {
        Sequence::Apply { arguments, .. } => arguments.iter_mut().for_each(|a| worth(a, visit)),
        Sequence::Value(op) => {
            if !matches!(op, Op::Slot(_) | Op::Const(_)) {
                visit(Spot::Truth(op));
            }
        }
        Sequence::Assign(_, op) => worth(op, visit),
        Sequence::Literal(_) => {}
        Sequence::Each(all) => all.iter_mut().for_each(|s| in_sequence(s, visit)),
        Sequence::Binary { sides, .. } => sides.iter_mut().for_each(|s| in_sequence(s, visit)),
        Sequence::Store(body, _) | Sequence::Not(body) | Sequence::Repeat { body, .. } => {
            in_sequence(body, visit)
        }
        Sequence::If(condition, then, otherwise) => {
            in_sequence(condition, visit);
            in_sequence(then, visit);
            if let Some(otherwise) = otherwise {
                in_sequence(otherwise, visit);
            }
        }
        Sequence::While(condition, body) => {
            in_sequence(condition, visit);
            in_sequence(body, visit);
        }
        Sequence::ForMatches {
            arguments, body, ..
        } => {
            arguments.iter_mut().for_each(|a| worth(a, visit));
            in_sequence(body, visit);
        }
        Sequence::ForEach { body, .. } | Sequence::Within { body, .. } => in_sequence(body, visit),
        Sequence::Weighted(choices) => choices.iter_mut().for_each(|(_, s)| in_sequence(s, visit)),
        Sequence::Compute(body) => visit(Spot::Body(body)),
    }
}

/// The variable that changes if something is put in this place.
fn changed(place: &Place) -> Option<Slot> {
    match place {
        Place::Slot(slot) => Some(*slot),
        Place::Index(of, _) => changed(of),
        _ => None,
    }
}

/// Every slot that is set by something that the Rust leaves to the interpreter, and with `all`
/// every one that is set.
fn set_in(body: &[Statement], all: bool, found: &mut HashSet<Slot>) {
    for statement in body {
        match statement {
            Statement::Set(place, _) => {
                if all || matches!(place, Place::Index(..)) {
                    found.extend(changed(place));
                }
            }
            Statement::Call(_, _, places) | Statement::Change(_, _, places) => {
                found.extend(places.iter().filter_map(changed))
            }
            Statement::ChangeArray(_, place, _) => found.extend(changed(place)),
            Statement::Execute(sequence) => set_in_sequence(sequence, found),
            Statement::If(_, then, otherwise) => {
                set_in(then, all, found);
                set_in(otherwise, all, found);
            }
            Statement::ForRange(slot, .., body) | Statement::ForEach(slot, _, body) => {
                if all {
                    found.insert(*slot);
                }
                set_in(body, all, found);
            }
            Statement::While(_, body) => set_in(body, all, found),
            Statement::Ready(.., body) => set_in(body, true, found),
            Statement::Break | Statement::Continue | Statement::Return(_) => {}
        }
    }
}

fn set_in_sequence(sequence: &Sequence, found: &mut HashSet<Slot>) {
    match sequence {
        Sequence::Apply { outputs, .. } => found.extend(outputs.iter().filter_map(changed)),
        Sequence::Value(_) | Sequence::Literal(_) => {}
        Sequence::Assign(place, _) => found.extend(changed(place)),
        Sequence::Store(body, place) => {
            found.extend(changed(place));
            set_in_sequence(body, found);
        }
        Sequence::Not(body) | Sequence::Repeat { body, .. } => set_in_sequence(body, found),
        Sequence::Each(all) => all.iter().for_each(|s| set_in_sequence(s, found)),
        Sequence::Binary { sides, .. } => sides.iter().for_each(|s| set_in_sequence(s, found)),
        Sequence::If(condition, then, otherwise) => {
            let otherwise = otherwise.as_deref();
            for part in [&**condition, then].into_iter().chain(otherwise) {
                set_in_sequence(part, found);
            }
        }
        Sequence::While(condition, body) => {
            set_in_sequence(condition, found);
            set_in_sequence(body, found);
        }
        Sequence::ForMatches { slot, body, .. } | Sequence::ForEach { slot, body, .. } => {
            found.insert(*slot);
            set_in_sequence(body, found);
        }
        Sequence::Weighted(all) => all.iter().for_each(|(_, s)| set_in_sequence(s, found)),
        Sequence::Within { keep, body, .. } => {
            found.extend(keep.iter().map(|(_, slot)| *slot));
            set_in_sequence(body, found);
        }
        Sequence::Compute(body) => set_in(body, true, found),
    }
}

/// Whether something given to a function is only ever asked for what just a node or an edge has.
fn is_element(slot: Slot, body: &[Statement]) -> bool {
    let op = |op: &Op| !is_loose(slot, op, false);
    body.iter().all(|statement| match statement {
        Statement::Set(place, value) => changed(place) != Some(slot) && op(value),
        Statement::If(condition, then, otherwise) => {
            op(condition) && is_element(slot, then) && is_element(slot, otherwise)
        }
        Statement::ForRange(_, from, to, body) => op(from) && op(to) && is_element(slot, body),
        Statement::ForEach(_, of, body) | Statement::While(of, body) => {
            op(of) && is_element(slot, body)
        }
        Statement::Return(values) => values.iter().all(op),
        Statement::Break | Statement::Continue => true,
        _ => false,
    })
}

/// Whether a slot is read in here where null would do. `asked` if this is read for what it has.
fn is_loose(slot: Slot, op: &Op, asked: bool) -> bool {
    let asks = match op {
        Op::Slot(this) => return *this == slot && !asked,
        Op::NodeAttribute(..) | Op::EdgeAttribute(..) | Op::TypeOf(_) | Op::Call(..) => true,
        Op::Builtin(
            Builtin::Source
            | Builtin::Target
            | Builtin::Opposite
            | Builtin::Edges(_)
            | Builtin::Adjacent(_)
            | Builtin::Count(_),
            _,
        ) => true,
        _ => false,
    };
    let mut loose = false;
    op.parts(&mut |part| loose |= is_loose(slot, part, asks));
    loose
}

fn hash(text: &str, mut mark: u64) -> u64 {
    for byte in text.bytes() {
        mark = (mark ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    }
    mark
}

// ---- Writing

/// Rust that works something out from the graph as it is now, as an `Option`.
fn see(rust: &str) -> String {
    let (first, rust) = read_once(rust);
    format!("{{ let (g, f) = w.see(); {first}(|| Some({rust}))() }}")
}

/// What is read more than once of a node or an edge is looked up once, before all else. Gives
/// what comes first, and the rest.
fn read_once(rust: &str) -> (String, String) {
    let (mut first, mut rest) = (String::new(), rust.to_string());
    for (what, held) in [("node", 'n'), ("edge", 'e')] {
        let reads = format!("of_{what}(g, ");
        let mut slots = BTreeSet::new();
        for (at, _) in rust.match_indices(&reads) {
            let of = &rust[at + reads.len()..];
            let of = of.strip_prefix('s').map(|of| (of, true)).or_else(|| {
                let of = of.strip_prefix(&format!("{what}(at(f, "))?;
                Some((of, false))
            });
            let Some((of, held)) = of else { continue };
            let end = of.find(|c: char| !c.is_ascii_digit()).unwrap_or(of.len());
            slots.insert((of[..end].to_string(), held));
        }
        for (slot, is_held) in slots {
            let (read, look) = if is_held {
                (format!("{reads}s{slot})?"), format!("{reads}s{slot})"))
            } else {
                (
                    format!("{reads}{what}(at(f, {slot})?)?)?"),
                    format!("at(f, {slot}).and_then({what}).and_then(|i| of_{what}(g, i))"),
                )
            };
            if rest.matches(&read).count() > 1 {
                let name = format!("{held}{slot}");
                rest = rest.replace(&read, &format!("{name}?"));
                let _ = write!(first, "let {name} = {look}; ");
            }
        }
    }
    (first, rest)
}

/// The same for what this variable of a function holds, in the text from some place on.
fn read_slot_once(slot: Slot, out: &mut String, from: usize) {
    for (what, held) in [("node", 'n'), ("edge", 'e')] {
        let read = format!("of_{what}(g, s{slot})?");
        if out[from..].matches(&read).count() > 1 {
            let rest = out
                .split_off(from)
                .replace(&read, &format!("{held}{slot}?"));
            let _ = write!(out, "let {held}{slot} = of_{what}(g, s{slot});\n{rest}");
        }
    }
}

impl<'a> Writer<'a> {
    fn new(program: &'a Program) -> Self {
        Self {
            program,
            functions: RefCell::default(),
        }
    }

    /// Everything in a rule that can be written.
    fn rule(&self, name: &str) -> Vec<Text> {
        let rules = self.program.rules.iter().chain(&self.program.subpatterns);
        let (mut texts, mut place) = (Vec::new(), 0);
        for rule in rules.filter(|r| &*r.name == name) {
            let types = rule.types.clone();
            // It is only looked at, but there is one way through a rule, for whoever changes it.
            spots(&mut rule.clone(), &mut |spot| {
                texts.extend(self.spot(place, &spot, &types));
                place += 1;
            });
        }
        texts
    }

    fn spot(&self, place: usize, spot: &Spot, types: &[Option<ValueType>]) -> Option<Text> {
        let mut scope = Scope {
            types,
            held: HashMap::new(),
            framed: true,
            loose: HashSet::new(),
            gives: Held::Any,
            calls: BTreeSet::new(),
        };
        let (kind, text) = match spot {
            Spot::Truth(op) => {
                let op = match op {
                    Op::Flat(both) => &both.1,
                    op => op,
                };
                let (first, rust) = read_once(&self.truth(op, &mut scope)?);
                ("Truth", format!("    {first}Some({rust})\n"))
            }
            Spot::Worth(op) => {
                let (first, rust) = read_once(&self.value(op, &mut scope)?);
                ("Worth", format!("    {first}Some({rust})\n"))
            }
            Spot::Body(body) => {
                set_in(body, false, &mut scope.loose);
                let mut text = String::new();
                let many = self.body(body, &mut Vec::new(), &mut scope, &mut text);
                if many == 0 {
                    return None;
                }
                ("Body", text)
            }
        };
        Some(Text {
            place,
            kind,
            text,
            calls: scope.calls,
        })
    }

    /// Those functions, and all that they call.
    fn all_calls(&self, calls: &BTreeSet<usize>) -> BTreeSet<usize> {
        let functions = self.functions.borrow();
        let (mut all, mut next) = (BTreeSet::new(), Vec::from_iter(calls.iter().copied()));
        while let Some(number) = next.pop() {
            if all.insert(number)
                && let Some(Some(function)) = functions.get(&number)
            {
                next.extend(&function.calls);
            }
        }
        all
    }

    /// Another number whenever the Rust would be another, that of the functions included.
    fn mark(&self, text: &Text) -> u64 {
        let functions = self.functions.borrow();
        let mut mark = hash(text.kind, 0xcbf2_9ce4_8422_2325);
        mark = hash(&text.text, mark);
        for number in self.all_calls(&text.calls) {
            if let Some(Some(function)) = functions.get(&number) {
                mark = hash(&self.headed(number, function), mark);
            }
        }
        mark
    }

    fn function_name(&self, number: usize) -> String {
        format!("f_{}", self.program.functions[number].name)
    }

    fn headed(&self, number: usize, function: &Written) -> String {
        let mut out = format!("fn {}(g: &Graph", self.function_name(number));
        for (slot, held) in function.takes.iter().enumerate() {
            let _ = write!(out, ", mut s{slot}: {}", held.rust());
        }
        let _ = write!(
            out,
            ") -> Option<{}> {{\n{}}}",
            function.gives.rust(),
            function.text
        );
        out
    }

    /// How a function takes and gives things, if it can be written.
    fn function(&self, number: usize) -> Option<(Vec<Held>, Held)> {
        if let Some(known) = self.functions.borrow().get(&number) {
            return known.as_ref().map(|f| (f.takes.clone(), f.gives));
        }
        // One that calls itself finds this, and can't be written.
        self.functions.borrow_mut().insert(number, None);
        let written = self.new_function(number)?;
        let heading = (written.takes.clone(), written.gives);
        self.functions.borrow_mut().insert(number, Some(written));
        Some(heading)
    }

    fn new_function(&self, number: usize) -> Option<Written> {
        let routine = &self.program.functions[number];
        let mut all = HashSet::new();
        set_in(&routine.body, true, &mut all);
        let takes = routine.types[..routine.parameters].iter().enumerate();
        let takes = takes.map(|(slot, value_type)| {
            let slot = slot as Slot;
            Some(match value_type.as_ref()? {
                ValueType::Node(_) if is_element(slot, &routine.body) => Held::Node,
                ValueType::Edge(_) if is_element(slot, &routine.body) => Held::Edge,
                other => match Held::of(other) {
                    Held::Any if !all.contains(&slot) => Held::Lent,
                    Held::Any => return None,
                    held => held,
                },
            })
        });
        let takes: Vec<Held> = takes.collect::<Option<_>>()?;
        let [gives] = &routine.returns[..] else {
            return None;
        };
        let mut scope = Scope {
            types: &routine.types,
            held: (takes.iter().enumerate())
                .map(|(slot, held)| (slot as Slot, *held))
                .collect(),
            framed: false,
            loose: HashSet::new(),
            gives: Held::of(gives),
            calls: BTreeSet::new(),
        };
        let mut text = String::new();
        self.block(&routine.body, &mut scope, &mut text)?;
        for slot in (0..takes.len() as Slot).filter(|slot| !all.contains(slot)) {
            read_slot_once(slot, &mut text, 0);
        }
        // Whoever comes to the end without returning anything gives null.
        text.push_str("    None\n");
        Some(Written {
            takes,
            gives: scope.gives,
            text,
            calls: scope.calls,
        })
    }

    // ---- Statements of functions, which change nothing but their own variables

    fn block(&self, body: &[Statement], scope: &mut Scope, out: &mut String) -> Option<()> {
        let outer = scope.held.clone();
        for statement in body {
            self.statement(statement, scope, out)?;
        }
        scope.held = outer;
        Some(())
    }

    fn statement(&self, statement: &Statement, scope: &mut Scope, out: &mut String) -> Option<()> {
        match statement {
            Statement::Set(Place::Slot(slot), value) => {
                if let Some(held) = scope.held.get(slot).copied() {
                    let value = self.held(value, held, scope)?;
                    let _ = writeln!(out, "s{slot} = {value};");
                } else {
                    let held = Held::of(scope.types.get(*slot as usize)?.as_ref()?);
                    let value = self.held(value, held, scope)?;
                    let _ = writeln!(out, "let mut s{slot}: {} = {value};", held.rust());
                    scope.held.insert(*slot, held);
                }
            }
            Statement::If(condition, then, otherwise) => {
                let condition = self.truth(condition, scope)?;
                let _ = writeln!(out, "if {condition} {{");
                self.block(then, scope, out)?;
                if !otherwise.is_empty() {
                    out.push_str("} else {\n");
                    self.block(otherwise, scope, out)?;
                }
                out.push_str("}\n");
            }
            Statement::ForRange(slot, from, to, body) => {
                let (from, to) = (self.int(from, scope)?, self.int(to, scope)?);
                let _ = writeln!(out, "for mut s{slot} in range({from}, {to}) {{");
                self.inner(*slot, Held::Int, body, scope, out)?;
            }
            Statement::ForEach(slot, of, body) => {
                if let Some((all, held)) = self.each(of, scope) {
                    let _ = writeln!(out, "for mut s{slot} in {all} {{");
                    self.inner(*slot, held, body, scope, out)?;
                } else {
                    let of = self.value(of, scope)?;
                    let held = Held::of(scope.types.get(*slot as usize)?.as_ref()?);
                    let item = held.read("item_")?;
                    let _ = writeln!(
                        out,
                        "let all_ = {of};\nfor item_ in items(&all_) {{\nlet mut s{slot} = {item};"
                    );
                    self.inner(*slot, held, body, scope, out)?;
                }
            }
            Statement::While(condition, body) => {
                let condition = self.truth(condition, scope)?;
                let _ = writeln!(out, "while {condition} {{");
                self.block(body, scope, out)?;
                out.push_str("}\n");
            }
            Statement::Break => out.push_str("break;\n"),
            Statement::Continue => out.push_str("continue;\n"),
            Statement::Return(values) => {
                let [value] = &values[..] else { return None };
                let value = self.held(value, scope.gives, scope)?;
                let _ = writeln!(out, "return Some({value});");
            }
            _ => return None,
        }
        Some(())
    }

    /// The body of a loop, with what it goes over.
    fn inner(
        &self,
        slot: Slot,
        held: Held,
        body: &[Statement],
        scope: &mut Scope,
        out: &mut String,
    ) -> Option<()> {
        let was = scope.held.insert(slot, held);
        let from = out.len();
        self.block(body, scope, out)?;
        let mut all = HashSet::new();
        set_in(body, true, &mut all);
        if !all.contains(&slot) {
            read_slot_once(slot, out, from);
        }
        scope.held.remove(&slot);
        scope.held.extend(was.map(|was| (slot, was)));
        out.push_str("}\n");
        Some(())
    }

    // ---- Statements of an `eval`

    /// Returns how many of them the Rust does itself.
    fn body(
        &self,
        body: &[Statement],
        path: &mut Vec<usize>,
        scope: &mut Scope,
        out: &mut String,
    ) -> usize {
        let outer = scope.held.clone();
        let mut many = 0;
        for (i, statement) in body.iter().enumerate() {
            path.push(i);
            let (held, calls, long) = (scope.held.clone(), scope.calls.clone(), out.len());
            match self.change(statement, path, scope, out) {
                Some(more) => many += more,
                None => {
                    (scope.held, scope.calls) = (held, calls);
                    out.truncate(long);
                    let _ = writeln!(out, "if w.long(&{path:?}) {{ return; }}");
                    // It may have been set in a way that can't be written.
                    let mut set = HashSet::new();
                    set_in(std::slice::from_ref(statement), true, &mut set);
                    for slot in set {
                        if let Some(held) = scope.held.get(&slot) {
                            self.reload(slot, *held, out);
                        }
                    }
                }
            }
            path.pop();
        }
        scope.held = outer;
        many
    }

    /// Reads a variable again after the interpreter has set it.
    fn reload(&self, slot: Slot, held: Held, out: &mut String) {
        let read = held.read("v").expect("no variable is a class");
        let _ = writeln!(
            out,
            "s{slot} = match w.see().1.get({slot}).and_then(|v| Some({read})) {{ Some(v) => v, None => return w.refuse({slot}) }};"
        );
    }

    /// One statement, or None if the interpreter has to do it.
    fn change(
        &self,
        statement: &Statement,
        path: &mut Vec<usize>,
        scope: &mut Scope,
        out: &mut String,
    ) -> Option<usize> {
        // Everything is worked out before anything is changed, and if that can't be done the
        // interpreter does the whole statement.
        match statement {
            Statement::Set(Place::Slot(slot), value) => {
                let held = Held::of(scope.types.get(*slot as usize)?.as_ref()?);
                let rust = self.held(value, held, scope)?;
                let is_held = scope.held.contains_key(slot);
                // Whole values stay in the frame, and so does whatever others set.
                let holds = is_held || held != Held::Any && !scope.loose.contains(slot);
                if !holds {
                    let _ = writeln!(
                        out,
                        "match {} {{ Some(v) => w.set({slot}, {}), None => if w.long(&{path:?}) {{ return; }} }}",
                        see(&rust),
                        held.value("v")
                    );
                    return Some(1);
                }
                if !is_held {
                    let _ = writeln!(out, "let mut s{slot}: {};", held.rust());
                }
                let _ = writeln!(
                    out,
                    "match {} {{ Some(v) => {{ s{slot} = v; w.set({slot}, {}); }}, None => {{ if w.long(&{path:?}) {{ return; }}",
                    see(&rust),
                    held.value("v")
                );
                self.reload(*slot, held, out);
                out.push_str("} }\n");
                scope.held.insert(*slot, held);
                Some(1)
            }
            Statement::Set(place, value) => {
                let (of, put) = match place {
                    Place::NodeAttribute(of, slot) => {
                        (self.node(of, scope)?, format!("w.put_node(n, {slot}, "))
                    }
                    Place::EdgeAttribute(of, slot) => {
                        (self.edge(of, scope)?, format!("w.put_edge(n, {slot}, "))
                    }
                    Place::Global(number) => {
                        let value = self.value(value, scope)?;
                        let _ = writeln!(
                            out,
                            "match {} {{ Some(v) => w.put_global({number}, v), None => if w.long(&{path:?}) {{ return; }} }}",
                            see(&value)
                        );
                        return Some(1);
                    }
                    _ => return None,
                };
                let value = self.value(value, scope)?;
                let _ = writeln!(
                    out,
                    "if !(match {} {{ Some((n, v)) => {put}v), None => false }}) && w.long(&{path:?}) {{ return; }}",
                    see(&format!("({of}, {value})"))
                );
                Some(1)
            }
            Statement::While(condition, body) => {
                let (condition, mut many) = self.change_if(condition, path, scope);
                let _ = writeln!(out, "while {condition} {{");
                path.push(0);
                many += self.body(body, path, scope, out);
                path.pop();
                out.push_str("}\n");
                (many > 0).then_some(many)
            }
            Statement::If(condition, then, otherwise) => {
                let (condition, mut many) = self.change_if(condition, path, scope);
                let _ = writeln!(out, "if {condition} {{");
                path.push(0);
                many += self.body(then, path, scope, out);
                path.pop();
                if !otherwise.is_empty() {
                    out.push_str("} else {\n");
                    path.push(1);
                    many += self.body(otherwise, path, scope, out);
                    path.pop();
                }
                out.push_str("}\n");
                (many > 0).then_some(many)
            }
            Statement::ForEach(slot, of, body) => {
                let (all, held) = self.each(of, scope)?;
                let mut set = HashSet::new();
                set_in(body, true, &mut set);
                // The body may change what is gone through, so this is found out first.
                let all = see(&format!("{all}.collect::<Vec<_>>()"));
                let _ = writeln!(out, "match {all} {{ Some(all) => for s{slot} in all {{");
                let _ = writeln!(out, "w.set({slot}, {});", held.value(&format!("s{slot}")));
                let was = scope.held.remove(slot);
                if !set.contains(slot) {
                    scope.held.insert(*slot, held);
                }
                path.push(0);
                let many = self.body(body, path, scope, out);
                path.pop();
                scope.held.remove(slot);
                scope.held.extend(was.map(|was| (*slot, was)));
                let _ = writeln!(out, "}}, None => if w.long(&{path:?}) {{ return; }} }}");
                (many > 0).then_some(many)
            }
            Statement::ForRange(slot, from, to, body) => {
                let (from, to) = (self.int(from, scope)?, self.int(to, scope)?);
                let mut set = HashSet::new();
                set_in(body, true, &mut set);
                let ends = see(&format!("({from}, {to})"));
                let _ = writeln!(
                    out,
                    "match {ends} {{ Some((from, to)) => for s{slot} in range(from, to) {{\nw.set({slot}, Value::Int(s{slot}));"
                );
                let was = scope.held.remove(slot);
                if !set.contains(slot) {
                    scope.held.insert(*slot, Held::Int);
                }
                path.push(0);
                let many = self.body(body, path, scope, out);
                path.pop();
                scope.held.remove(slot);
                scope.held.extend(was.map(|was| (*slot, was)));
                let _ = writeln!(out, "}}, None => if w.long(&{path:?}) {{ return; }} }}");
                (many > 0).then_some(many)
            }
            Statement::Break => {
                out.push_str("break;\n");
                // So that the interpreter never does an `if` with this in it, as it could not leave the loop.
                Some(1)
            }
            Statement::Continue => {
                out.push_str("continue;\n");
                Some(1)
            }
            _ => None,
        }
    }

    /// The condition of a statement, and whether the Rust works it out itself.
    fn change_if(&self, condition: &Op, path: &[usize], scope: &mut Scope) -> (String, usize) {
        let calls = scope.calls.clone();
        let long = format!("match w.long_truth(&{path:?}) {{ Some(t) => t, None => return }}");
        match self.truth(condition, scope) {
            Some(rust) => (
                format!("match {} {{ Some(t) => t, None => {long} }}", see(&rust)),
                1,
            ),
            None => {
                scope.calls = calls;
                (long, 0)
            }
        }
    }

    // ---- Expressions

    fn type_of(&self, op: &Op, scope: &Scope) -> Option<ValueType> {
        let model = &self.program.model;
        let attribute = |classes: &Classes, class: TypeId, slot: u32| {
            let all = &classes[class].attributes;
            let found = all.iter().find(|a| a.slot == slot as usize)?;
            Some(found.value_type.clone())
        };
        Some(match op {
            Op::Const(Value::Boolean(_)) => ValueType::Boolean,
            Op::Const(Value::Int(_)) => ValueType::Int,
            Op::Const(Value::Double(_)) => ValueType::Double,
            Op::Const(Value::String(_)) => ValueType::String,
            Op::Const(Value::Enum(id, _)) => ValueType::Enum(*id),
            Op::Slot(slot) => scope.types.get(*slot as usize)?.clone()?,
            Op::Global(number) => self.program.globals[*number as usize].1.clone(),
            Op::NodeAttribute(of, slot) => match self.type_of(of, scope)? {
                ValueType::Node(class) => attribute(&model.nodes, class, *slot)?,
                _ => return None,
            },
            Op::EdgeAttribute(of, slot) => match self.type_of(of, scope)? {
                ValueType::Edge(class) => attribute(&model.edges, class, *slot)?,
                _ => return None,
            },
            Op::ObjectAttribute(of, slot) => match self.type_of(of, scope)? {
                ValueType::Object(class) => attribute(&model.objects, class, *slot)?,
                _ => return None,
            },
            Op::Index(of, _) => match self.type_of(of, scope)? {
                ValueType::Array(item) => *item,
                _ => return None,
            },
            Op::ToDouble(_) | Op::DoubleArithmetic(..) => ValueType::Double,
            Op::ToInt(_) | Op::Arithmetic(..) => ValueType::Int,
            Op::ToText(_) | Op::Concatenate(..) => ValueType::String,
            Op::Not(_)
            | Op::And(..)
            | Op::Or(..)
            | Op::Equal(..)
            | Op::NotEqual(..)
            | Op::Compare(..)
            | Op::CompareDoubles(..)
            | Op::Derives(..)
            | Op::In(..) => ValueType::Boolean,
            Op::Negate(of) => self.type_of(of, scope)?,
            Op::Choose(_, yes, no) => {
                let (yes, no) = (self.type_of(yes, scope)?, self.type_of(no, scope)?);
                match yes == no {
                    true => yes,
                    false => return None,
                }
            }
            Op::Call(function, _) => self.program.functions[*function].returns.first()?.clone(),
            Op::Builtin(builtin, of) => match builtin {
                Builtin::Min | Builtin::Max | Builtin::Abs => self.type_of(&of[0], scope)?,
                Builtin::Floor
                | Builtin::Ceil
                | Builtin::Round
                | Builtin::Sqrt
                | Builtin::Sin
                | Builtin::Cos
                | Builtin::Tan
                | Builtin::Arctan
                | Builtin::Pow
                | Builtin::Log
                | Builtin::Sign => ValueType::Double,
                Builtin::Size | Builtin::Count(_) | Builtin::IndexOf => ValueType::Int,
                Builtin::Empty => ValueType::Boolean,
                Builtin::Peek => match self.type_of(&of[0], scope)? {
                    ValueType::Array(item) => *item,
                    _ => return None,
                },
                Builtin::Source | Builtin::Target => ValueType::Node(TypeId(0)),
                _ => return None,
            },
            Op::Flat(both) => return self.type_of(&both.1, scope),
            Op::Ready(ready) => return self.type_of(&ready.long, scope),
            Op::Const(_) | Op::Array(_) | Op::New(..) | Op::CopyGraph(_) | Op::TypeOf(_) => {
                return None;
            }
        })
    }

    /// How something would best be held.
    fn suits(&self, op: &Op, scope: &Scope) -> Held {
        match op {
            Op::Slot(slot) if let Some(held) = scope.held.get(slot) => *held,
            Op::TypeOf(of) => match self.type_of(of, scope) {
                Some(ValueType::Node(_)) => Held::Class(Kind::Node),
                Some(ValueType::Edge(_)) => Held::Class(Kind::Edge),
                _ => Held::Any,
            },
            Op::Const(Value::NodeType(_)) => Held::Class(Kind::Node),
            Op::Const(Value::EdgeType(_)) => Held::Class(Kind::Edge),
            op => self.type_of(op, scope).map_or(Held::Any, |t| Held::of(&t)),
        }
    }

    /// Rust that gives something held in this way.
    fn held(&self, op: &Op, held: Held, scope: &mut Scope) -> Option<String> {
        match held {
            Held::Double => self.double(op, scope),
            Held::Int => self.int(op, scope),
            Held::Truth => self.truth(op, scope),
            Held::Item(id) => self.item(op, id, scope),
            Held::Node => self.node(op, scope),
            Held::Edge => self.edge(op, scope),
            Held::Class(kind) => self.class(op, kind, scope),
            Held::Any => self.value(op, scope),
            Held::Lent => self.lent(op, scope),
        }
    }

    /// The same for both branches of a choice, a call, and whatever can be read from where it is.
    fn common(&self, op: &Op, held: Held, scope: &mut Scope) -> Option<String> {
        match op {
            Op::Slot(slot) if scope.held.get(slot) == Some(&held) => Some(format!("s{slot}")),
            Op::Flat(both) => self.held(&both.1, held, scope),
            Op::Choose(condition, yes, no) => {
                let condition = self.truth(condition, scope)?;
                let (yes, no) = (self.held(yes, held, scope)?, self.held(no, held, scope)?);
                Some(format!("(if {condition} {{ {yes} }} else {{ {no} }})"))
            }
            Op::Call(function, arguments) => {
                let (takes, gives) = self.function(*function)?;
                let mut rust = format!("{}(g", self.function_name(*function));
                for (argument, held) in arguments.iter().zip(takes) {
                    let _ = write!(rust, ", {}", self.held(argument, held, scope)?);
                }
                rust.push_str(")?");
                scope.calls.insert(*function);
                match gives == held {
                    true => Some(rust),
                    false if gives == Held::Any => held.read(&format!("&{rust}")),
                    false if held == Held::Any => Some(gives.value(&rust)),
                    false => None,
                }
            }
            _ => held.read(&self.place(op, scope)?),
        }
    }

    /// A reference to something that is kept as a value somewhere.
    fn place(&self, op: &Op, scope: &mut Scope) -> Option<String> {
        Some(match op {
            Op::Slot(slot) => match scope.held.get(slot) {
                Some(Held::Lent) => format!("s{slot}"),
                Some(Held::Any) => format!("&s{slot}"),
                Some(_) => return None,
                None if scope.framed => format!("at(f, {slot})?"),
                None => return None,
            },
            Op::Global(number) => format!("g.global({number})"),
            Op::NodeAttribute(of, slot) => {
                format!("at(of_node(g, {})?, {slot})?", self.node(of, scope)?)
            }
            Op::EdgeAttribute(of, slot) => {
                format!("at(of_edge(g, {})?, {slot})?", self.edge(of, scope)?)
            }
            Op::ObjectAttribute(of, slot) => {
                format!("at(of_object(g, {})?, {slot})?", self.lent(of, scope)?)
            }
            Op::Index(of, index) => {
                let of = self.place(of, scope)?;
                format!("in_array({of}, {})?", self.int(index, scope)?)
            }
            _ => return None,
        })
    }

    /// A reference to anything.
    fn lent(&self, op: &Op, scope: &mut Scope) -> Option<String> {
        if let Some(place) = self.place(op, scope) {
            return Some(place);
        }
        Some(format!("&{}", self.value(op, scope)?))
    }

    /// A whole value.
    fn value(&self, op: &Op, scope: &mut Scope) -> Option<String> {
        if let Op::Const(Value::Null) = op {
            return Some("Value::Null".into());
        }
        match self.suits(op, scope) {
            Held::Any => self.common(op, Held::Any, scope),
            Held::Lent => Some(format!("{}.clone()", self.place(op, scope)?)),
            held => Some(held.value(&self.held(op, held, scope)?)),
        }
    }

    fn double(&self, op: &Op, scope: &mut Scope) -> Option<String> {
        Some(match op {
            Op::Const(Value::Double(d)) if d.is_finite() => format!("({d:?}f64)"),
            Op::Const(Value::Double(d)) => format!("f64::from_bits({})", d.to_bits()),
            Op::ToDouble(of) => match self.suits(of, scope) {
                held @ (Held::Int | Held::Item(_)) => {
                    format!("f64::from({})", self.held(of, held, scope)?)
                }
                Held::Double => self.double(of, scope)?,
                _ => return None,
            },
            Op::DoubleArithmetic(arithmetic, a, b) => {
                let sign = match arithmetic {
                    Arithmetic::Add => '+',
                    Arithmetic::Subtract => '-',
                    Arithmetic::Multiply => '*',
                    Arithmetic::Divide => '/',
                    Arithmetic::Remainder => '%',
                };
                let (a, b) = (self.double(a, scope)?, self.double(b, scope)?);
                format!("({a} {sign} {b})")
            }
            Op::Negate(of) => format!("(-{})", self.double(of, scope)?),
            Op::Builtin(builtin, of) => {
                let (before, after) = match builtin {
                    Builtin::Min | Builtin::Max => {
                        let (a, b) = (self.double(&of[0], scope)?, self.double(&of[1], scope)?);
                        let least = *builtin == Builtin::Min;
                        let name = if least { "least" } else { "most" };
                        return Some(format!("{name}({a}, {b})"));
                    }
                    Builtin::Pow => {
                        let (a, b) = (self.number(&of[0], scope)?, self.number(&of[1], scope)?);
                        return Some(format!("pow({a}, {b})"));
                    }
                    Builtin::Abs => return Some(format!("{}.abs()", self.double(&of[0], scope)?)),
                    Builtin::Floor => ("", ".floor()"),
                    Builtin::Ceil => ("", ".ceil()"),
                    Builtin::Round => ("", ".round_ties_even()"),
                    Builtin::Sqrt => ("", ".sqrt()"),
                    Builtin::Sin => ("sin(", ")"),
                    Builtin::Cos => ("cos(", ")"),
                    Builtin::Tan => ("tan(", ")"),
                    Builtin::Arctan => ("atan(", ")"),
                    Builtin::Log => ("log(", ")"),
                    Builtin::Sign => ("sign(", ")"),
                    _ => return None,
                };
                format!("{before}{}{after}", self.number(&of[0], scope)?)
            }
            _ => return self.common(op, Held::Double, scope),
        })
    }

    /// A double, also from a whole number.
    fn number(&self, op: &Op, scope: &mut Scope) -> Option<String> {
        match self.suits(op, scope) {
            Held::Int => Some(format!("f64::from({})", self.int(op, scope)?)),
            _ => self.double(op, scope),
        }
    }

    fn int(&self, op: &Op, scope: &mut Scope) -> Option<String> {
        Some(match op {
            Op::Const(Value::Int(i)) => format!("({i}i32)"),
            Op::Arithmetic(arithmetic, a, b) => {
                let (a, b) = (self.int(a, scope)?, self.int(b, scope)?);
                match arithmetic {
                    Arithmetic::Add => format!("{a}.wrapping_add({b})"),
                    Arithmetic::Subtract => format!("{a}.wrapping_sub({b})"),
                    Arithmetic::Multiply => format!("{a}.wrapping_mul({b})"),
                    Arithmetic::Divide => format!("{a}.checked_div({b})?"),
                    Arithmetic::Remainder => format!("{a}.checked_rem({b})?"),
                }
            }
            Op::ToInt(of) => match self.suits(of, scope) {
                Held::Double => format!("({} as i32)", self.double(of, scope)?),
                held @ (Held::Int | Held::Item(_)) => self.held(of, held, scope)?,
                _ => return None,
            },
            Op::Negate(of) => format!("{}.wrapping_neg()", self.int(of, scope)?),
            Op::Builtin(builtin, of) => match builtin {
                Builtin::Min => {
                    format!(
                        "{}.min({})",
                        self.int(&of[0], scope)?,
                        self.int(&of[1], scope)?
                    )
                }
                Builtin::Max => {
                    format!(
                        "{}.max({})",
                        self.int(&of[0], scope)?,
                        self.int(&of[1], scope)?
                    )
                }
                Builtin::Abs => format!("{}.wrapping_abs()", self.int(&of[0], scope)?),
                Builtin::Size => match &of[0] {
                    Op::Builtin(Builtin::AllNodes, class)
                        if let [Op::Const(Value::NodeType(class))] = &class[..] =>
                    {
                        format!("count_nodes(g, {})", class.0)
                    }
                    of => match self.each(of, scope) {
                        Some((all, _)) => format!("({all}.count() as i32)"),
                        None => format!("size({})?", self.lent(of, scope)?),
                    },
                },
                Builtin::Count(way) => {
                    let all = self.around(*way, "edges", of, scope)?;
                    format!("({all}.count() as i32)")
                }
                _ => return None,
            },
            _ => return self.common(op, Held::Int, scope),
        })
    }

    fn item(&self, op: &Op, id: u16, scope: &mut Scope) -> Option<String> {
        match op {
            Op::Const(Value::Enum(of, number)) if *of == id => Some(format!("({number}i32)")),
            _ => self.common(op, Held::Item(id), scope),
        }
    }

    fn node(&self, op: &Op, scope: &mut Scope) -> Option<String> {
        match op {
            Op::Builtin(Builtin::Source, of) => {
                Some(format!("source(g, {})?", self.edge(&of[0], scope)?))
            }
            Op::Builtin(Builtin::Target, of) => {
                Some(format!("target(g, {})?", self.edge(&of[0], scope)?))
            }
            _ => self.common(op, Held::Node, scope),
        }
    }

    fn edge(&self, op: &Op, scope: &mut Scope) -> Option<String> {
        self.common(op, Held::Edge, scope)
    }

    fn class(&self, op: &Op, kind: Kind, scope: &mut Scope) -> Option<String> {
        match (op, kind) {
            (Op::Const(Value::NodeType(class)), Kind::Node)
            | (Op::Const(Value::EdgeType(class)), Kind::Edge) => Some(format!("{}u16", class.0)),
            (Op::TypeOf(of), Kind::Node) => {
                Some(format!("class_of_node(g, {})", self.node(of, scope)?))
            }
            (Op::TypeOf(of), Kind::Edge) => {
                Some(format!("class_of_edge(g, {})", self.edge(of, scope)?))
            }
            _ => None,
        }
    }

    fn truth(&self, op: &Op, scope: &mut Scope) -> Option<String> {
        let sign = |compare: &Compare| match compare {
            Compare::Less => "<",
            Compare::LessEqual => "<=",
            Compare::Greater => ">",
            Compare::GreaterEqual => ">=",
        };
        Some(match op {
            Op::Const(Value::Boolean(b)) => b.to_string(),
            Op::Not(of) => format!("(!{})", self.truth(of, scope)?),
            Op::And(a, b) => format!("({} && {})", self.truth(a, scope)?, self.truth(b, scope)?),
            Op::Or(a, b) => format!("({} || {})", self.truth(a, scope)?, self.truth(b, scope)?),
            Op::CompareDoubles(compare, a, b) => {
                let (a, b) = (self.double(a, scope)?, self.double(b, scope)?);
                format!("({a} {} {b})", sign(compare))
            }
            Op::Compare(compare, a, b) => {
                let (a, b) = (self.int(a, scope)?, self.int(b, scope)?);
                format!("({a} {} {b})", sign(compare))
            }
            Op::Equal(a, b) => self.equal(a, b, "==", scope)?,
            Op::NotEqual(a, b) => self.equal(a, b, "!=", scope)?,
            Op::Derives(compare, kind, a, b) => {
                // Which classes it may be is known, if one of the two is.
                let classes = match kind {
                    Kind::Node => &self.program.model.nodes,
                    Kind::Edge => &self.program.model.edges,
                };
                let holds = |a: TypeId, b: TypeId| match compare {
                    Compare::Less => a != b && classes.is_a(a, b),
                    Compare::LessEqual => classes.is_a(a, b),
                    Compare::Greater => a != b && classes.is_a(b, a),
                    Compare::GreaterEqual => classes.is_a(b, a),
                };
                let constant = |op: &Op| match op {
                    Op::Const(Value::NodeType(class) | Value::EdgeType(class)) => Some(*class),
                    _ => None,
                };
                let (of, set) = match (constant(a), constant(b)) {
                    (_, Some(b)) => (a, self.set(classes, &|a| holds(a, b))),
                    (Some(a), _) => (b, self.set(classes, &|b| holds(a, b))),
                    _ => return None,
                };
                format!("among({}, {set})", self.class(of, *kind, scope)?)
            }
            Op::In(item, items) => {
                let item = self.lent(item, scope)?;
                format!("items({}).contains({item})", self.place(items, scope)?)
            }
            Op::Builtin(Builtin::Empty, of) => match self.each(&of[0], scope) {
                Some((all, _)) => format!("{all}.next().is_none()"),
                None => format!("array({})?.is_empty()", self.place(&of[0], scope)?),
            },
            _ => return self.common(op, Held::Truth, scope),
        })
    }

    fn equal(&self, a: &Op, b: &Op, sign: &str, scope: &mut Scope) -> Option<String> {
        let held = self.suits(a, scope);
        let plain = !matches!(held, Held::Any | Held::Lent);
        if plain && held == self.suits(b, scope) {
            let (a, b) = (self.held(a, held, scope)?, self.held(b, held, scope)?);
            return Some(format!("({a} {sign} {b})"));
        }
        if let (Op::Const(Value::String(text)), of) | (of, Op::Const(Value::String(text))) = (a, b)
        {
            let not = if sign == "==" { "" } else { "!" };
            return Some(format!("{not}is_text({}, {text:?})", self.lent(of, scope)?));
        }
        let (a, b) = (self.lent(a, scope)?, self.lent(b, scope)?);
        Some(format!("(*({a}) {sign} *({b}))"))
    }

    /// Rust for all classes of which something holds.
    fn set(&self, classes: &Classes, holds: &dyn Fn(TypeId) -> bool) -> String {
        let mut bits = vec![0u64; classes.len().div_ceil(64)];
        for (class, _) in classes.iter().filter(|(class, _)| holds(*class)) {
            bits[class.index() / 64] |= 1 << (class.index() % 64);
        }
        format!("&{bits:?}")
    }

    /// An iterator over what is in an array that need not be made for it.
    fn each(&self, op: &Op, scope: &mut Scope) -> Option<(String, Held)> {
        let Op::Builtin(builtin, of) = op else {
            return None;
        };
        Some(match (builtin, &of[..]) {
            (Builtin::AllNodes, [Op::Const(Value::NodeType(class))]) => {
                (format!("nodes(g, {})", class.0), Held::Node)
            }
            (Builtin::AllEdges, [Op::Const(Value::EdgeType(class))]) => {
                (format!("all_edges(g, {})", class.0), Held::Edge)
            }
            (Builtin::Edges(way), of) => (self.around(*way, "edges", of, scope)?, Held::Edge),
            (Builtin::Adjacent(way), of) => (self.around(*way, "adjacent", of, scope)?, Held::Node),
            _ => return None,
        })
    }

    fn around(&self, way: Way, what: &str, of: &[Op], scope: &mut Scope) -> Option<String> {
        let [
            node,
            Op::Const(Value::EdgeType(edge)),
            Op::Const(Value::NodeType(other)),
        ] = of
        else {
            return None;
        };
        let (nodes, edges) = (&self.program.model.nodes, &self.program.model.edges);
        let node = self.node(node, scope)?;
        // Only edges with a direction leave a node, or arrive.
        let suits = |class: TypeId| {
            edges.is_a(class, *edge)
                && (way == Way::Both || edges[class].direction == Direction::Directed)
        };
        let way = match way {
            Way::Out => 0,
            Way::In => 1,
            Way::Both => 2,
        };
        let (edges, nodes) = (
            self.set(edges, &suits),
            self.set(nodes, &|class| nodes.is_a(class, *other)),
        );
        Some(format!("{what}::<{way}>(g, {node}, {edges}, {nodes})?"))
    }
}
