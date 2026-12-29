//! Decides in what order to look for the parts of a pattern.
//!
//! The order matters far more than anything else for speed, and the best one
//! depends on what is in the graph, so it is worked out from the graph's actual
//! numbers and again whenever those have changed a lot.

use std::collections::HashSet;

use crate::{
    Graph, TypeId,
    code::{Absence, ClassSet, Element, Kind, Link, Op, Part, Pattern, Repeated, Slot, Statement},
    graph::NONE,
};

#[derive(Clone, Debug)]
pub(crate) struct Bind {
    pub slot: Slot,
    pub accepts: ClassSet,
    pub may_equal: Vec<Slot>,
    /// Already found, so only compare.
    pub known: bool,
}

#[derive(Clone, Debug)]
pub(crate) enum Step {
    Lookup {
        kind: Kind,
        slot: Slot,
        classes: Vec<TypeId>,
        may_equal: Vec<Slot>,
    },
    /// From a node along an edge, and to the node beyond if it matters.
    Follow {
        from: Slot,
        ends: &'static [usize],
        edge: Bind,
        to: Option<Bind>,
    },
    /// From an edge that was followed to the node beyond.
    Beyond {
        edge: Slot,
        near: Slot,
        to: Bind,
    },
    /// From an edge to its nodes.
    Ends {
        edge: Slot,
        either_way: bool,
        nodes: [Option<Bind>; 2],
    },
    /// The element is given by an attribute of something already found.
    Take {
        kind: Kind,
        bind: Bind,
        value: Op,
    },
    Cast {
        kind: Kind,
        slot: Slot,
        from: Slot,
        accepts: ClassSet,
    },
    Like {
        kind: Kind,
        slot: Slot,
        like: Slot,
    },
    Check(Op),
    Define(Slot, Op),
    Absence {
        steps: Vec<Step>,
        mentioned: Vec<(Kind, Slot)>,
        wanted: bool,
        /// If there is nothing of one of these, there is no need to look.
        needs: Vec<(Kind, Vec<TypeId>)>,
    },
    Alternative {
        slot: Slot,
        cases: Vec<Vec<Step>>,
    },
    Iterate {
        site: u16,
        slots: [Slot; 2],
        least: u32,
        most: Option<u32>,
        steps: Vec<Step>,
    },
    Use {
        site: u16,
        subpattern: usize,
        arguments: Vec<Op>,
    },
    Yield(Vec<Statement>),
}

