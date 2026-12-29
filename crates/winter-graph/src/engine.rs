//! Finds matches and applies rules.

use std::{collections::HashMap, fmt, ops::Range, sync::Arc};

use crate::{
    EdgeId, Graph, GraphId, NodeId, Program, Value,
    code::{Kind, Later, Op, Part, Pattern, Rule, Slot},
    graph::NONE,
    plan::{Bind, Candidate, Plan, Step},
    stack,
    syntax::ast::Apply,
};

/// Something a rule tried to do that makes no sense, such as reading an
/// attribute of null.
#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeError(pub String);

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for RuntimeError {}

/// One use of a rule: what it was, what it matched, nested patterns included, and
/// what it made. Following these back from an element says why it exists.
#[derive(Clone, Debug)]
pub struct Firing {
    pub rule: Arc<str>,
    pub matched: Vec<Value>,
    pub made: Vec<Value>,
    /// The graphs it ran in, by `in`, from the one the engine was given:
    /// empty there, `[g]` inside `g`, `[g, h]` inside `h` inside `g`.
    pub inside: Arc<[GraphId]>,
}

/// What a trace is made of, in the order it happened.
#[derive(Clone, Debug)]
pub enum Event {
    /// A rule was applied by a sequence, or from Rust. Comes after everything
    /// it caused, which is at `events` in the same trace. Also there when
    /// nothing matched or nothing changed.
    Step {
        rule: Arc<str>,
        arguments: Vec<Value>,
        how: Apply,
        /// To how many matches; for `?R` and `[?R]`, how many were found.
        count: usize,
        inside: Arc<[GraphId]>,
        events: Range<usize>,
    },
    /// One match of a rule was rewritten.
    Fired(Firing),
    /// `in g { ... }` began, with a graph of the one worked in so far.
    Entered(GraphId),
    /// The last `Entered` ended.
    Left,
}

/// Called after each step, with the graph the step was in.
pub type OnStep = Box<dyn FnMut(&Event, &Graph) + Send>;

/// Runs a program on graphs.
pub struct Engine {
    pub(crate) program: Arc<Program>,
    /// The variables of everything in progress, one frame after another.
    pub(crate) values: Vec<Value>,
    /// Where the current frame starts.
    pub(crate) base: usize,
    /// For each node and edge, the last search that used it. Two parts of a
    /// pattern may not match the same thing.
    stamps: [Vec<u32>; 2],
    scope: u32,
    last_scope: u32,
    trail: Vec<(Kind, u32, u32)>,
    /// Set once enough matches are found, to the frame whose searches should
    /// remember where they stopped.
    resume: Option<usize>,
    parts: Vec<(u16, Vec<Arc<Found>>)>,
    rule_plans: Vec<Planned>,
    subpattern_plans: Vec<Planned>,
    pub(crate) seen: Vec<bool>,
    /// What the function called last returned.
    pub(crate) returned: Vec<Value>,
    /// Memory for the next matches.
    spare: Vec<Value>,
    pub(crate) error: Option<String>,
    /// What rules have emitted, until it is taken.
    pub output: String,
    pub(crate) history: Option<Vec<Firing>>,
    trace: Option<Vec<Event>>,
    on_step: Option<OnStep>,
    /// Which graphs `in` has gone into, kept only while watching.
    inside: Arc<[GraphId]>,
    pub(crate) made: Vec<Value>,
}

/// Matches of nested patterns: what belongs to each site.
pub(crate) type Parts = Vec<(u16, Vec<Arc<Found>>)>;

/// What came of applying a rule.
#[derive(Default)]
pub(crate) struct Applied {
    /// To how many matches.
    pub count: usize,
    /// What it returned for the first, then for the second, and so on.
    pub returned: Vec<Value>,
}

/// A match of a subpattern, or one repetition of an iterated pattern.
#[derive(Debug)]
pub(crate) struct Found {
    pub values: Vec<Value>,
    pub parts: Parts,
}

static NO_PARTS: Parts = Vec::new();

/// All the matches of a rule, packed together. There are no parts for rules
/// without nested patterns.
#[derive(Default)]
pub(crate) struct Matches {
    pub count: usize,
    pub values: Vec<Value>,
    pub parts: Vec<Parts>,
}

/// A match seen from outside, by the names in the rule.
#[derive(Clone, Debug)]
pub struct Match {
    names: Arc<HashMap<Arc<str>, Slot>>,
    values: Vec<Value>,
}

impl Matches {
    /// The variables of each match, of which there may be none at all.
    pub fn frames(&self) -> impl Iterator<Item = &[Value]> {
        let frame = self.values.len().checked_div(self.count).unwrap_or(0);
        (0..self.count).map(move |i| &self.values[i * frame..(i + 1) * frame])
    }
}

