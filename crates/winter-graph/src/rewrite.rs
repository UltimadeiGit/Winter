//! Rewrites, statements, sequences and expressions.

use std::sync::Arc;

use crate::{
    Engine, Graph, NodeId, Program, TypeId, Value,
    code::*,
    compiled::{Piece, Work, sign},
    engine::{Applied, Parts, found_at},
    graph::NONE,
    syntax::ast::{Apply, Join},
    value::{least, most},
};

const NO_NODE: &str =
    "cannot change an attribute of a node that is null, deleted or of another class by now";
const NO_EDGE: &str =
    "cannot change an attribute of an edge that is null, deleted or of another class by now";

/// How a block of statements ended.
enum Flow {
    Next,
    Break,
    Continue,
    /// The values are in the engine.
    Return,
}

/// Work put off until a rule has finished: a frame, and what to do in it.
pub(crate) type Deferred<'p> = Vec<(Vec<Value>, &'p [Later])>;

type PlaceChange<'a> = Box<dyn FnOnce(&mut Engine, &mut Value) + 'a>;

impl Engine {
    pub(crate) fn rewrite<'p>(
        &mut self,
        program: &'p Program,
        graph: &mut Graph,
        rewrite: &'p Rewrite,
        parts: &Parts,
        later: &mut Deferred<'p>,
    ) -> Vec<Value> {
        if rewrite.only_evaluates {
            for body in &rewrite.evaluate {
                self.block(program, graph, body);
            }
            return Vec::new();
        }
        for (slot, value) in &rewrite.defines {
            let value = self.eval(program, graph, value);
            self.set(*slot, value);
        }
        // First the shape of the graph.
        for new in &rewrite.nodes {
            let class = self.new_class(graph, &new.class);
            let node = graph.add_node(class);
            if let NewClass::CloneOf(of) = new.class
                && let Value::Node(of) = *self.get(of)
            {
                *graph.node_values.get_mut(node.index) = graph.node_values.get(of.index).clone();
            }
            self.set(new.slot, node.into());
            self.note(node.into());
        }
        for retype in &rewrite.node_retypes {
            self.keep_all(graph, retype);
            let class = self.new_class(graph, &retype.class);
            let Value::Node(node) = *self.get(retype.from[0]) else {
                continue;
            };
            if !graph.has_node(node) {
                continue;
            }
            graph.retype_node(node, class);
            for &other in &retype.from[1..] {
                if let Value::Node(other) = *self.get(other)
                    && other != node
                    && graph.has_node(other)
                {
                    absorb(graph, node, other);
                }
            }
            self.set(retype.slot, node.into());
            self.note(node.into());
        }
        for retype in &rewrite.edge_retypes {
            self.keep_all(graph, retype);
            let class = self.new_class(graph, &retype.class);
            if let Value::Edge(edge) = *self.get(retype.from[0])
                && graph.has_edge(edge)
            {
                graph.retype_edge(edge, class);
                self.set(retype.slot, edge.into());
                self.note(edge.into());
            }
        }
        for &(edge, end, node) in &rewrite.moves {
            if let (Value::Edge(edge), Value::Node(node)) = (self.get(edge), self.get(node))
                && graph.has_edge(*edge)
                && graph.has_node(*node)
            {
                match end {
                    0 => graph.set_source(*edge, *node),
                    _ => graph.set_target(*edge, *node),
                }
            }
        }
        for new in &rewrite.edges {
            let class = self.new_class(graph, &new.class);
            let (&Value::Node(source), &Value::Node(target)) =
                (self.get(new.ends[0]), self.get(new.ends[1]))
            else {
                self.fail("a new edge has no node at one end");
                continue;
            };
            if !graph.has_node(source) || !graph.has_node(target) {
                self.fail("a new edge would join a node that has been deleted");
                continue;
            }
            let edge = graph.add_edge(class, source, target);
            if let NewClass::CloneOf(of) = new.class
                && let Value::Edge(of) = *self.get(of)
            {
                *graph.edge_values.get_mut(edge.index) = graph.edge_values.get(of.index).clone();
            }
            self.set(new.slot, edge.into());
            self.note(edge.into());
        }
        for (slot, values) in rewrite
            .nodes
            .iter()
            .chain(&rewrite.edges)
            .map(|n| (n.slot, &n.values))
            .chain(
                rewrite
                    .node_retypes
                    .iter()
                    .chain(&rewrite.edge_retypes)
                    .map(|r| (r.slot, &r.values)),
            )
        {
            for (attribute, value) in values {
                let value = self.eval(program, graph, value);
                match *self.get(slot) {
                    Value::Node(node) => *graph.node_value_mut(node, *attribute as usize) = value,
                    Value::Edge(edge) => *graph.edge_value_mut(edge, *attribute as usize) = value,
                    _ => {}
                }
            }
        }
        // Then nested rewrites, and then this one's own computations.
        for part in &rewrite.parts {
            match part {
                PartRewrite::Alternative(slot, cases) => {
                    if let Value::Int(case) = *self.get(*slot) {
                        self.rewrite(program, graph, &cases[case as usize], parts, later);
                    }
                }
                PartRewrite::Iterated {
                    site,
                    slots,
                    rewrite,
                } => {
                    for found in found_at(parts, *site) {
                        let start = self.base + slots[0] as usize;
                        self.values[start..start + found.values.len()]
                            .clone_from_slice(&found.values);
                        self.rewrite(program, graph, rewrite, &found.parts, later);
                    }
                }
            }
        }
        for here in &rewrite.here {
            match here {
                Here::Evaluate(body) => {
                    self.block(program, graph, body);
                }
                Here::Emit(values) => self.emit(program, graph, values),
                Here::Apply {
                    site,
                    subpattern,
                    arguments,
                    outputs,
                } => {
                    let Some((_, found)) = parts.iter().find(|(s, _)| s == site) else {
                        continue;
                    };
                    let rule = &program.subpatterns[*subpattern];
                    let arguments: Vec<Value> = arguments
                        .iter()
                        .map(|a| self.eval(program, graph, a))
                        .collect();
                    let results: Vec<Value> =
                        self.with_frame(rule.frame, &found[0].values, |engine| {
                            for (&slot, value) in rule.rewrite.parameters.iter().zip(arguments) {
                                engine.set(slot, value);
                            }
                            engine.rewrite(program, graph, &rule.rewrite, &found[0].parts, later);
                            rule.rewrite
                                .outputs
                                .iter()
                                .map(|&slot| engine.get(slot).clone())
                                .collect()
                        });
                    for (&slot, value) in outputs.iter().zip(results) {
                        self.set(slot, value);
                    }
                }
            }
        }
        for body in &rewrite.evaluate {
            self.block(program, graph, body);
        }
        let returns = rewrite
            .returns
            .iter()
            .map(|value| self.eval(program, graph, value))
            .collect();
        for &slot in &rewrite.delete {
            match *self.get(slot) {
                Value::Node(node) => graph.delete_node(node),
                Value::Edge(edge) => graph.delete_edge(edge),
                _ => {}
            }
        }
        if !rewrite.later.is_empty() {
            later.push((self.values[self.base..].to_vec(), &rewrite.later));
        }
        returns
    }

    /// Remembers something just made, if anyone wants to know.
    fn note(&mut self, element: Value) {
        if self.recording() {
            self.made.push(element);
        }
    }

    fn new_class(&self, graph: &Graph, class: &NewClass) -> TypeId {
        match class {
            NewClass::Fixed(class) => *class,
            NewClass::Like(slot) | NewClass::CloneOf(slot) => match self.get(*slot) {
                Value::Node(node) => graph.nodes.get(node.index).class,
                Value::Edge(edge) => graph.edges.get(edge.index).class,
                _ => TypeId(0),
            },
        }
    }

    fn keep_all(&mut self, graph: &Graph, retype: &Retype) {
        for &(from, slot) in &retype.keep {
            let of = self.get(from).clone();
            self.keep(graph, &of, slot);
        }
    }

    /// Puts the attributes something has now in a slot, to read them from later.
    fn keep(&mut self, graph: &Graph, of: &Value, slot: Slot) {
        let values = match *of {
            Value::Node(node) => graph.last_node_values(node),
            Value::Edge(edge) => graph.last_edge_values(edge),
            Value::Object(object) => graph.objects.get(object.0).values.as_ref(),
            _ => None,
        };
        let values = values.map_or(Vec::new(), |values| values.to_vec());
        self.set(slot, Value::Array(Arc::new(values)));
    }

    // Statements

    /// Runs statements for their effect.
    pub(crate) fn block(&mut self, program: &Program, graph: &mut Graph, body: &[Statement]) {
        self.statements(program, graph, body);
    }

    fn statements(&mut self, program: &Program, graph: &mut Graph, body: &[Statement]) -> Flow {
        for statement in body {
            if self.error.is_some() {
                return Flow::Return;
            }
            match self.statement(program, graph, statement) {
                Flow::Next => {}
                other => return other,
            }
        }
        Flow::Next
    }

    /// One statement alone.
    pub(crate) fn one(&mut self, program: &Program, graph: &mut Graph, statement: &Statement) {
        self.statement(program, graph, statement);
    }

    fn statement(&mut self, program: &Program, graph: &mut Graph, statement: &Statement) -> Flow {
        match statement {
            Statement::Set(place, value) => {
                let value = self.eval(program, graph, value);
                self.put(program, graph, place, value);
            }
            Statement::Call(procedure, arguments, targets) => {
                self.call(program, graph, &program.procedures[*procedure], arguments);
                if !targets.is_empty() {
                    let results = std::mem::take(&mut self.returned);
                    for (place, value) in targets.iter().zip(results) {
                        self.put(program, graph, place, value);
                    }
                }
            }
            Statement::Change(change, arguments, targets) => {
                if *change == Change::Emit {
                    self.emit(program, graph, arguments);
                    return Flow::Next;
                }
                let arguments = self.all(program, graph, arguments);
                let result = self.change(graph, *change, &arguments);
                if let [place] = &targets[..] {
                    self.put(program, graph, place, result);
                }
            }
            Statement::ChangeArray(change, place, arguments) => {
                let arguments = self.all(program, graph, arguments);
                let change = |engine: &mut Self, value: &mut Value| {
                    if let Value::Null = value {
                        *value = Value::Array(Arc::default());
                    }
                    let Value::Array(items) = value else {
                        return engine.fail("expected an array");
                    };
                    let items = Arc::make_mut(items);
                    match (change, arguments.into_iter().next()) {
                        (ArrayChange::Add, Some(value)) => items.push(value),
                        (ArrayChange::AddAll, Some(Value::Array(more))) => {
                            items.extend(more.iter().cloned())
                        }
                        (ArrayChange::Remove, Some(Value::Int(at)))
                            if (at as usize) < items.len() =>
                        {
                            items.remove(at as usize);
                        }
                        (ArrayChange::Remove, None) if !items.is_empty() => {
                            items.pop();
                        }
                        (ArrayChange::Clear, _) => items.clear(),
                        _ => engine.fail("there is nothing at that place in the array"),
                    }
                };
                self.change_place(program, graph, place, Box::new(change));
            }
            Statement::If(condition, then, otherwise) => {
                let body = if self.truth(program, graph, condition) {
                    then
                } else {
                    otherwise
                };
                return self.statements(program, graph, body);
            }
            Statement::ForRange(slot, from, to, body) => {
                let (from, to) = (
                    self.eval(program, graph, from),
                    self.eval(program, graph, to),
                );
                let (Value::Int(from), Value::Int(to)) = (from, to) else {
                    return Flow::Next;
                };
                // Like GrGen, count down if the end comes before the start.
                let step = if to < from { -1 } else { 1 };
                let mut i = from;
                loop {
                    self.set(*slot, i.into());
                    match self.statements(program, graph, body) {
                        Flow::Break => break,
                        flow @ Flow::Return => return flow,
                        Flow::Next | Flow::Continue => {}
                    }
                    if i == to {
                        break;
                    }
                    i += step;
                }
            }
            Statement::ForEach(slot, container, body) => {
                let Value::Array(items) = self.eval(program, graph, container) else {
                    return Flow::Next;
                };
                for item in items.iter() {
                    self.set(*slot, item.clone());
                    match self.statements(program, graph, body) {
                        Flow::Break => break,
                        flow @ Flow::Return => return flow,
                        Flow::Next | Flow::Continue => {}
                    }
                }
            }
            Statement::While(condition, body) => {
                while self.error.is_none() && self.truth(program, graph, condition) {
                    match self.statements(program, graph, body) {
                        Flow::Break => break,
                        flow @ Flow::Return => return flow,
                        Flow::Next | Flow::Continue => {}
                    }
                }
            }
            Statement::Break => return Flow::Break,
            Statement::Continue => return Flow::Continue,
            Statement::Return(values) => {
                // Working out one value may call something that returns too.
                if let [value] = &values[..] {
                    let value = self.eval(program, graph, value);
                    self.returned.clear();
                    self.returned.push(value);
                } else {
                    self.returned = self.all(program, graph, values);
                }
                return Flow::Return;
            }
            Statement::Execute(sequence) => {
                self.sequence(program, graph, sequence);
            }
            Statement::Ready(rule, ready, body) => {
                if program.twin {
                    self.twin_body(program, graph, (rule, *ready), body);
                } else {
                    ready(&mut Work {
                        engine: self,
                        program,
                        graph,
                        body,
                    });
                }
            }
        }
        Flow::Next
    }

    /// Calls a function or procedure, leaving what it returns in `returned`.
    fn call(&mut self, program: &Program, graph: &mut Graph, routine: &Routine, arguments: &[Op]) {
        if !self.can_go_deeper() {
            return;
        }
        let (outer, base) = (self.base, self.values.len());
        for argument in arguments {
            let value = self.eval(program, graph, argument);
            self.values.push(value);
        }
        self.values.resize(base + routine.frame, Value::Null);
        self.base = base;
        self.returned.clear();
        self.statements(program, graph, &routine.body);
        self.values.truncate(base);
        self.base = outer;
    }

    /// Works out a function that is a single expression, in whichever way suits what
    /// is wanted of it. None if that cannot be done, which is an error by then.
    #[inline]
    fn call_for<T>(
        &mut self,
        program: &Program,
        graph: &mut Graph,
        arguments: &[Op],
        work: impl FnOnce(&mut Self, &mut Graph) -> T,
    ) -> Option<T> {
        // One that calls itself twice would otherwise go on long after it went too deep.
        if self.error.is_some() || !self.can_go_deeper() {
            return None;
        }
        let (outer, base) = (self.base, self.values.len());
        for argument in arguments {
            let value = self.eval(program, graph, argument);
            self.values.push(value);
        }
        self.base = base;
        let result = work(self, graph);
        self.values.truncate(base);
        self.base = outer;
        Some(result)
    }

    fn change(&mut self, graph: &mut Graph, change: Change, arguments: &[Value]) -> Value {
        let made: Value = match (change, arguments) {
            (Change::AddNode, &[Value::NodeType(class)]) => graph.add_node(class).into(),
            (
                Change::AddEdge,
                &[
                    Value::EdgeType(class),
                    Value::Node(source),
                    Value::Node(target),
                ],
            ) if graph.has_node(source) && graph.has_node(target) => {
                graph.add_edge(class, source, target).into()
            }
            (Change::Remove, &[Value::Node(node)]) => {
                graph.delete_node(node);
                return Value::Null;
            }
            (Change::Remove, &[Value::Edge(edge)]) => {
                graph.delete_edge(edge);
                return Value::Null;
            }
            (Change::RetypeNode, &[Value::Node(node), Value::NodeType(class)])
                if graph.has_node(node) =>
            {
                graph.retype_node(node, class);
                node.into()
            }
            (Change::RetypeEdge, &[Value::Edge(edge), Value::EdgeType(class)])
                if graph.has_edge(edge) =>
            {
                graph.retype_edge(edge, class);
                edge.into()
            }
            (Change::SetSource, &[Value::Edge(edge), Value::Node(node)])
                if graph.has_edge(edge) && graph.has_node(node) =>
            {
                graph.set_source(edge, node);
                return Value::Null;
            }
            (Change::SetTarget, &[Value::Edge(edge), Value::Node(node)])
                if graph.has_edge(edge) && graph.has_node(node) =>
            {
                graph.set_target(edge, node);
                return Value::Null;
            }
            (Change::CloneNode, &[Value::Node(node)]) if graph.has_node(node) => {
                let copy = graph.add_node(graph.node_class(node));
                *graph.node_values.get_mut(copy.index) = graph.node_values.get(node.index).clone();
                copy.into()
            }
            _ => {
                self.fail(format!(
                    "cannot do {change:?}: something is null or has been deleted"
                ));
                return Value::Null;
            }
        };
        self.note(made.clone());
        made
    }

    // Places

    fn put(&mut self, program: &Program, graph: &mut Graph, place: &Place, value: Value) {
        match place {
            Place::Slot(slot) => self.set(*slot, value),
            Place::NodeAttribute(of, slot) => match self.eval(program, graph, of) {
                Value::Node(node) => match graph.node_place(node, *slot as usize) {
                    Some(place) => *place = value,
                    None => self.fail(NO_NODE),
                },
                _ => self.fail(NO_NODE),
            },
            Place::EdgeAttribute(of, slot) => match self.eval(program, graph, of) {
                Value::Edge(edge) => match graph.edge_place(edge, *slot as usize) {
                    Some(place) => *place = value,
                    None => self.fail(NO_EDGE),
                },
                _ => self.fail(NO_EDGE),
            },
            Place::Global(number) => *graph.global_mut(*number as usize) = value,
            _ => {
                let change = |_: &mut Self, place: &mut Value| *place = value;
                self.change_place(program, graph, place, Box::new(change));
            }
        }
    }

    fn change_place(
        &mut self,
        program: &Program,
        graph: &mut Graph,
        place: &Place,
        change: PlaceChange,
    ) {
        // Take the value out, so that changing it needs neither the frame nor
        // the graph, and arrays held only here are not copied.
        match place {
            Place::Slot(slot) => {
                let mut value = std::mem::take(&mut self.values[self.base + *slot as usize]);
                change(self, &mut value);
                self.set(*slot, value);
            }
            Place::Global(number) => change(self, graph.global_mut(*number as usize)),
            Place::NodeAttribute(of, slot) => match self.eval(program, graph, of) {
                Value::Node(node) => match graph.node_place(node, *slot as usize) {
                    Some(place) => change(self, place),
                    None => self.fail(NO_NODE),
                },
                _ => self.fail(NO_NODE),
            },
            Place::EdgeAttribute(of, slot) => match self.eval(program, graph, of) {
                Value::Edge(edge) => match graph.edge_place(edge, *slot as usize) {
                    Some(place) => change(self, place),
                    None => self.fail(NO_EDGE),
                },
                _ => self.fail(NO_EDGE),
            },
            Place::ObjectAttribute(of, slot) => match self.eval(program, graph, of) {
                Value::Object(object) => {
                    change(self, graph.object_value_mut(object, *slot as usize))
                }
                _ => self.fail("cannot change an attribute of null"),
            },
            Place::Index(of, index) => {
                let Value::Int(index) = self.eval(program, graph, index) else {
                    return;
                };
                let change = |engine: &mut Self, value: &mut Value| {
                    let item = match value {
                        Value::Array(items) => Arc::make_mut(items).get_mut(index as usize),
                        _ => None,
                    };
                    match item {
                        Some(item) => change(engine, item),
                        None => engine.fail("there is nothing at that place in the array"),
                    }
                };
                self.change_place(program, graph, of, Box::new(change));
            }
        }
    }

    // Sequences

    pub(crate) fn sequence(
        &mut self,
        program: &Program,
        graph: &mut Graph,
        sequence: &Sequence,
    ) -> bool {
        if self.error.is_some() {
            return false;
        }
        match sequence {
            Sequence::Apply {
                rule,
                arguments,
                outputs,
                how,
            } => {
                let arguments = self.all(program, graph, arguments);
                let start = self.traced();
                let found = |count| Applied {
                    count,
                    returned: Vec::new(),
                };
                let applied = match how {
                    Apply::First => self.apply_rule(program, graph, *rule, &arguments, 1),
                    Apply::All => self.apply_rule(program, graph, *rule, &arguments, usize::MAX),
                    Apply::TestOnly => {
                        found(self.matches(program, graph, *rule, &arguments, 1).count)
                    }
                    Apply::TestAll => found(
                        self.matches(program, graph, *rule, &arguments, usize::MAX)
                            .count,
                    ),
                    Apply::Random(count) => {
                        let mut matches =
                            self.matches(program, graph, *rule, &arguments, usize::MAX);
                        let mut order: Vec<usize> = (0..matches.count).collect();
                        let count = (*count as usize).min(order.len());
                        for i in 0..count {
                            let other =
                                i + (graph.next_random() % (order.len() - i) as u64) as usize;
                            order.swap(i, other);
                        }
                        order.truncate(count);
                        self.apply_matches(program, graph, *rule, &mut matches, order.into_iter())
                    }
                };
                self.stepped(
                    program,
                    graph,
                    *rule,
                    &arguments,
                    *how,
                    applied.count,
                    start,
                );
                if applied.count == 0 || matches!(how, Apply::TestOnly | Apply::TestAll) {
                    return applied.count > 0;
                }
                let many = matches!(how, Apply::All | Apply::Random(_));
                for (i, place) in outputs.iter().enumerate() {
                    let value = if many {
                        let width = program.rules[*rule].rewrite.returns.len();
                        let values = applied.returned.iter().skip(i).step_by(width);
                        Value::Array(Arc::new(values.cloned().collect()))
                    } else {
                        applied.returned[i].clone()
                    };
                    self.put(program, graph, place, value);
                }
                true
            }
            Sequence::Value(value) => self.truth(program, graph, value),
            Sequence::Assign(place, value) => {
                let value = self.eval(program, graph, value);
                self.put(program, graph, place, value);
                true
            }
            Sequence::Store(body, place) => {
                let result = self.sequence(program, graph, body);
                self.put(program, graph, place, result.into());
                result
            }
            Sequence::Literal(value) => *value,
            Sequence::Not(body) => !self.sequence(program, graph, body),
            Sequence::Each(all) => {
                let mut last = true;
                for each in all {
                    last = self.sequence(program, graph, each);
                }
                last
            }
            Sequence::Binary {
                operator,
                random,
                sides,
            } => {
                let [left, right] = &**sides;
                let swap = *random && graph.next_random() & 1 == 1;
                let (first, second) = if swap { (right, left) } else { (left, right) };
                let one = self.sequence(program, graph, first);
                match (operator, one) {
                    (Join::LazyOr, true) => return true,
                    (Join::LazyAnd, false) => return false,
                    _ => {}
                }
                let two = self.sequence(program, graph, second);
                let (left, right) = if swap { (two, one) } else { (one, two) };
                match operator {
                    Join::ThenRight => right,
                    Join::ThenLeft => left,
                    Join::LazyOr | Join::Or => left | right,
                    Join::LazyAnd | Join::And => left & right,
                    Join::Xor => left ^ right,
                }
            }
            Sequence::Repeat { body, least, most } => {
                let mut times = 0;
                while most.is_none_or(|most| times < most) && self.sequence(program, graph, body) {
                    times += 1;
                }
                times >= *least
            }
            Sequence::If(condition, then, otherwise) => {
                if self.sequence(program, graph, condition) {
                    self.sequence(program, graph, then)
                } else {
                    otherwise
                        .as_ref()
                        .is_none_or(|otherwise| self.sequence(program, graph, otherwise))
                }
            }
            Sequence::While(condition, body) => {
                while self.sequence(program, graph, condition) {
                    self.sequence(program, graph, body);
                }
                true
            }
            Sequence::ForMatches {
                slot,
                rule,
                arguments,
                body,
            } => {
                let arguments = self.all(program, graph, arguments);
                let matches = self.matches(program, graph, *rule, &arguments, usize::MAX);
                let mut result = true;
                for values in matches.frames() {
                    self.set(*slot, Value::Array(Arc::new(values.to_vec())));
                    result &= self.sequence(program, graph, body);
                }
                result
            }
            Sequence::ForEach {
                slot,
                container,
                body,
            } => {
                let Value::Array(items) = self.eval(program, graph, container) else {
                    return true;
                };
                let mut result = true;
                for item in items.iter() {
                    self.set(*slot, item.clone());
                    result &= self.sequence(program, graph, body);
                }
                result
            }
            Sequence::Within {
                graph: inner,
                keep,
                body,
            } => {
                let Value::Graph(id) = self.eval(program, graph, inner) else {
                    self.fail("there is no graph to work in");
                    return false;
                };
                for (of, slot) in keep {
                    let of = self.eval(program, graph, of);
                    // What is not there is only a mistake once it is read.
                    self.error = None;
                    self.keep(graph, &of, *slot);
                }
                let work = |inner: &mut Graph| {
                    let outer = self.enter(id);
                    let result = self.sequence(program, inner, body);
                    self.leave(outer);
                    result
                };
                match graph.within(id, work) {
                    Some(result) => result,
                    None => {
                        self.fail("a graph is already being worked in");
                        false
                    }
                }
            }
            Sequence::Weighted(choices) => {
                let total: f64 = choices.iter().map(|(weight, _)| weight).sum();
                let mut at = unit(graph.next_random()) * total;
                for (weight, choice) in choices {
                    if at < *weight {
                        return self.sequence(program, graph, choice);
                    }
                    at -= weight;
                }
                choices
                    .last()
                    .is_some_and(|(_, last)| self.sequence(program, graph, last))
            }
            Sequence::Compute(body) => {
                self.block(program, graph, body);
                true
            }
        }
    }

    // Expressions

    fn all(&mut self, program: &Program, graph: &mut Graph, ops: &[Op]) -> Vec<Value> {
        ops.iter().map(|op| self.eval(program, graph, op)).collect()
    }

    #[inline]
    pub(crate) fn truth(&mut self, program: &Program, graph: &mut Graph, op: &Op) -> bool {
        match op {
            Op::Flat(both) => {
                let (flat, long) = &**both;
                match flat.truth(graph, &self.values[self.base..]) {
                    Some(truth) => truth,
                    None => self.truth(program, graph, long),
                }
            }
            Op::Ready(ready) => {
                let frame = &self.values[self.base..];
                let truth = match ready.piece {
                    Piece::Truth(truth) => truth(graph, frame),
                    _ => return self.eval(program, graph, op) == Value::Boolean(true),
                };
                match truth {
                    Some(truth) if !program.twin => truth,
                    truth => {
                        let long = self.truth(program, graph, &ready.long);
                        self.compare(&ready.rule, truth.map(Value::Boolean), &long.into());
                        long
                    }
                }
            }
            Op::CompareDoubles(compare, a, b) => {
                let a = self.double(program, graph, a);
                compare.holds(a, self.double(program, graph, b))
            }
            Op::And(a, b) => self.truth(program, graph, a) && self.truth(program, graph, b),
            Op::Or(a, b) => self.truth(program, graph, a) || self.truth(program, graph, b),
            Op::Not(a) => !self.truth(program, graph, a),
            Op::Call(function, arguments)
                if let Some(value) = program.functions[*function].value() =>
            {
                self.call_for(program, graph, arguments, |engine, graph| {
                    engine.truth(program, graph, value)
                })
                .unwrap_or_default()
            }
            _ => matches!(self.eval(program, graph, op), Value::Boolean(true)),
        }
    }

    fn number(&mut self, program: &Program, graph: &mut Graph, op: &Op) -> f64 {
        match self.eval(program, graph, op) {
            Value::Double(d) => d,
            Value::Int(i) => i.into(),
            _ => 0.0,
        }
    }

    /// The value of something simple, without copying it.
    #[inline]
    fn peek<'a>(&'a self, graph: &'a Graph, op: &'a Op) -> Option<&'a Value> {
        match op {
            Op::Const(value) => Some(value),
            Op::Slot(slot) => Some(self.get(*slot)),
            Op::NodeAttribute(of, slot) => match (&**of, slot) {
                (Op::Slot(of), slot) => match self.get(*of) {
                    Value::Node(node) => graph.last_node_values(*node)?.get(*slot as usize),
                    _ => None,
                },
                _ => None,
            },
            Op::EdgeAttribute(of, slot) => match &**of {
                Op::Slot(of) => match self.get(*of) {
                    Value::Edge(edge) => graph.last_edge_values(*edge)?.get(*slot as usize),
                    _ => None,
                },
                _ => None,
            },
            Op::Global(number) => Some(graph.global(*number as usize)),
            _ => None,
        }
    }

    /// Works out an expression. Only the most common ones are handled here,
    /// which keeps this small enough to be fast.
    pub(crate) fn eval(&mut self, program: &Program, graph: &mut Graph, op: &Op) -> Value {
        if let Some(value) = self.peek(graph, op) {
            return value.clone();
        }
        if let Op::DoubleArithmetic(..) = op {
            return Value::Double(self.double(program, graph, op));
        }
        self.eval_other(program, graph, op)
    }

    /// Works out something known to be a double, without making values on the way.
    fn double(&mut self, program: &Program, graph: &mut Graph, op: &Op) -> f64 {
        let wrong = if let Some(value) = self.peek(graph, op) {
            if let Value::Double(d) = value {
                return *d;
            }
            value.clone()
        } else {
            match op {
                Op::DoubleArithmetic(arithmetic, a, b) => {
                    let a = self.double(program, graph, a);
                    return arithmetic.of(a, self.double(program, graph, b));
                }
                Op::Choose(condition, yes, no) => {
                    let chosen = if self.truth(program, graph, condition) {
                        yes
                    } else {
                        no
                    };
                    return self.double(program, graph, chosen);
                }
                Op::Negate(of) => return -self.double(program, graph, of),
                Op::Builtin(Builtin::Min, of) => {
                    let a = self.double(program, graph, &of[0]);
                    return least(a, self.double(program, graph, &of[1]));
                }
                Op::Builtin(Builtin::Max, of) => {
                    let a = self.double(program, graph, &of[0]);
                    return most(a, self.double(program, graph, &of[1]));
                }
                Op::Call(function, arguments)
                    if let Some(value) = program.functions[*function].value() =>
                {
                    let work =
                        |engine: &mut Self, graph: &mut Graph| engine.double(program, graph, value);
                    let result = self.call_for(program, graph, arguments, work);
                    return result.unwrap_or_default();
                }
                _ => match self.eval_other(program, graph, op) {
                    Value::Double(d) => return d,
                    value => value,
                },
            }
        };
        self.refuse_arithmetic(&wrong);
        0.0
    }

    /// The checker lets only numbers get this far, and null. But a game can put
    /// anything into an attribute, and should be told what it was.
    #[cold]
    fn refuse_arithmetic(&mut self, value: &Value) {
        match value {
            Value::Null => self.fail("cannot do arithmetic with null"),
            value => self.fail(format!(
                "cannot do arithmetic with {value:?}, which is not of the type declared"
            )),
        }
    }

    #[inline(never)]
    fn arithmetic(&mut self, arithmetic: Arithmetic, a: Value, b: Value) -> Value {
        match (a, b) {
            (Value::Double(a), Value::Double(b)) => Value::Double(arithmetic.of(a, b)),
            (Value::Int(a), Value::Int(b)) => {
                let result = match arithmetic {
                    Arithmetic::Add => Some(a.wrapping_add(b)),
                    Arithmetic::Subtract => Some(a.wrapping_sub(b)),
                    Arithmetic::Multiply => Some(a.wrapping_mul(b)),
                    Arithmetic::Divide => a.checked_div(b),
                    Arithmetic::Remainder => a.checked_rem(b),
                };
                if result.is_none() {
                    self.fail("division by zero");
                }
                result.map_or(Value::Null, Value::Int)
            }
            (Value::Int(_) | Value::Double(_), wrong) | (wrong, _) => {
                self.refuse_arithmetic(&wrong);
                Value::Null
            }
        }
    }

    #[inline(never)]
    fn eval_other(&mut self, program: &Program, graph: &mut Graph, op: &Op) -> Value {
        match op {
            Op::Const(value) => value.clone(),
            Op::Slot(slot) => self.get(*slot).clone(),
            Op::Global(number) => graph.global(*number as usize).clone(),
            Op::NodeAttribute(of, slot) => {
                let of = match &**of {
                    Op::Slot(slot) => self.get(*slot).clone(),
                    of => self.eval(program, graph, of),
                };
                if let Value::Node(node) = of
                    && let Some(values) = graph.last_node_values(node)
                    && let Some(value) = values.get(*slot as usize)
                {
                    return value.clone();
                }
                self.fail(
                    "cannot read an attribute of a node that is null, deleted or of another class by now",
                );
                Value::Null
            }
            Op::EdgeAttribute(of, slot) => {
                if let Value::Edge(edge) = self.eval(program, graph, of)
                    && let Some(values) = graph.last_edge_values(edge)
                    && let Some(value) = values.get(*slot as usize)
                {
                    return value.clone();
                }
                self.fail(
                    "cannot read an attribute of an edge that is null, deleted or of another class by now",
                );
                Value::Null
            }
            Op::ObjectAttribute(of, slot) => {
                if let Value::Object(object) = self.eval(program, graph, of) {
                    return graph.object_value(object, *slot as usize).clone();
                }
                self.fail("cannot read an attribute of null");
                Value::Null
            }
            Op::Index(of, index) => {
                let index = self.eval(program, graph, index);
                // Avoid copying a whole array to read one item.
                let of = match &**of {
                    Op::Slot(slot) => self.get(*slot).clone(),
                    of => self.eval(program, graph, of),
                };
                if let (Value::Array(items), Value::Int(index)) = (&of, index)
                    && let Some(item) = items.get(index as usize)
                {
                    return item.clone();
                }
                self.fail("there is nothing at that place in the array");
                Value::Null
            }
            Op::Array(items) => Value::Array(Arc::new(self.all(program, graph, items))),
            Op::New(class, values) => {
                let object = graph.add_object(*class);
                for (slot, value) in values {
                    let value = self.eval(program, graph, value);
                    *graph.object_value_mut(object, *slot as usize) = value;
                }
                object.into()
            }
            Op::CopyGraph(None) => {
                let copy = graph.snapshot();
                graph.add_graph(copy).into()
            }
            Op::CopyGraph(Some(of)) => {
                if let Value::Graph(id) = self.eval(program, graph, of)
                    && let Some(shared) = graph.graphs.get(id.0).clone()
                {
                    return graph.add_shared_graph(shared).into();
                }
                self.fail("there is no graph to copy");
                Value::Null
            }
            Op::ToDouble(value) => match self.eval(program, graph, value) {
                Value::Int(i) | Value::Enum(_, i) => Value::Double(i.into()),
                value => value,
            },
            Op::ToInt(value) => match self.eval(program, graph, value) {
                Value::Double(d) => Value::Int(d as i32),
                Value::Enum(_, i) => Value::Int(i),
                value => value,
            },
            Op::ToText(value) => {
                let value = self.eval(program, graph, value);
                match value {
                    Value::String(_) => value,
                    value => describe(program, graph, &value).as_str().into(),
                }
            }
            Op::Not(_) | Op::And(..) | Op::Or(..) | Op::CompareDoubles(..) | Op::Flat(_) => {
                Value::Boolean(self.truth(program, graph, op))
            }
            Op::Ready(ready) => match ready.piece {
                Piece::Worth(worth) => match worth(graph, &self.values[self.base..]) {
                    Some(value) if !program.twin => value,
                    value => {
                        let long = self.eval(program, graph, &ready.long);
                        self.compare(&ready.rule, value, &long);
                        long
                    }
                },
                _ => Value::Boolean(self.truth(program, graph, op)),
            },
            Op::DoubleArithmetic(..) => Value::Double(self.double(program, graph, op)),
            Op::Negate(value) => match self.eval(program, graph, value) {
                Value::Int(i) => Value::Int(i.wrapping_neg()),
                Value::Double(d) => Value::Double(-d),
                value => value,
            },
            Op::Choose(condition, yes, no) => {
                let chosen = if self.truth(program, graph, condition) {
                    yes
                } else {
                    no
                };
                self.eval(program, graph, chosen)
            }
            Op::Equal(a, b) => {
                Value::Boolean(self.eval(program, graph, a) == self.eval(program, graph, b))
            }
            Op::NotEqual(a, b) => {
                Value::Boolean(self.eval(program, graph, a) != self.eval(program, graph, b))
            }
            Op::Compare(compare, a, b) => {
                let (a, b) = (self.eval(program, graph, a), self.eval(program, graph, b));
                let order = match (&a, &b) {
                    (Value::Int(a), Value::Int(b)) => Some(a.cmp(b)),
                    (Value::Double(a), Value::Double(b)) => a.partial_cmp(b),
                    _ => None,
                };
                Value::Boolean(order.is_some_and(|order| match compare {
                    Compare::Less => order.is_lt(),
                    Compare::LessEqual => order.is_le(),
                    Compare::Greater => order.is_gt(),
                    Compare::GreaterEqual => order.is_ge(),
                }))
            }
            Op::Derives(compare, kind, a, b) => {
                let (a, b) = (self.eval(program, graph, a), self.eval(program, graph, b));
                let (a, b) = match (a, b) {
                    (Value::NodeType(a), Value::NodeType(b))
                    | (Value::EdgeType(a), Value::EdgeType(b)) => (a, b),
                    _ => return Value::Boolean(false),
                };
                let classes = match kind {
                    Kind::Node => &program.model.nodes,
                    Kind::Edge => &program.model.edges,
                };
                Value::Boolean(match compare {
                    Compare::Less => a != b && classes.is_a(a, b),
                    Compare::LessEqual => classes.is_a(a, b),
                    Compare::Greater => a != b && classes.is_a(b, a),
                    Compare::GreaterEqual => classes.is_a(b, a),
                })
            }
            Op::Arithmetic(arithmetic, a, b) => {
                let (a, b) = (self.eval(program, graph, a), self.eval(program, graph, b));
                self.arithmetic(*arithmetic, a, b)
            }
            Op::Concatenate(a, b) => {
                let (a, b) = (self.eval(program, graph, a), self.eval(program, graph, b));
                let mut text = String::new();
                for part in [&a, &b] {
                    if let Value::String(part) = part {
                        text.push_str(part);
                    }
                }
                Value::String(Arc::new(text))
            }
            Op::In(item, items) => {
                let item = self.eval(program, graph, item);
                let items = self.eval(program, graph, items);
                Value::Boolean(matches!(items, Value::Array(items) if items.contains(&item)))
            }
            Op::TypeOf(value) => match self.eval(program, graph, value) {
                Value::Node(node) => Value::NodeType(graph.nodes.get(node.index).class),
                Value::Edge(edge) => Value::EdgeType(graph.edges.get(edge.index).class),
                _ => {
                    self.fail("null has no class");
                    Value::Null
                }
            },
            Op::Call(function, arguments)
                if let Some(value) = program.functions[*function].value() =>
            {
                let work =
                    |engine: &mut Self, graph: &mut Graph| engine.eval(program, graph, value);
                let result = self.call_for(program, graph, arguments, work);
                result.unwrap_or_default()
            }
            Op::Call(function, arguments) => {
                self.call(program, graph, &program.functions[*function], arguments);
                self.returned.pop().unwrap_or_default()
            }
            Op::Builtin(builtin, arguments) => self.builtin(program, graph, *builtin, arguments),
        }
    }

    fn builtin(
        &mut self,
        program: &Program,
        graph: &mut Graph,
        builtin: Builtin,
        arguments: &[Op],
    ) -> Value {
        let double = match builtin {
            Builtin::Random => return Value::Double(unit(graph.next_random())),
            Builtin::Floor => Some(f64::floor as fn(f64) -> f64),
            Builtin::Ceil => Some(f64::ceil as _),
            Builtin::Round => Some(f64::round_ties_even as _),
            Builtin::Sqrt => Some(f64::sqrt as _),
            Builtin::Sin => Some(libm::sin as _),
            Builtin::Cos => Some(libm::cos as _),
            Builtin::Tan => Some(libm::tan as _),
            Builtin::Arctan => Some(libm::atan as _),
            Builtin::Log => Some(libm::log as _),
            Builtin::Sign => Some(sign as _),
            _ => None,
        };
        if let Some(function) = double {
            return Value::Double(function(self.number(program, graph, &arguments[0])));
        }
        if builtin == Builtin::Pow {
            let base = self.number(program, graph, &arguments[0]);
            return Value::Double(libm::pow(base, self.number(program, graph, &arguments[1])));
        }
        let mut values: [Value; 4] = Default::default();
        for (value, op) in values.iter_mut().zip(arguments) {
            *value = self.eval(program, graph, op);
        }
        match (builtin, &values[..arguments.len()]) {
            (Builtin::RandomBelow, &[Value::Int(limit)]) if limit > 0 => {
                Value::Int((graph.next_random() % limit as u64) as i32)
            }
            (Builtin::Min, &[Value::Int(a), Value::Int(b)]) => Value::Int(a.min(b)),
            (Builtin::Max, &[Value::Int(a), Value::Int(b)]) => Value::Int(a.max(b)),
            (Builtin::Min, &[Value::Double(a), Value::Double(b)]) => Value::Double(least(a, b)),
            (Builtin::Max, &[Value::Double(a), Value::Double(b)]) => Value::Double(most(a, b)),
            (Builtin::Abs, &[Value::Int(a)]) => Value::Int(a.wrapping_abs()),
            (Builtin::Abs, &[Value::Double(a)]) => Value::Double(a.abs()),
            (Builtin::Size, [Value::Array(items)]) => Value::Int(items.len() as i32),
            (Builtin::Size, [Value::String(text)]) => Value::Int(text.chars().count() as i32),
            (Builtin::Size, [Value::Null]) => Value::Int(0),
            (Builtin::Empty, [Value::Array(items)]) => Value::Boolean(items.is_empty()),
            (Builtin::Peek, [Value::Array(items)]) if !items.is_empty() => {
                items[items.len() - 1].clone()
            }
            (Builtin::IndexOf, [Value::Array(items), item]) => Value::Int(
                items
                    .iter()
                    .position(|i| i == item)
                    .map_or(-1, |i| i as i32),
            ),
            (Builtin::Source, &[Value::Edge(edge)]) if graph.has_edge(edge) => {
                graph.source(edge).into()
            }
            (Builtin::Target, &[Value::Edge(edge)]) if graph.has_edge(edge) => {
                graph.target(edge).into()
            }
            (Builtin::Opposite, &[Value::Edge(edge), Value::Node(node)])
                if graph.has_edge(edge) =>
            {
                let (source, target) = (graph.source(edge), graph.target(edge));
                if source == node { target } else { source }.into()
            }
            (Builtin::AllNodes, &[Value::NodeType(class)]) => {
                Value::Array(Arc::new(graph.nodes_of(class).map(Value::Node).collect()))
            }
            (Builtin::AllEdges, &[Value::EdgeType(class)]) => {
                Value::Array(Arc::new(graph.edges_of(class).map(Value::Edge).collect()))
            }
            (
                Builtin::Count(way),
                &[
                    Value::Node(node),
                    Value::EdgeType(edge),
                    Value::NodeType(other),
                ],
            ) if graph.has_node(node) => {
                let mut count = 0;
                around(program, graph, node, way, edge, other, |_, _| count += 1);
                Value::Int(count)
            }
            (
                Builtin::Edges(way),
                &[
                    Value::Node(node),
                    Value::EdgeType(edge),
                    Value::NodeType(other),
                ],
            ) if graph.has_node(node) => {
                let mut edges = Vec::new();
                around(program, graph, node, way, edge, other, |e, _| {
                    edges.push(graph.edge_id(e).into())
                });
                Value::Array(Arc::new(edges))
            }
            (
                Builtin::Adjacent(way),
                &[
                    Value::Node(node),
                    Value::EdgeType(edge),
                    Value::NodeType(other),
                ],
            ) if graph.has_node(node) => {
                let mut nodes: Vec<Value> = Vec::new();
                around(program, graph, node, way, edge, other, |_, n| {
                    let node = graph.node_id(n).into();
                    if !nodes.contains(&node) {
                        nodes.push(node);
                    }
                });
                Value::Array(Arc::new(nodes))
            }
            (
                Builtin::Reachable(way),
                &[
                    Value::Node(from),
                    Value::Node(to),
                    Value::EdgeType(edge),
                    Value::NodeType(other),
                ],
            ) if graph.has_node(from) && graph.has_node(to) => {
                let mut seen = std::mem::take(&mut self.seen);
                seen.clear();
                seen.resize(graph.nodes.len() as usize, false);
                let mut waiting = vec![from.index];
                let mut found = false;
                while let Some(index) = waiting.pop()
                    && !found
                {
                    around(
                        program,
                        graph,
                        graph.node_id(index),
                        way,
                        edge,
                        other,
                        |_, n| {
                            found |= n == to.index;
                            if !std::mem::replace(&mut seen[n as usize], true) {
                                waiting.push(n);
                            }
                        },
                    );
                }
                self.seen = seen;
                Value::Boolean(found)
            }
            _ => {
                self.fail(format!(
                    "cannot work out {builtin:?}: something is null, deleted or out of range"
                ));
                Value::Null
            }
        }
    }
}