/// One step back from something rare towards what a search begins with.
#[derive(Clone, Debug)]
enum Hop {
    /// From an edge to the nodes at these ends.
    Nodes(&'static [usize]),
    /// From a node to the edges of these classes that have it at these ends.
    Edges(&'static [usize], ClassSet),
}

/// Something else in the pattern, and how to get from there to what the first step
/// looks up.
#[derive(Clone, Debug)]
pub(crate) struct Rare {
    kind: Kind,
    classes: Vec<TypeId>,
    hops: Vec<Hop>,
}

/// An element that is worth trying: its class, its place in the list of that, and
/// what it is.
pub(crate) struct Candidate {
    pub class: TypeId,
    pub place: u32,
    pub index: u32,
}

#[derive(Debug)]
pub(crate) struct Plan {
    pub steps: Vec<Step>,
    /// Empty if the first step has to look at everything.
    rare: Vec<Rare>,
    /// What the plan was based on: the graph's size, and how many elements
    /// each lookup would go through.
    size: [u32; 2],
    lookups: Vec<(Kind, Vec<TypeId>, u32)>,
}

impl Plan {
    pub fn new(pattern: &Pattern, given: impl Iterator<Item = Slot>, graph: &Graph) -> Self {
        let mut steps = Vec::new();
        let mut known: HashSet<Slot> = given.collect();
        plan(pattern, &mut known, graph, &mut steps);
        let lookups = steps
            .iter()
            .filter_map(|step| match step {
                Step::Lookup { kind, classes, .. } => {
                    Some((*kind, classes.clone(), count(graph, *kind, classes)))
                }
                _ => None,
            })
            .collect();
        let rare = match steps.first() {
            Some(Step::Lookup { slot, .. }) if pattern.is_quiet => rare(pattern, *slot),
            _ => Vec::new(),
        };
        Self {
            steps,
            rare,
            size: graph.alive,
            lookups,
        }
    }

    /// Whatever there is so little of that it is worth going back from, and how much.
    pub fn rarest(&self, graph: &Graph) -> Option<(u32, &Rare)> {
        // For fewer than this it is quicker just to try them.
        const FEW: u32 = 8;
        let Some(Step::Lookup { kind, classes, .. }) = self.steps.first() else {
            return None;
        };
        let counted = (self.rare.iter()).map(|r| (count(graph, r.kind, &r.classes), r));
        let (least, rare) = counted.min_by_key(|(count, _)| *count)?;
        let all = count(graph, *kind, classes);
        (all >= FEW && least <= all / 4).then_some((least, rare))
    }

    /// What the first step comes to after so many others.
    pub fn nth(&self, graph: &Graph, mut step: u32) -> Option<Candidate> {
        let Some(Step::Lookup { kind, classes, .. }) = self.steps.first() else {
            return None;
        };
        for &class in classes {
            let list = graph.list(*kind, class);
            if step < list.len() {
                let place = list.place(step);
                let index = list.get(place);
                return Some(Candidate {
                    class,
                    place,
                    index,
                });
            }
            step -= list.len();
        }
        None
    }

    /// The only elements that the first step can go on from, in the order it would come
    /// to them, if going back from something rarer is a quick way to find them.
    pub fn candidates(&self, graph: &Graph, rare: &Rare) -> Option<Vec<Candidate>> {
        let Some(Step::Lookup { kind, classes, .. }) = self.steps.first() else {
            return None;
        };
        // Something rare can still have a great many edges.
        let mut patience = count(graph, *kind, classes);
        let mut found: Vec<u32> = (rare.classes.iter())
            .flat_map(|class| graph.list(rare.kind, *class).iter().copied())
            .collect();
        for hop in &rare.hops {
            let mut next = Vec::new();
            for index in found {
                match hop {
                    Hop::Nodes(ends) => {
                        let slot = graph.edges.get(index);
                        next.extend(ends.iter().map(|&end| slot.ends[end]));
                    }
                    Hop::Edges(ends, accepts) => {
                        for &end in *ends {
                            let mut edge = graph.nodes.get(index).first[end];
                            while edge != NONE {
                                patience = patience.checked_sub(1)?;
                                let slot = graph.edges.get(edge);
                                if accepts.has(slot.class) {
                                    next.push(edge);
                                }
                                edge = slot.next[end];
                            }
                        }
                    }
                }
            }
            next.sort_unstable();
            next.dedup();
            found = next;
        }
        let mut found: Vec<(usize, u32, Candidate)> = (found.into_iter())
            .filter_map(|index| {
                let (class, place) = graph.listed(*kind, index);
                let nth = classes.iter().position(|c| *c == class)?;
                let step = graph.list(*kind, class).step(place);
                let candidate = Candidate {
                    class,
                    place,
                    index,
                };
                Some((nth, step, candidate))
            })
            .collect();
        found.sort_unstable_by_key(|(nth, step, _)| (*nth, *step));
        Some(found.into_iter().map(|(.., candidate)| candidate).collect())
    }

    pub fn still_suits(&self, graph: &Graph) -> bool {
        let close = |then: u32, now: u32| now <= then * 3 + 16 && then <= now * 3 + 16;
        close(self.size[0], graph.alive[0])
            && close(self.size[1], graph.alive[1])
            && self
                .lookups
                .iter()
                .all(|(kind, classes, then)| close(*then, count(graph, *kind, classes)))
    }
}

fn count(graph: &Graph, kind: Kind, classes: &[TypeId]) -> u32 {
    let lists = match kind {
        Kind::Node => &graph.nodes_by_class,
        Kind::Edge => &graph.edges_by_class,
    };
    classes.iter().map(|c| lists[c.index()].len()).sum()
}

/// Everything in a pattern that is joined to one of its elements, with the way there.
fn rare(pattern: &Pattern, first: Slot) -> Vec<Rare> {
    const EITHER: &[usize] = &[0, 1];
    const ONE: [&[usize]; 2] = [&[0], &[1]];
    let element = |slot: Slot| pattern.elements.iter().find(|e| e.slot == slot);
    // Something seen as another class is where that is.
    let origin = |mut slot: Slot| {
        while let Some(from) = element(slot).and_then(|e| e.cast_from) {
            slot = from;
        }
        slot
    };
    let mut ways: Vec<(Slot, Vec<Hop>)> = vec![(origin(first), Vec::new())];
    let mut at = 0;
    while at < ways.len() {
        let (here, way) = ways[at].clone();
        at += 1;
        for link in &pattern.links {
            let Some(edge) = element(link.edge) else {
                continue;
            };
            for (i, node) in link.ends.iter().enumerate() {
                let Some(node) = node.map(origin) else {
                    continue;
                };
                let ends = if link.either_way { EITHER } else { ONE[i] };
                let (beyond, hop) = if here == origin(link.edge) {
                    (node, Hop::Edges(ends, edge.accepts.clone()))
                } else if here == node {
                    (origin(link.edge), Hop::Nodes(ends))
                } else {
                    continue;
                };
                if ways.iter().all(|(slot, _)| *slot != beyond) {
                    ways.push((beyond, [&[hop], &way[..]].concat()));
                }
            }
        }
    }
    let others = pattern.elements.iter().filter(|e| e.slot != first);
    others
        .filter_map(|e| {
            let (_, hops) = ways.iter().find(|(slot, _)| *slot == origin(e.slot))?;
            Some(Rare {
                kind: e.kind,
                classes: e.classes.clone(),
                hops: hops.clone(),
            })
        })
        .collect()
}

/// One way of making progress.
enum Choice {
    Lookup(usize),
    Follow {
        link: usize,
        from: usize,
    },
    Ends(usize),
    Take {
        element: usize,
        check: usize,
        value: Op,
    },
    Cast(usize),
}

fn plan(pattern: &Pattern, known: &mut HashSet<Slot>, graph: &Graph, steps: &mut Vec<Step>) {
    // Like GrGen, begin with the first edge and go on from there. Which match is
    // found first follows from this, and rules can come to rely on it, so only
    // do otherwise when it would be slow.
    const SLOW: f64 = 2000.0;
    let is_free = |e: &Element| e.cast_from.is_none() && !known.contains(&e.slot);
    let connected = pattern.links.iter().any(|link| {
        known.contains(&link.edge) || link.ends.iter().flatten().any(|end| known.contains(end))
    });
    let first = pattern.links.iter().find_map(|link| {
        let edge = pattern.elements.iter().position(|e| e.slot == link.edge)?;
        is_free(&pattern.elements[edge]).then_some(edge)
    });
    let mut best = search(pattern, known, graph, first.filter(|_| !connected));
    if !connected && best.1 > SLOW && pattern.elements.len() <= 16 {
        for (first, _) in pattern
            .elements
            .iter()
            .enumerate()
            .filter(|(_, e)| is_free(e))
        {
            let other = search(pattern, known, graph, Some(first));
            if other.1 * 2.0 < best.1 {
                best = other;
            }
        }
    }
    steps.extend(best.0);
    known.extend(pattern.elements.iter().map(|e| e.slot));
    known.extend(pattern.defines.iter().map(|d| d.0));
    for part in &pattern.parts {
        let mut inner = |pattern: &Pattern| {
            let mut steps = Vec::new();
            plan(pattern, &mut known.clone(), graph, &mut steps);
            steps
        };
        steps.push(match part {
            Part::Alternative(slot, cases) => Step::Alternative {
                slot: *slot,
                cases: cases.iter().map(&mut inner).collect(),
            },
            Part::Iterated(Repeated {
                site,
                slots,
                least,
                most,
                pattern,
            }) => Step::Iterate {
                site: *site,
                slots: *slots,
                least: *least,
                most: *most,
                steps: inner(pattern),
            },
            Part::Use {
                site,
                subpattern,
                arguments,
            } => Step::Use {
                site: *site,
                subpattern: *subpattern,
                arguments: arguments.clone(),
            },
        });
    }
    steps.extend(pattern.yields.iter().cloned().map(Step::Yield));
}

fn search(
    pattern: &Pattern,
    known: &HashSet<Slot>,
    graph: &Graph,
    first: Option<usize>,
) -> (Vec<Step>, f64) {
    let mut search = Search {
        pattern,
        graph,
        known: known.clone(),
        links: vec![false; pattern.links.len()],
        checks: vec![false; pattern.checks.len()],
        defines: vec![false; pattern.defines.len()],
        absences: vec![false; pattern.absences.len()],
        likes: vec![false; pattern.elements.len()],
        steps: Vec::new(),
        // How many partial matches are expected so far, and the work done.
        width: 1.0,
        work: 0.0,
    };
    search.settle();
    // An attribute that says exactly which element it is beats any search.
    let is_given = matches!(search.cheapest(), Some(Choice::Take { .. }));
    if let Some(first) = first.filter(|_| !is_given) {
        search.take(Choice::Lookup(first));
    }
    while let Some(choice) = search.cheapest() {
        search.take(choice);
    }
    (search.steps, search.work)
}

struct Search<'a> {
    pattern: &'a Pattern,
    graph: &'a Graph,
    known: HashSet<Slot>,
    links: Vec<bool>,
    checks: Vec<bool>,
    defines: Vec<bool>,
    absences: Vec<bool>,
    likes: Vec<bool>,
    steps: Vec<Step>,
    width: f64,
    work: f64,
}

impl<'a> Search<'a> {
    fn element(&self, slot: Slot) -> Option<&'a Element> {
        self.pattern.elements.iter().find(|e| e.slot == slot)
    }