impl Match {
    /// # Panics
    /// If the rule has nothing with this name.
    pub fn get(&self, name: &str) -> &Value {
        let slot = self
            .names
            .get(name)
            .unwrap_or_else(|| panic!("the rule matches nothing called '{name}'"));
        &self.values[*slot as usize]
    }
}

/// The plan for a rule, once there is one.
#[derive(Clone, Default)]
struct Planned {
    plan: Option<Arc<Plan>>,
    uses: u32,
}

impl Planned {
    fn get(&mut self, rule: &Rule, graph: &Graph) -> Arc<Plan> {
        self.uses += 1;
        // Seeing whether a plan still suits the graph takes longer than many
        // searches do.
        let is_due = self.uses.is_power_of_two() || self.uses.is_multiple_of(32);
        match &self.plan {
            Some(plan) if !is_due || plan.still_suits(graph) => plan.clone(),
            _ => {
                let given = 0..rule.parameters.len() as Slot;
                let plan = Arc::new(Plan::new(&rule.pattern, given, graph));
                self.plan = Some(plan.clone());
                plan
            }
        }
    }
}

type Continue<'a> = &'a mut dyn FnMut(&mut Engine, &mut Graph) -> bool;

impl Engine {
    pub fn new(program: Arc<Program>) -> Self {
        Self {
            values: Vec::new(),
            base: 0,
            stamps: [Vec::new(), Vec::new()],
            scope: 0,
            last_scope: 0,
            trail: Vec::new(),
            resume: None,
            parts: Vec::new(),
            rule_plans: vec![Planned::default(); program.rules.len()],
            subpattern_plans: vec![Planned::default(); program.subpatterns.len()],
            seen: Vec::new(),
            returned: Vec::new(),
            spare: Vec::new(),
            error: None,
            output: String::new(),
            history: None,
            trace: None,
            on_step: None,
            inside: Arc::from([]),
            made: Vec::new(),
            program,
        }
    }

    /// Starts or stops keeping a record of every rule applied.
    pub fn record(&mut self, on: bool) {
        self.history = on.then(Vec::new);
    }

    /// The record since it was started or last taken.
    pub fn take_history(&mut self) -> Vec<Firing> {
        self.history
            .as_mut()
            .map(std::mem::take)
            .unwrap_or_default()
    }

    /// Starts or stops keeping a trace: a [`Event::Step`] for every rule
    /// applied, with the firings, and `in`s, it was made of.
    pub fn trace(&mut self, on: bool) {
        self.trace = on.then(Vec::new);
    }

    /// The trace since it was started or last taken. The ranges in its steps
    /// are places in this list.
    pub fn take_trace(&mut self) -> Vec<Event> {
        self.trace.as_mut().map(std::mem::take).unwrap_or_default()
    }

    /// Something to call after each step, whether or not a trace is kept; a
    /// good moment to take a snapshot of the graph. None to stop.
    pub fn on_step(&mut self, call: Option<OnStep>) {
        self.on_step = call;
    }

    /// Works inside a graph of this one as `in` does, and as
    /// [`Graph::within`], but tells the trace.
    pub fn within<R>(
        &mut self,
        graph: &mut Graph,
        id: GraphId,
        work: impl FnOnce(&mut Self, &mut Graph) -> R,
    ) -> Option<R> {
        graph.within(id, |inner| {
            let outer = self.enter(id);
            let result = work(self, inner);
            self.leave(outer);
            result
        })
    }

    /// Whether firings are wanted.
    #[inline]
    pub(crate) fn recording(&self) -> bool {
        self.history.is_some() || self.trace.is_some()
    }

    /// Whether steps are wanted.
    #[inline]
    pub(crate) fn stepping(&self) -> bool {
        self.trace.is_some() || self.on_step.is_some()
    }

    /// Where the next event will go.
    #[inline]
    pub(crate) fn traced(&self) -> usize {
        self.trace.as_ref().map_or(0, Vec::len)
    }

    fn keep_firing(&mut self, firing: Firing) {
        match (&mut self.history, &mut self.trace) {
            (Some(history), Some(trace)) => {
                history.push(firing.clone());
                trace.push(Event::Fired(firing));
            }
            (Some(history), None) => history.push(firing),
            (None, Some(trace)) => trace.push(Event::Fired(firing)),
            (None, None) => {}
        }
    }