/// A random number from 0 up to but not including 1.
fn unit(random: u64) -> f64 {
    (random >> 11) as f64 / (1u64 << 53) as f64
}

/// Calls `found` with each edge at a node, and the node beyond.
fn around(
    program: &Program,
    graph: &Graph,
    node: NodeId,
    way: Way,
    edge: TypeId,
    other: TypeId,
    mut found: impl FnMut(u32, u32),
) {
    let ends: &[usize] = match way {
        Way::Out => &[0],
        Way::In => &[1],
        Way::Both => &[0, 1],
    };
    let model = &program.model;
    for (pass, &end) in ends.iter().enumerate() {
        let mut next = graph.nodes.get(node.index).first[end];
        while next != NONE {
            let index = next;
            let slot = graph.edges.get(index);
            next = slot.next[end];
            let beyond = slot.ends[1 - end];
            let one_way =
                way != Way::Both && model.edges[slot.class].direction != crate::Direction::Directed;
            let repeated = pass == 1 && slot.ends[0] == slot.ends[1];
            if !one_way
                && !repeated
                && model.edges.is_a(slot.class, edge)
                && model.nodes.is_a(graph.nodes.get(beyond).class, other)
            {
                found(index, beyond);
            }
        }
    }
}

/// Moves all of a node's edges to another, and deletes it.
fn absorb(graph: &mut Graph, into: NodeId, other: NodeId) {
    for end in [0, 1] {
        loop {
            let index = graph.nodes.get(other.index).first[end];
            if index == NONE {
                break;
            }
            let edge = graph.edge_id(index);
            match end {
                0 => graph.set_source(edge, into),
                _ => graph.set_target(edge, into),
            }
        }
    }
    graph.delete_node(other);
}