    fn bind(&self, slot: Slot) -> Bind {
        match self.element(slot) {
            Some(e) => Bind {
                slot,
                accepts: e.accepts.clone(),
                may_equal: e.may_equal.clone(),
                known: self.known.contains(&slot),
            },
            None => Bind {
                slot,
                accepts: ClassSet([].into()),
                may_equal: Vec::new(),
                known: true,
            },
        }
    }

    /// What to look for in order to reach something. If it is another thing seen as
    /// some class, that is what is found first, and the cast then follows from it.
    fn origin(&self, slot: Slot) -> Slot {
        match self.element(slot).and_then(|e| e.cast_from) {
            Some(from) if !self.known.contains(&slot) => self.origin(from),
            _ => slot,
        }
    }

    fn cheapest(&self) -> Option<Choice> {
        let mut best: Option<(f64, Choice)> = None;
        let offer = |best: &mut Option<(f64, Choice)>, cost: f64, choice: Choice| {
            if best.as_ref().is_none_or(|(least, _)| cost < *least) {
                *best = Some((cost, choice));
            }
        };
        for (i, link) in self
            .pattern
            .links
            .iter()
            .enumerate()
            .filter(|(i, _)| !self.links[*i])
        {
            if self.known.contains(&link.edge) {
                offer(&mut best, 0.2, Choice::Ends(i));
                continue;
            }
            if self
                .element(link.edge)
                .is_some_and(|e| e.cast_from.is_some())
            {
                continue;
            }
            for from in [0, 1] {
                if link.ends[from].is_some_and(|node| self.known.contains(&node)) {
                    offer(
                        &mut best,
                        self.fan_out(link, from),
                        Choice::Follow { link: i, from },
                    );
                }
            }
        }
        for (i, element) in self.pattern.elements.iter().enumerate() {
            if self.known.contains(&element.slot) {
                continue;
            }
            if let Some(from) = element.cast_from {
                if self.known.contains(&from) {
                    offer(&mut best, 0.0, Choice::Cast(i));
                }
                continue;
            }
            for (check, op) in self.pattern.checks.iter().enumerate() {
                if let Op::Equal(a, b) = op {
                    for (this, value) in [(a, b), (b, a)] {
                        let names_it = matches!(**this, Op::Slot(slot) if slot == element.slot);
                        if names_it && self.ready(value) {
                            offer(
                                &mut best,
                                0.1,
                                Choice::Take {
                                    element: i,
                                    check,
                                    value: (**value).clone(),
                                },
                            );
                        }
                    }
                }
            }
        }
        // Only start afresh when nothing found so far leads anywhere. It could
        // sometimes be quicker, but then which match is found first would
        // depend on how much else is in the graph, and rules that take the
        // first match would change their behaviour as it grows.
        if best.is_none() {
            for (i, element) in self.pattern.elements.iter().enumerate() {
                if !self.known.contains(&element.slot) && element.cast_from.is_none() {
                    // Edges in the order they were written, then nodes in the
                    // opposite order. This is what GrGen does.
                    let place = match element.kind {
                        Kind::Edge => i as f64,
                        Kind::Node => 1e6 - i as f64,
                    };
                    offer(&mut best, place, Choice::Lookup(i));
                }
            }
        }
        best.map(|(_, choice)| choice)
    }