    /// Adds a step that began when the trace was `start` long.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn stepped(
        &mut self,
        program: &Program,
        graph: &Graph,
        rule: usize,
        arguments: &[Value],
        how: Apply,
        count: usize,
        start: usize,
    ) {
        if !self.stepping() {
            return;
        }
        let step = Event::Step {
            rule: program.rules[rule].name.clone(),
            arguments: arguments.to_vec(),
            how,
            count,
            inside: self.inside.clone(),
            events: start..self.traced(),
        };
        if let Some(mut call) = self.on_step.take() {
            call(&step, graph);
            self.on_step = Some(call);
        }
        if let Some(trace) = &mut self.trace {
            trace.push(step);
        }
    }

    /// Goes into a graph, if anyone is watching. Gives what to `leave` with.
    pub(crate) fn enter(&mut self, id: GraphId) -> Option<Arc<[GraphId]>> {
        if !self.recording() && !self.stepping() {
            return None;
        }
        let deeper: Arc<[GraphId]> = self.inside.iter().copied().chain([id]).collect();
        if let Some(trace) = &mut self.trace {
            trace.push(Event::Entered(id));
        }
        Some(std::mem::replace(&mut self.inside, deeper))
    }

    pub(crate) fn leave(&mut self, outer: Option<Arc<[GraphId]>>) {
        let Some(outer) = outer else { return };
        self.inside = outer;
        if let Some(trace) = &mut self.trace {
            trace.push(Event::Left);
        }
    }

    /// Applies a rule to the first match found, and returns what it returns.
    /// None if nothing matched.
    pub fn apply(
        &mut self,
        graph: &mut Graph,
        rule: &str,
        arguments: &[Value],
    ) -> Result<Option<Vec<Value>>, RuntimeError> {
        self.outside(rule, arguments, |engine, program, number| {
            let start = engine.traced();
            let applied = engine.apply_rule(program, graph, number, arguments, 1);
            engine.stepped(
                program,
                graph,
                number,
                arguments,
                Apply::First,
                applied.count,
                start,
            );
            (applied.count > 0).then_some(applied.returned)
        })
    }

    /// Applies a rule to every match, found before anything changes. Returns
    /// how many there were.
    pub fn apply_all(
        &mut self,
        graph: &mut Graph,
        rule: &str,
        arguments: &[Value],
    ) -> Result<usize, RuntimeError> {
        self.outside(rule, arguments, |engine, program, number| {
            let start = engine.traced();
            let applied = engine.apply_rule(program, graph, number, arguments, usize::MAX);
            engine.stepped(
                program,
                graph,
                number,
                arguments,
                Apply::All,
                applied.count,
                start,
            );
            applied.count
        })
    }

    /// Finds every match of a rule without applying it.
    pub fn find(
        &mut self,
        graph: &mut Graph,
        rule: &str,
        arguments: &[Value],
    ) -> Result<Vec<Match>, RuntimeError> {
        self.outside(rule, arguments, |engine, program, number| {
            let rule = &program.rules[number];
            let found = engine.matches(program, graph, number, arguments, usize::MAX);
            let names = Arc::new(rule.names.clone());
            found
                .frames()
                .map(|values| Match {
                    names: names.clone(),
                    values: values.to_vec(),
                })
                .collect()
        })
    }

    fn outside<T>(
        &mut self,
        rule: &str,
        arguments: &[Value],
        work: impl FnOnce(&mut Self, &Program, usize) -> T,
    ) -> Result<T, RuntimeError> {
        let program = self.program.clone();
        let number = *program
            .rule_names
            .get(rule)
            .ok_or_else(|| RuntimeError(format!("there is no rule '{rule}'")))?;
        let wanted = program.rules[number].parameters.len();
        if arguments.len() != wanted {
            return Err(RuntimeError(format!(
                "{rule} takes {wanted} arguments, not {}",
                arguments.len()
            )));
        }
        let result = work(self, &program, number);
        match self.error.take() {
            None => Ok(result),
            Some(problem) => Err(RuntimeError(format!("in {rule}: {problem}"))),
        }
    }

    pub(crate) fn fail(&mut self, problem: impl Into<String>) {
        if self.error.is_none() {
            self.error = Some(problem.into());
        }
    }

    /// Whether there is room on the stack to go deeper. If not, that is an error.
    pub(crate) fn can_go_deeper(&mut self) -> bool {
        let can = !stack::is_low();
        if !can {
            self.fail("this goes too deep, and may be calling itself without end");
        }
        can
    }

    // Frames

    #[inline]
    pub(crate) fn get(&self, slot: Slot) -> &Value {
        &self.values[self.base + slot as usize]
    }

    #[inline]
    pub(crate) fn set(&mut self, slot: Slot, value: Value) {
        self.values[self.base + slot as usize] = value;
    }

    /// Runs something with a new frame, which is then dropped.
    pub(crate) fn with_frame<T>(
        &mut self,
        size: usize,
        start: &[Value],
        work: impl FnOnce(&mut Self) -> T,
    ) -> T {
        let (outer, base) = (self.base, self.values.len());
        self.values.extend_from_slice(start);
        self.values.resize(base + size, Value::Null);
        self.base = base;
        let result = work(self);
        self.values.truncate(base);
        self.base = outer;
        result
    }

    #[inline]
    fn index(&self, slot: Slot) -> u32 {
        match self.get(slot) {
            Value::Node(node) => node.index,
            Value::Edge(edge) => edge.index,
            _ => NONE,
        }
    }

    // Matching

    /// Whether a value can be passed to a parameter. Anything but an element
    /// always can, as the checker has made sure of it.
    fn accepts(rule: &Rule, graph: &Graph, arguments: &[Value]) -> bool {
        rule.parameters
            .iter()
            .zip(arguments)
            .all(|(parameter, value)| match (&parameter.accepts, value) {
                (Some((Kind::Node, set)), Value::Node(node)) => {
                    graph.has_node(*node) && set.has(graph.nodes.get(node.index).class)
                }
                (Some((Kind::Edge, set)), Value::Edge(edge)) => {
                    graph.has_edge(*edge) && set.has(graph.edges.get(edge.index).class)
                }
                (Some(_), _) => false,
                (None, _) => true,
            })
    }

    pub(crate) fn matches(
        &mut self,
        program: &Program,
        graph: &mut Graph,
        number: usize,
        arguments: &[Value],
        limit: usize,
    ) -> Matches {
        let rule = &program.rules[number];
        let mut matches = Matches::default();
        if self.error.is_some() || !Self::accepts(rule, graph, arguments) {
            return matches;
        }
        // Most rules of a large game are about something that is not there now.
        let mut needs = rule.pattern.elements.iter();
        if rule.pattern.is_quiet && needs.any(|e| graph.has_none(e.kind, &e.classes)) {
            return matches;
        }
        matches.values = std::mem::take(&mut self.spare);
        for (stamps, needed) in self
            .stamps
            .iter_mut()
            .zip([graph.nodes.len(), graph.edges.len()])
        {
            stamps.resize(stamps.len().max(needed as usize), 0);
        }
        let plan = self.rule_plans[number].get(rule, graph);
        let has_parts = !rule.pattern.parts.is_empty();
        let outer_scope = self.enter_scope();
        let (trail, parts) = (self.trail.len(), self.parts.len());
        self.with_frame(rule.frame, arguments, |engine| {
            let distinct = arguments.iter().enumerate().all(|(slot, argument)| {
                let hom = rule
                    .pattern
                    .given_may_equal
                    .iter()
                    .filter(|(s, _)| *s as usize == slot);
                let may_equal: Vec<Slot> = hom.map(|(_, other)| *other).collect();
                match argument {
                    Value::Node(node) => engine.lock(Kind::Node, node.index, &may_equal),
                    Value::Edge(edge) => engine.lock(Kind::Edge, edge.index, &may_equal),
                    _ => true,
                }
            });
            if distinct {
                let rarest = plan.rarest(graph);
                let mut done = |engine: &mut Self, _: &mut Graph| {
                    let base = engine.base;
                    matches
                        .values
                        .extend_from_slice(&engine.values[base..base + rule.frame]);
                    if has_parts {
                        matches.parts.push(engine.parts[parts..].to_vec());
                    }
                    matches.count += 1;
                    let enough = matches.count == limit;
                    if enough {
                        engine.resume = Some(base);
                    }
                    enough
                };
                let steps = &plan.steps;
                // If one is enough it may well be among the first, and then there is no need
                // to find out about all.
                let found = limit == 1
                    && rarest.is_some_and(|(least, _)| {
                        let mut first = 0..least;
                        let mut next = |graph: &Graph| plan.nth(graph, first.next()?);
                        engine.run_from(program, graph, steps, &mut next, &mut done)
                    });
                if !found {
                    match rarest.and_then(|(_, rare)| plan.candidates(graph, rare)) {
                        None => engine.run(program, graph, steps, &mut done),
                        Some(these) => {
                            let mut these = these.into_iter();
                            let mut next = |_: &Graph| these.next();
                            engine.run_from(program, graph, steps, &mut next, &mut done)
                        }
                    };
                }
                engine.resume = None;
            }
        });
        self.unlock_to(trail);
        self.scope = outer_scope;
        matches
    }

    /// Begins a search in which nothing has been used yet.
    fn enter_scope(&mut self) -> u32 {
        if self.last_scope == u32::MAX {
            self.stamps.iter_mut().for_each(|stamps| stamps.fill(0));
            self.last_scope = 0;
        }
        self.last_scope += 1;
        std::mem::replace(&mut self.scope, self.last_scope)
    }

    /// Marks an element as used, unless it already is by something it may not
    /// be the same as.
    #[inline]
    fn lock(&mut self, kind: Kind, index: u32, may_equal: &[Slot]) -> bool {
        let old = self.stamps[kind as usize][index as usize];
        if old == self.scope && !may_equal.iter().any(|&slot| self.index(slot) == index) {
            return false;
        }
        self.stamps[kind as usize][index as usize] = self.scope;
        self.trail.push((kind, index, old));
        true
    }

    #[inline]
    fn unlock_to(&mut self, length: usize) {
        while self.trail.len() > length {
            let (kind, index, old) = self.trail.pop().expect("checked above");
            self.stamps[kind as usize][index as usize] = old;
        }
    }

    /// Tries to make a node of a match be this one.
    #[inline]
    fn bind_node(&mut self, graph: &Graph, bind: &Bind, index: u32) -> bool {
        if bind.known {
            return self.index(bind.slot) == index;
        }
        let slot = graph.nodes.get(index);
        if !bind.accepts.has(slot.class) || !self.lock(Kind::Node, index, &bind.may_equal) {
            return false;
        }
        self.set(
            bind.slot,
            Value::Node(NodeId {
                index,
                generation: slot.generation,
            }),
        );
        true
    }

    /// Goes through every way of completing the steps, calling `done` for each,
    /// until it returns true.
    fn run(
        &mut self,
        program: &Program,
        graph: &mut Graph,
        steps: &[Step],
        done: Continue,
    ) -> bool {
        let Some((step, rest)) = steps.split_first() else {
            return done(self, graph);
        };
        let trail = self.trail.len();
        match step {
            Step::Lookup {
                kind,
                slot,
                classes,
                may_equal,
            } => {
                for class in classes {
                    for step in 0..graph.list(*kind, *class).len() {
                        let list = graph.list(*kind, *class);
                        let place = list.place(step);
                        let index = list.get(place);
                        if !self.lock(*kind, index, may_equal) {
                            continue;
                        }
                        self.set(
                            *slot,
                            match kind {
                                Kind::Node => graph.node_id(index).into(),
                                Kind::Edge => graph.edge_id(index).into(),
                            },
                        );
                        let stop = self.run(program, graph, rest, done);
                        self.unlock_to(trail);
                        if stop {
                            if self.resume == Some(self.base) {
                                graph.list_mut(*kind, *class).resume_after(place);
                            }
                            return true;
                        }
                    }
                }
                false
            }
            Step::Follow {
                from,
                ends,
                edge,
                to,
            } => {
                let near = self.index(*from);
                for (pass, &end) in ends.iter().enumerate() {
                    let mut next = graph.nodes.get(near).first[end];
                    while next != NONE {
                        let index = next;
                        let slot = *graph.edges.get(index);
                        next = slot.next[end];
                        // A loop is in both lists, but is only one edge.
                        if !edge.accepts.has(slot.class)
                            || pass == 1 && slot.ends[0] == slot.ends[1]
                        {
                            continue;
                        }
                        if !self.lock(Kind::Edge, index, &edge.may_equal) {
                            continue;
                        }
                        self.set(
                            edge.slot,
                            Value::Edge(EdgeId {
                                index,
                                generation: slot.generation,
                            }),
                        );
                        let fits = to
                            .as_ref()
                            .is_none_or(|to| self.bind_node(graph, to, slot.ends[1 - end]));
                        let stop = fits && self.run(program, graph, rest, done);
                        self.unlock_to(trail);
                        if stop {
                            if self.resume == Some(self.base) {
                                graph.resume_after(near, end, index);
                            }
                            return true;
                        }
                    }
                }
                false
            }
            Step::Beyond { edge, near, to } => {
                let ends = graph.edges.get(self.index(*edge)).ends;
                let far = if ends[0] == self.index(*near) {
                    ends[1]
                } else {
                    ends[0]
                };
                let stop = self.bind_node(graph, to, far) && self.run(program, graph, rest, done);
                self.unlock_to(trail);
                stop
            }
            Step::Ends {
                edge,
                either_way,
                nodes,
            } => {
                let ends = graph.edges.get(self.index(*edge)).ends;
                let ways = if *either_way && ends[0] != ends[1] && nodes.iter().any(Option::is_some)
                {
                    2
                } else {
                    1
                };
                for way in 0..ways {
                    let ends = if way == 0 { ends } else { [ends[1], ends[0]] };
                    let fits = nodes.iter().zip(ends).all(|(node, index)| {
                        node.as_ref()
                            .is_none_or(|node| self.bind_node(graph, node, index))
                    });
                    let stop = fits && self.run(program, graph, rest, done);
                    self.unlock_to(trail);
                    if stop {
                        return true;
                    }
                }
                false
            }
            Step::Check(check) => {
                self.truth(program, graph, check) && self.run(program, graph, rest, done)
            }
            _ => self.run_rest(program, graph, step, rest, done),
        }
    }

    /// As [`Self::run`] for a plan that begins with a `Lookup`, but only tries what
    /// it is given.
    fn run_from(
        &mut self,
        program: &Program,
        graph: &mut Graph,
        steps: &[Step],
        next: &mut dyn FnMut(&Graph) -> Option<Candidate>,
        done: Continue,
    ) -> bool {
        let Some((
            Step::Lookup {
                kind,
                slot,
                may_equal,
                ..
            },
            rest,
        )) = steps.split_first()
        else {
            unreachable!("only a lookup has candidates");
        };
        let trail = self.trail.len();
        while let Some(candidate) = next(graph) {
            let index = candidate.index;
            if !self.lock(*kind, index, may_equal) {
                continue;
            }
            self.set(
                *slot,
                match kind {
                    Kind::Node => graph.node_id(index).into(),
                    Kind::Edge => graph.edge_id(index).into(),
                },
            );
            let stop = self.run(program, graph, rest, done);
            self.unlock_to(trail);
            if stop {
                if self.resume == Some(self.base) {
                    let list = graph.list_mut(*kind, candidate.class);
                    list.resume_after(candidate.place);
                }
                return true;
            }
        }
        false
    }

    /// The less common steps, kept apart so that the others need less stack and
    /// run faster.
    #[inline(never)]
    fn run_rest(
        &mut self,
        program: &Program,
        graph: &mut Graph,
        step: &Step,
        rest: &[Step],
        done: Continue,
    ) -> bool {
        let trail = self.trail.len();
        match step {
            Step::Take { kind, bind, value } => {
                let value = self.eval(program, graph, value);
                let (alive, class, index) = match value {
                    Value::Node(n) if *kind == Kind::Node && graph.has_node(n) => {
                        (true, graph.nodes.get(n.index).class, n.index)
                    }
                    Value::Edge(e) if *kind == Kind::Edge && graph.has_edge(e) => {
                        (true, graph.edges.get(e.index).class, e.index)
                    }
                    _ => return false,
                };
                if !alive || !bind.accepts.has(class) || !self.lock(*kind, index, &bind.may_equal) {
                    return false;
                }
                self.set(bind.slot, value);
                let stop = self.run(program, graph, rest, done);
                self.unlock_to(trail);
                stop
            }
            Step::Cast {
                kind,
                slot,
                from,
                accepts,
            } => {
                let index = self.index(*from);
                let class = match kind {
                    Kind::Node => graph.nodes.get(index).class,
                    Kind::Edge => graph.edges.get(index).class,
                };
                if !accepts.has(class) {
                    return false;
                }
                self.set(*slot, self.get(*from).clone());
                self.run(program, graph, rest, done)
            }
            Step::Like { kind, slot, like } => {
                let (a, b) = (self.index(*slot), self.index(*like));
                let fits = match kind {
                    Kind::Node => program
                        .model
                        .nodes
                        .is_a(graph.nodes.get(a).class, graph.nodes.get(b).class),
                    Kind::Edge => program
                        .model
                        .edges
                        .is_a(graph.edges.get(a).class, graph.edges.get(b).class),
                };
                fits && self.run(program, graph, rest, done)
            }
            Step::Define(slot, value) => {
                let value = self.eval(program, graph, value);
                self.set(*slot, value);
                self.run(program, graph, rest, done)
            }
            Step::Absence {
                steps,
                mentioned,
                wanted,
                needs,
            } => {
                let mut needs = needs.iter();
                if needs.any(|(kind, classes)| graph.has_none(*kind, classes)) {
                    return !wanted && self.run(program, graph, rest, done);
                }
                let outer = self.enter_scope();
                for &(kind, slot) in mentioned {
                    // The same thing may be mentioned twice.
                    let index = self.index(slot);
                    if self.stamps[kind as usize][index as usize] != self.scope {
                        self.lock(kind, index, &[]);
                    }
                }
                let parts = self.parts.len();
                let found = self.run(program, graph, steps, &mut |_, _| true);
                self.parts.truncate(parts);
                self.unlock_to(trail);
                self.scope = outer;
                found == *wanted && self.run(program, graph, rest, done)
            }
            Step::Alternative { slot, cases } => cases.iter().enumerate().any(|(i, case)| {
                self.set(*slot, Value::Int(i as i32));
                let slot = *slot;
                self.run(program, graph, case, &mut |engine, graph| {
                    engine.set(slot, Value::Int(i as i32));
                    engine.run(program, graph, rest, done)
                })
            }),
            Step::Iterate {
                site,
                slots,
                least,
                most,
                steps,
            } => {
                let slots = slots.map(|slot| self.base + slot as usize);
                let mut all = Vec::new();
                while most.is_none_or(|most| (all.len() as u32) < most) {
                    let (start, parts) = (self.trail.len(), self.parts.len());
                    let mut found = None;
                    let mut used = Vec::new();
                    self.run(program, graph, steps, &mut |engine, _| {
                        let values = engine.values[slots[0]..slots[1]].to_vec();
                        found = Some(Arc::new(Found {
                            values,
                            parts: engine.parts[parts..].to_vec(),
                        }));
                        used = engine.trail[start..].to_vec();
                        true
                    });
                    let Some(found) = found else {
                        break;
                    };
                    all.push(found);
                    // Later repetitions must not use the same things.
                    for &(kind, index, _) in &used {
                        let old = std::mem::replace(
                            &mut self.stamps[kind as usize][index as usize],
                            self.scope,
                        );
                        self.trail.push((kind, index, old));
                    }
                    if used.is_empty() {
                        break;
                    }
                }
                let stop = all.len() as u32 >= *least && {
                    self.parts.push((*site, all));
                    let stop = self.run(program, graph, rest, done);
                    self.parts.pop();
                    stop
                };
                self.unlock_to(trail);
                stop
            }
            Step::Use {
                site,
                subpattern,
                arguments,
            } => {
                if !self.can_go_deeper() {
                    // No other way of matching is worth trying.
                    return true;
                }
                let rule = &program.subpatterns[*subpattern];
                let arguments: Vec<Value> = arguments
                    .iter()
                    .map(|a| self.eval(program, graph, a))
                    .collect();
                if !Self::accepts(rule, graph, &arguments) {
                    return false;
                }
                let plan = self.subpattern_plans[*subpattern].get(rule, graph);
                for argument in &arguments {
                    let (kind, index) = match argument {
                        Value::Node(node) => (Kind::Node, node.index),
                        Value::Edge(edge) => (Kind::Edge, edge.index),
                        _ => continue,
                    };
                    if self.stamps[kind as usize][index as usize] != self.scope {
                        self.lock(kind, index, &[]);
                    }
                }
                let caller = self.base;
                let parts = self.parts.len();
                let stop = self.with_frame(rule.frame, &arguments, |engine| {
                    let base = engine.base;
                    engine.run(program, graph, &plan.steps, &mut |engine, graph| {
                        let inner = engine.parts.split_off(parts);
                        let values = engine.values[base..base + rule.frame].to_vec();
                        let found = Arc::new(Found {
                            values,
                            parts: inner.clone(),
                        });
                        engine.parts.push((*site, vec![found]));
                        engine.base = caller;
                        let stop = engine.run(program, graph, rest, done);
                        engine.base = base;
                        engine.parts.pop();
                        engine.parts.extend(inner);
                        stop
                    })
                });
                self.unlock_to(trail);
                stop
            }
            Step::Yield(body) => {
                self.block(program, graph, body);
                self.run(program, graph, rest, done)
            }
            _ => unreachable!("handled by `run`"),
        }
    }

    // Applying

    /// Applies a rule to up to `limit` matches. Returns what each returned.
    pub(crate) fn apply_rule(
        &mut self,
        program: &Program,
        graph: &mut Graph,
        number: usize,
        arguments: &[Value],
        limit: usize,
    ) -> Applied {
        let mut matches = self.matches(program, graph, number, arguments, limit);
        let all = 0..matches.count;
        let results = self.apply_matches(program, graph, number, &mut matches, all);
        let mut values = matches.values;
        if values.capacity() > self.spare.capacity() {
            values.clear();
            self.spare = values;
        }
        results
    }

    pub(crate) fn apply_matches(
        &mut self,
        program: &Program,
        graph: &mut Graph,
        number: usize,
        matches: &mut Matches,
        which: impl Iterator<Item = usize>,
    ) -> Applied {
        if !self.can_go_deeper() {
            return Applied::default();
        }
        let rule = &program.rules[number];
        if rule.rewrite.only_evaluates && rule.changes && !self.recording() {
            // Works right where the matches are, which saves copying each one.
            std::mem::swap(&mut self.values, &mut matches.values);
            let outer = self.base;
            let applied = self.evaluate_matches(program, graph, rule, &matches.parts, which);
            self.base = outer;
            std::mem::swap(&mut self.values, &mut matches.values);
            return applied;
        }
        let mut applied = Applied::default();
        let deletions = graph.deletions;
        for i in which {
            let parts = matches.parts.get(i).unwrap_or(&NO_PARTS);
            let values = &matches.values[i * rule.frame..(i + 1) * rule.frame];
            // An earlier match may have deleted part of this one.
            if graph.deletions != deletions {
                let given = &values[..rule.parameters.len()];
                if !given.iter().all(|v| is_alive(graph, v))
                    || !is_intact(graph, &rule.pattern, values, 0, parts)
                {
                    continue;
                }
            }
            if self.error.is_some() {
                break;
            }
            applied.count += 1;
            if !rule.changes && rule.rewrite.returns.is_empty() {
                continue;
            }
            let recording = self.recording();
            let made = std::mem::take(&mut self.made);
            let result = self.with_frame(rule.frame, values, |engine| {
                let mut later = Vec::new();
                let result = engine.rewrite(program, graph, &rule.rewrite, parts, &mut later);
                if recording {
                    let mut matched = Vec::new();
                    note_matched(program, &rule.pattern, values, 0, parts, &mut matched);
                    let given = values[..rule.parameters.len()].iter();
                    let is_element = |v: &&Value| matches!(v, Value::Node(_) | Value::Edge(_));
                    for value in given.filter(is_element) {
                        if !matched.contains(value) {
                            matched.push(value.clone());
                        }
                    }
                    let firing = Firing {
                        rule: rule.name.clone(),
                        matched,
                        made: std::mem::take(&mut engine.made),
                        inside: engine.inside.clone(),
                    };
                    engine.keep_firing(firing);
                }
                for (values, work) in later {
                    engine.with_frame(values.len(), &values, |engine| {
                        for work in work {
                            match work {
                                Later::Execute(sequence) => {
                                    engine.sequence(program, graph, sequence);
                                }
                                Later::Emit(values) => engine.emit(program, graph, values),
                            }
                        }
                    });
                }
                result
            });
            self.made = made;
            applied.returned.extend(result);
        }
        applied
    }

    /// For rules that change no structure. The matches are in `values` already.
    fn evaluate_matches(
        &mut self,
        program: &Program,
        graph: &mut Graph,
        rule: &Rule,
        parts: &[Parts],
        which: impl Iterator<Item = usize>,
    ) -> Applied {
        let mut applied = Applied::default();
        let deletions = graph.deletions;
        for i in which {
            self.base = i * rule.frame;
            // A procedure called for an earlier match may have deleted things.
            if graph.deletions != deletions {
                let values = &self.values[self.base..self.base + rule.frame];
                let given = &values[..rule.parameters.len()];
                let parts = parts.get(i).unwrap_or(&NO_PARTS);
                if !given.iter().all(|v| is_alive(graph, v))
                    || !is_intact(graph, &rule.pattern, values, 0, parts)
                {
                    continue;
                }
            }
            if self.error.is_some() {
                break;
            }
            applied.count += 1;
            for body in &rule.rewrite.evaluate {
                self.block(program, graph, body);
            }
        }
        applied
    }

    pub(crate) fn emit(&mut self, program: &Program, graph: &mut Graph, values: &[Op]) {
        for value in values {
            if let Value::String(text) = self.eval(program, graph, value) {
                self.output.push_str(&text);
            }
        }
    }
}