fn describe(program: &Program, graph: &Graph, value: &Value) -> String {
    let model = &program.model;
    match value {
        Value::Null => String::new(),
        // As GrGen writes them.
        Value::Boolean(b) => if *b { "True" } else { "False" }.into(),
        Value::Int(i) => i.to_string(),
        // To 15 digits, also like GrGen.
        Value::Double(d) => {
            let rounded = format!("{d:.14e}").parse().unwrap_or(*d);
            f64::to_string(&rounded)
        }
        Value::String(text) => text.to_string(),
        Value::Enum(id, number) => {
            let found = model.enums[usize::from(*id)]
                .items
                .iter()
                .find(|(_, n)| n == number);
            found.map_or_else(|| number.to_string(), |(name, _)| name.clone())
        }
        Value::Node(node) => format!(
            "{}:{}",
            node.index,
            model.nodes[graph.nodes.get(node.index).class].name
        ),
        Value::Edge(edge) => format!(
            "{}:{}",
            edge.index,
            model.edges[graph.edges.get(edge.index).class].name
        ),
        Value::Object(object) => format!(
            "{}:{}",
            object.0,
            model.objects[graph.object_class(*object)].name
        ),
        Value::Graph(id) => format!("{}:graph", id.0),
        Value::NodeType(class) => model.nodes[*class].name.clone(),
        Value::EdgeType(class) => model.edges[*class].name.clone(),
        Value::Array(items) => {
            let items: Vec<String> = items
                .iter()
                .map(|item| describe(program, graph, item))
                .collect();
            format!("[{}]", items.join(","))
        }
    }
}