    /// Roughly how many edges following a link from one end will give.
    fn fan_out(&self, link: &Link, from: usize) -> f64 {
        let Some(edge) = self.element(link.edge) else {
            return 1.0;
        };
        let edges = f64::from(count(self.graph, Kind::Edge, &edge.classes));
        let near = link.ends[from].and_then(|slot| self.element(slot));
        let nodes = near.map_or(self.graph.alive[0], |e| {
            count(self.graph, Kind::Node, &e.classes)
        });
        let all = f64::from(self.graph.alive[1]) / f64::from(self.graph.alive[0].max(1));
        let fan = edges / f64::from(nodes.max(1)) + all * 0.1;
        match link.ends[1 - from] {
            Some(to) if self.known.contains(&to) => fan.min(0.5),
            _ => fan,
        }
    }

    fn has_ready_check(&self) -> bool {
        let mut checks = self.pattern.checks.iter().zip(&self.checks);
        checks.any(|(check, done)| !done && self.ready(check))
    }

    fn ready(&self, op: &Op) -> bool {
        let mut ready = true;
        op.slots(&mut |slot| ready &= self.known.contains(&slot));
        ready
    }

    fn take(&mut self, choice: Choice) {
        let pattern = self.pattern;
        let expected = match choice {
            Choice::Lookup(i) => {
                let e = &pattern.elements[i];
                self.known.insert(e.slot);
                self.steps.push(Step::Lookup {
                    kind: e.kind,
                    slot: e.slot,
                    classes: e.classes.clone(),
                    may_equal: e.may_equal.clone(),
                });
                f64::from(count(self.graph, e.kind, &e.classes))
            }
            Choice::Follow { link: i, from } => {
                let link = &pattern.links[i];
                let fan = self.fan_out(link, from);
                let edge = self.bind(link.edge);
                let to = link.ends[1 - from].map(|slot| self.bind(self.origin(slot)));
                let near = link.ends[from].expect("the near end is known");
                // Two ends naming one node make a loop.
                let to = to.map(|bind| Bind {
                    known: bind.known || bind.slot == near,
                    ..bind
                });
                let ends: &[usize] = match (link.either_way, from) {
                    (true, _) => &[0, 1],
                    (false, 0) => &[0],
                    (false, _) => &[1],
                };
                let far = to.as_ref().map(|bind| bind.slot);
                self.known.insert(link.edge);
                // Whatever can be checked about the edge alone comes before
                // going on to the node beyond.
                let checkable = self.has_ready_check();
                match to {
                    Some(to) if checkable && !to.known => {
                        self.steps.push(Step::Follow {
                            from: near,
                            ends,
                            edge,
                            to: None,
                        });
                        self.settle();
                        self.steps.push(Step::Beyond {
                            edge: link.edge,
                            near,
                            to,
                        });
                    }
                    to => self.steps.push(Step::Follow {
                        from: near,
                        ends,
                        edge,
                        to,
                    }),
                }
                self.known.extend(far);
                self.links[i] = true;
                fan
            }
            Choice::Ends(i) => {
                let link = &pattern.links[i];
                let mut nodes = link
                    .ends
                    .map(|end| end.map(|slot| self.bind(self.origin(slot))));
                if let [Some(a), Some(b)] = &mut nodes
                    && a.slot == b.slot
                {
                    b.known = true;
                }
                self.known
                    .extend(nodes.iter().flatten().map(|bind| bind.slot));
                self.steps.push(Step::Ends {
                    edge: link.edge,
                    either_way: link.either_way,
                    nodes,
                });
                self.links[i] = true;
                1.0
            }
            Choice::Take {
                element,
                check,
                value,
            } => {
                let e = &pattern.elements[element];
                let bind = self.bind(e.slot);
                self.known.insert(e.slot);
                self.checks[check] = true;
                self.steps.push(Step::Take {
                    kind: e.kind,
                    bind,
                    value,
                });
                1.0
            }
            Choice::Cast(i) => {
                self.cast(&pattern.elements[i]);
                0.5
            }
        };
        self.work += self.width * expected.max(0.1);
        self.width *= expected.max(0.1);
        self.settle();
    }