fn is_alive(graph: &Graph, value: &Value) -> bool {
    match value {
        Value::Node(node) => graph.has_node(*node),
        Value::Edge(edge) => graph.has_edge(*edge),
        _ => true,
    }
}

/// Whether everything a pattern matched still exists. `first` is the slot that
/// `values` starts from. Only what was really matched is looked at: slots of
/// alternatives that were tried and given up hold leftovers.
fn is_intact(
    graph: &Graph,
    pattern: &Pattern,
    values: &[Value],
    first: Slot,
    parts: &Parts,
) -> bool {
    let value = |slot: Slot| &values[(slot - first) as usize];
    let mut all = pattern.elements.iter();
    all.all(|element| is_alive(graph, value(element.slot)))
        && pattern.parts.iter().all(|part| match part {
            Part::Alternative(slot, cases) => match value(*slot) {
                Value::Int(case) => is_intact(graph, &cases[*case as usize], values, first, parts),
                _ => true,
            },
            Part::Iterated(repeated) => found_at(parts, repeated.site).all(|found| {
                is_intact(
                    graph,
                    &repeated.pattern,
                    &found.values,
                    repeated.slots[0],
                    &found.parts,
                )
            }),
            // A subpattern checks nothing itself, as nested rewrites cope with
            // missing elements.
            Part::Use { .. } => true,
        })
}

/// Adds everything a pattern matched, nested patterns included. Like `is_intact`,
/// it passes over what was only looked at.
fn note_matched(
    program: &Program,
    pattern: &Pattern,
    values: &[Value],
    first: Slot,
    parts: &Parts,
    all: &mut Vec<Value>,
) {
    let value = |slot: Slot| &values[(slot - first) as usize];
    for element in &pattern.elements {
        let value = value(element.slot);
        if !all.contains(value) {
            all.push(value.clone());
        }
    }
    for part in &pattern.parts {
        match part {
            Part::Alternative(slot, cases) => {
                if let Value::Int(case) = value(*slot) {
                    note_matched(program, &cases[*case as usize], values, first, parts, all);
                }
            }
            Part::Iterated(repeated) => {
                let (pattern, first) = (&repeated.pattern, repeated.slots[0]);
                for found in found_at(parts, repeated.site) {
                    note_matched(program, pattern, &found.values, first, &found.parts, all);
                }
            }
            Part::Use {
                site, subpattern, ..
            } => {
                let pattern = &program.subpatterns[*subpattern].pattern;
                for found in found_at(parts, *site) {
                    note_matched(program, pattern, &found.values, 0, &found.parts, all);
                }
            }
        }
    }
}

pub(crate) fn found_at(parts: &Parts, site: u16) -> impl Iterator<Item = &Arc<Found>> {
    parts
        .iter()
        .filter(move |(s, _)| *s == site)
        .flat_map(|(_, all)| all)
}