    fn cast(&mut self, element: &Element) {
        self.known.insert(element.slot);
        self.steps.push(Step::Cast {
            kind: element.kind,
            slot: element.slot,
            from: element.cast_from.expect("only casts get here"),
            accepts: element.accepts.clone(),
        });
    }

    /// Does everything that has become possible without searching.
    fn settle(&mut self) {
        let pattern = self.pattern;
        loop {
            // A cast has to come before anything that goes through it.
            if let Some(e) = pattern.elements.iter().find(|e| {
                !self.known.contains(&e.slot)
                    && e.cast_from.is_some_and(|from| self.known.contains(&from))
            }) {
                self.cast(e);
                continue;
            }
            let mut changed = false;
            for (i, (slot, value)) in pattern.defines.iter().enumerate() {
                if !self.defines[i] && self.ready(value) {
                    self.defines[i] = true;
                    self.known.insert(*slot);
                    self.steps.push(Step::Define(*slot, value.clone()));
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        for (i, e) in pattern.elements.iter().enumerate() {
            if let Some(like) = e.like
                && !self.likes[i]
                && self.known.contains(&e.slot)
                && self.known.contains(&like)
            {
                self.likes[i] = true;
                self.steps.push(Step::Like {
                    kind: e.kind,
                    slot: e.slot,
                    like,
                });
                self.width *= 0.5;
            }
        }
        for (i, check) in pattern.checks.iter().enumerate() {
            if !self.checks[i] && self.ready(check) {
                self.checks[i] = true;
                self.steps.push(Step::Check(check.clone()));
                self.width *= 0.3;
            }
        }
        for (i, absence) in pattern.absences.iter().enumerate() {
            if !self.absences[i] && self.absence_ready(absence) {
                self.absences[i] = true;
                let mut steps = Vec::new();
                plan(
                    &absence.pattern,
                    &mut self.known.clone(),
                    self.graph,
                    &mut steps,
                );
                let inner = &absence.pattern;
                let needs = inner.elements.iter().filter(|_| inner.is_quiet);
                self.steps.push(Step::Absence {
                    steps,
                    mentioned: absence.mentioned.clone(),
                    wanted: absence.wanted,
                    needs: needs.map(|e| (e.kind, e.classes.clone())).collect(),
                });
            }
        }
    }

    /// Whether everything a nested pattern refers to outside itself is known.
    fn absence_ready(&self, absence: &Absence) -> bool {
        let mine = |slot: Slot| {
            self.pattern.elements.iter().any(|e| e.slot == slot)
                || self.pattern.defines.iter().any(|d| d.0 == slot)
        };
        let mut ready = true;
        let mut each = |slot| ready &= !mine(slot) || self.known.contains(&slot);
        mentions(&absence.pattern, &mut each);
        // Something can be mentioned with nothing asked of it.
        absence.mentioned.iter().for_each(|&(_, slot)| each(slot));
        ready
    }
}

/// Every slot a pattern refers to, whether its own or from outside.
fn mentions(pattern: &Pattern, found: &mut dyn FnMut(Slot)) {
    for link in &pattern.links {
        found(link.edge);
        link.ends.iter().flatten().for_each(|&slot| found(slot));
    }
    for element in &pattern.elements {
        element
            .cast_from
            .iter()
            .chain(&element.like)
            .chain(&element.may_equal)
            .for_each(|&slot| found(slot));
    }
    pattern.checks.iter().for_each(|op| op.slots(found));
    pattern.defines.iter().for_each(|(_, op)| op.slots(found));
    for absence in &pattern.absences {
        absence.mentioned.iter().for_each(|&(_, slot)| found(slot));
        mentions(&absence.pattern, found);
    }
    for part in &pattern.parts {
        match part {
            Part::Alternative(_, cases) => cases.iter().for_each(|case| mentions(case, found)),
            Part::Iterated(repeated) => mentions(&repeated.pattern, found),
            Part::Use { arguments, .. } => arguments.iter().for_each(|op| op.slots(found)),
        }
    }
}
