//! Checks parsed rules and turns them into code to run.

use std::{cell::RefCell, collections::HashMap, sync::Arc};

use crate::{
    Classes, Direction, Model, TypeId, Value, ValueType,
    code::*,
    syntax::{
        Error, Name, Position,
        ast::{
            self, Binary, ClassSource, ExprKind, Literal, Nesting, PatternItem, RewriteItem, Shape,
            Unary,
        },
    },
};

type Checked<T> = Result<T, Error>;

/// What the checker knows about a value.
#[derive(Clone, Debug, PartialEq)]
enum Type {
    Is(ValueType),
    Null,
    NodeClass,
    EdgeClass,
    /// A match of a rule, by the rule's number.
    Match(usize),
}

use Type::Is;

#[derive(Clone)]
struct Variable {
    slot: Slot,
    value_type: Type,
}

/// What is needed to call something before its body has been checked.
struct Signature {
    parameters: Vec<ValueType>,
    returns: Vec<ValueType>,
    rewrite_parameters: Vec<ValueType>,
    outputs: Vec<ValueType>,
}

struct Shared {
    model: Arc<Model>,
    globals: HashMap<Arc<str>, (u32, ValueType)>,
    rules: HashMap<Arc<str>, usize>,
    subpatterns: HashMap<Arc<str>, usize>,
    functions: HashMap<Arc<str>, usize>,
    procedures: HashMap<Arc<str>, usize>,
    rule_signatures: Vec<Signature>,
    subpattern_signatures: Vec<Signature>,
    function_signatures: Vec<Signature>,
    procedure_signatures: Vec<Signature>,
    /// The names in each rule checked so far, for reading matches.
    matches: Vec<HashMap<Arc<str>, Variable>>,
    problems: RefCell<Vec<Error>>,
}

/// Where the attributes that something had before it was retyped are kept.
struct Kept {
    slot: Slot,
    /// Whether anything reads them. If not, there is no need to.
    used: bool,
    /// How many scopes there are around the rewrite that does it.
    depth: usize,
}

/// Names visible in one rule, subpattern, function or procedure.
struct Body<'a> {
    shared: &'a Shared,
    scopes: Vec<HashMap<Arc<str>, Variable>>,
    next: Slot,
    /// What each slot holds, where that is known.
    types: Vec<Option<ValueType>>,
    sites: u16,
    /// Subpatterns in use here, by the name given to them.
    uses: Vec<HashMap<Arc<str>, (u16, usize)>>,
    /// Elements that this rewrite retypes, or one around it.
    kept: HashMap<Slot, Kept>,
    /// Patterns are matched before anything is retyped, and rewrites run after.
    in_rewrite: bool,
    /// In a pattern's `yield`, which may not change the graph.
    in_yield: bool,
    /// For each `in` around this, what it has to keep of the graph it leaves.
    within: Vec<Vec<(Op, Slot)>>,
    /// How many of those are around the place where each variable was last set.
    levels: HashMap<Slot, usize>,
    returns: Vec<ValueType>,
}

impl Program {
    /// Checks a parsed rule file.
    pub fn new(source: &ast::Rules) -> Result<Self, Error> {
        Self::check(source).map_err(|mut problems| problems.swap_remove(0))
    }

    /// Checks a parsed rule file, and carries on after a mistake to find any others.
    /// Leaves out those that only follow from another, as far as it can tell. The
    /// first is the one that [`new`](Self::new) gives.
    pub fn check(source: &ast::Rules) -> Result<Self, Vec<Error>> {
        let model = Arc::new(Model::new(&source.model).map_err(|e| vec![e])?);
        let mut shared = Shared {
            globals: HashMap::new(),
            rules: HashMap::new(),
            subpatterns: HashMap::new(),
            functions: HashMap::new(),
            procedures: HashMap::new(),
            rule_signatures: Vec::new(),
            subpattern_signatures: Vec::new(),
            function_signatures: Vec::new(),
            procedure_signatures: Vec::new(),
            matches: Vec::new(),
            problems: RefCell::default(),
            model,
        };
        let mut globals = Vec::new();
        for global in &source.globals {
            let checked = shared.global(global);
            globals.extend(shared.noted(checked));
        }
        // Everything can call everything else, so collect the headings first.
        for rule in &source.rules {
            let checked = shared.rule_heading(rule);
            shared.noted(checked);
        }
        for subpattern in &source.subpatterns {
            let checked = shared.subpattern_heading(subpattern);
            shared.noted(checked);
        }
        for function in &source.functions {
            let checked = shared.function_heading(function);
            shared.noted(checked);
        }
        for procedure in &source.procedures {
            let checked = shared.procedure_heading(procedure);
            shared.noted(checked);
        }
        shared.stop_if_wrong()?;
        // Matches are read by name, which needs each rule's names. They depend
        // only on its pattern, so check those before any rewrites.
        for rule in &source.rules {
            let mut body = Body::new(&shared);
            let checked = body
                .parameters(&rule.parameters)
                .and_then(|_| body.pattern(&rule.pattern, false));
            shared.noted(checked);
            let names = body.scopes.swap_remove(0);
            shared.matches.push(names);
        }
        let rules = source.rules.iter().enumerate().filter_map(|(i, r)| {
            let returns = shared.rule_signatures[i].returns.clone();
            shared.noted(shared.rule(&r.name, &r.parameters, returns, &r.pattern))
        });
        let rules: Vec<Rule> = rules.collect();
        let subpatterns = source.subpatterns.iter().filter_map(|s| {
            shared.noted(shared.rule(&s.name, &s.parameters, Vec::new(), &s.pattern))
        });
        let subpatterns: Vec<Rule> = subpatterns.collect();
        let functions = source.functions.iter().enumerate().filter_map(|(i, f)| {
            let returns = &shared.function_signatures[i].returns;
            shared.noted(shared.routine(&f.name, &f.parameters, returns, &f.body))
        });
        let functions: Vec<Routine> = functions.collect();
        let procedures = source.procedures.iter().enumerate().filter_map(|(i, p)| {
            let returns = &shared.procedure_signatures[i].returns;
            shared.noted(shared.routine(&p.name, &p.parameters, returns, &p.body))
        });
        let procedures: Vec<Routine> = procedures.collect();
        shared.stop_if_wrong()?;
        let mut program = Self {
            rules,
            subpatterns,
            functions,
            procedures,
            globals,
            rule_names: shared.rules,
            model: shared.model,
            twin: false,
        };
        program.prepare();
        Ok(program)
    }
}

fn declare(names: &mut HashMap<Arc<str>, usize>, name: &Name) -> Checked<()> {
    let number = names.len();
    match names.insert(name.text.clone(), number) {
        None => Ok(()),
        Some(_) => Err(name.error("this name is used twice")),
    }
}

impl Shared {
    /// Keeps a mistake for later. The same one can come up more than once: on its
    /// way out of what it is in, and because patterns are checked twice.
    fn note(&self, problem: &Error) {
        let mut problems = self.problems.borrow_mut();
        if !problems.contains(problem) {
            problems.push(problem.clone());
        }
    }

    fn noted<T>(&self, checked: Checked<T>) -> Option<T> {
        checked.inspect_err(|problem| self.note(problem)).ok()
    }

    fn stop_if_wrong(&self) -> Result<(), Vec<Error>> {
        let problems = self.problems.take();
        if problems.is_empty() {
            Ok(())
        } else {
            Err(problems)
        }
    }

    fn global(&mut self, global: &ast::Variable) -> Checked<(Arc<str>, ValueType)> {
        let value_type = self.model.value_type(&global.value_type)?;
        let number = self.globals.len() as u32;
        let name = global.name.text.clone();
        let earlier = self
            .globals
            .insert(name.clone(), (number, value_type.clone()));
        match earlier {
            None => Ok((name, value_type)),
            Some(_) => Err(global.name.error("this variable is declared twice")),
        }
    }

    fn rule_heading(&mut self, rule: &ast::Rule) -> Checked<()> {
        let signature = self.signature(&rule.parameters, &rule.returns)?;
        declare(&mut self.rules, &rule.name)?;
        self.rule_signatures.push(signature);
        Ok(())
    }

    fn subpattern_heading(&mut self, subpattern: &ast::Subpattern) -> Checked<()> {
        let mut signature = self.signature(&subpattern.parameters, &[])?;
        if let Some(rewrite) = &subpattern.pattern.rewrite {
            for parameter in &rewrite.parameters {
                signature
                    .rewrite_parameters
                    .push(self.parameter_type(parameter)?);
            }
            for output in &rewrite.yielded {
                signature
                    .outputs
                    .push(self.parameter_type(&output.parameter)?);
            }
        }
        declare(&mut self.subpatterns, &subpattern.name)?;
        self.subpattern_signatures.push(signature);
        Ok(())
    }

    fn function_heading(&mut self, function: &ast::Function) -> Checked<()> {
        let returns = std::slice::from_ref(&function.returns);
        let signature = self.signature(&function.parameters, returns)?;
        declare(&mut self.functions, &function.name)?;
        self.function_signatures.push(signature);
        Ok(())
    }

    fn procedure_heading(&mut self, procedure: &ast::Procedure) -> Checked<()> {
        let signature = self.signature(&procedure.parameters, &procedure.returns)?;
        declare(&mut self.procedures, &procedure.name)?;
        self.procedure_signatures.push(signature);
        Ok(())
    }

    fn parameter_type(&self, parameter: &ast::Parameter) -> Checked<ValueType> {
        let (ast::Parameter::Node(_, name)
        | ast::Parameter::Edge(_, name, _)
        | ast::Parameter::Variable(ast::Variable {
            value_type: name, ..
        })) = parameter;
        self.model.value_type(name)
    }

    fn signature(
        &self,
        parameters: &[ast::Parameter],
        returns: &[ast::TypeName],
    ) -> Checked<Signature> {
        Ok(Signature {
            parameters: parameters
                .iter()
                .map(|p| self.parameter_type(p))
                .collect::<Checked<_>>()?,
            returns: returns
                .iter()
                .map(|t| self.model.value_type(t))
                .collect::<Checked<_>>()?,
            rewrite_parameters: Vec::new(),
            outputs: Vec::new(),
        })
    }

    fn rule(
        &self,
        name: &Name,
        parameters: &[ast::Parameter],
        returns: Vec<ValueType>,
        source: &ast::Pattern,
    ) -> Checked<Rule> {
        let mut body = Body::new(self);
        body.returns = returns;
        let parameters = body.parameters(parameters)?;
        let before = self.problems.borrow().len();
        let (pattern, rewrite) = body.pattern(source, true)?;
        let is_sound = self.problems.borrow().len() == before;
        if is_sound && !body.returns.is_empty() && rewrite.returns.len() != body.returns.len() {
            return Err(name.error("this rule must return what its heading says"));
        }
        let changes = source.rewrite.is_some() || !rewrite.parts.is_empty();
        let names = body.scopes[0]
            .iter()
            .map(|(name, v)| (name.clone(), v.slot))
            .collect();
        Ok(Rule {
            name: name.text.clone(),
            parameters,
            frame: body.next as usize,
            types: body.types,
            pattern,
            rewrite,
            changes,
            names,
        })
    }

    fn routine(
        &self,
        name: &Name,
        parameters: &[ast::Parameter],
        returns: &[ValueType],
        source: &[ast::Statement],
    ) -> Checked<Routine> {
        let mut body = Body::new(self);
        body.returns = returns.to_vec();
        body.parameters(parameters)?;
        let statements = body.block(source)?;
        Ok(Routine {
            name: name.text.clone(),
            parameters: parameters.len(),
            returns: body.returns,
            frame: body.next as usize,
            types: body.types,
            body: statements,
        })
    }
}

fn accepting(classes: &Classes, wanted: impl Fn(TypeId) -> bool) -> (ClassSet, Vec<TypeId>) {
    let mut bits = vec![0u64; classes.len().div_ceil(64)];
    let mut all = Vec::new();
    for class in (0..classes.len() as u16)
        .map(TypeId)
        .filter(|&c| wanted(c) && !classes[c].is_abstract)
    {
        bits[class.index() / 64] |= 1 << (class.index() % 64);
        all.push(class);
    }
    (ClassSet(bits.into()), all)
}

fn accepted_by(model: &Model, value_type: &ValueType) -> Option<(Kind, ClassSet)> {
    match value_type {
        ValueType::Node(class) => Some((
            Kind::Node,
            accepting(&model.nodes, |c| model.nodes.is_a(c, *class)).0,
        )),
        ValueType::Edge(class) => Some((
            Kind::Edge,
            accepting(&model.edges, |c| model.edges.is_a(c, *class)).0,
        )),
        _ => None,
    }
}

/// Parts of a rewrite that must be known before the rest can be checked.
struct Pieces<'a> {
    retypes: Vec<(&'a ast::Element, Slot, Kind)>,
    nodes: Vec<(&'a ast::Element, Slot)>,
    edges: Vec<(&'a ast::Element, Slot, [Option<Slot>; 2])>,
}

impl<'a> Body<'a> {
    fn new(shared: &'a Shared) -> Self {
        Self {
            shared,
            scopes: vec![HashMap::new()],
            next: 0,
            types: Vec::new(),
            sites: 0,
            uses: vec![HashMap::new()],
            kept: HashMap::new(),
            in_rewrite: false,
            in_yield: false,
            within: Vec::new(),
            levels: HashMap::new(),
            returns: Vec::new(),
        }
    }

    fn model(&self) -> &'a Model {
        &self.shared.model
    }

    fn slot(&mut self) -> Slot {
        self.next += 1;
        self.types.push(None);
        self.next - 1
    }

    fn declare(&mut self, name: &Name, value_type: Type) -> Checked<Slot> {
        let slot = self.slot();
        self.levels.insert(slot, self.within.len());
        if let Is(value_type) = &value_type {
            self.types[slot as usize] = Some(value_type.clone());
        }
        let scope = self.scopes.last_mut().expect("there is always a scope");
        match scope.insert(name.text.clone(), Variable { slot, value_type }) {
            None => Ok(slot),
            Some(_) => Err(name.error("this name is already in use here")),
        }
    }

    fn find(&self, name: &str) -> Option<&Variable> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name))
    }

    fn scoped<T>(&mut self, check: impl FnOnce(&mut Self) -> Checked<T>) -> Checked<T> {
        self.scopes.push(HashMap::new());
        self.uses.push(HashMap::new());
        let result = check(self);
        self.scopes.pop();
        self.uses.pop();
        result
    }

    /// Checks each of several things even if an earlier one is wrong, and gives the
    /// first mistake.
    fn each<T>(
        &mut self,
        items: impl Iterator<Item = T>,
        mut check: impl FnMut(&mut Self, T) -> Checked<()>,
    ) -> Checked<()> {
        let mut result = Ok(());
        for item in items {
            if let Err(problem) = check(self, item) {
                self.shared.note(&problem);
                result = result.and(Err(problem));
            }
        }
        result
    }

    fn parameters(&mut self, parameters: &[ast::Parameter]) -> Checked<Vec<Parameter>> {
        parameters
            .iter()
            .map(|parameter| {
                let value_type = self.shared.parameter_type(parameter)?;
                self.declare(parameter.name(), Is(value_type.clone()))?;
                Ok(Parameter {
                    accepts: accepted_by(self.model(), &value_type),
                })
            })
            .collect()
    }

    /// A `def`, which is null, or its type's starting value, until it is set.
    fn define(&mut self, definition: &ast::Definition) -> Checked<(Slot, Op)> {
        let value_type = self.shared.parameter_type(&definition.parameter)?;
        let value = match &definition.value {
            Some(value) => match self.expect(value, &value_type) {
                Ok(value) => value,
                Err(problem) => {
                    // What comes after can still be checked.
                    self.declare(definition.parameter.name(), Is(value_type))?;
                    return Err(problem);
                }
            },
            None => Op::Const(self.model().initial(&value_type)),
        };
        let slot = self.declare(definition.parameter.name(), Is(value_type))?;
        self.may_be_inside(&Place::Slot(slot), &value);
        Ok((slot, value))
    }

    // Patterns

    fn element(
        &mut self,
        source: &ast::Element,
        kind: Kind,
        shape: Option<Shape>,
        pattern: &mut Pattern,
    ) -> Checked<Slot> {
        let Some(class) = &source.class else {
            let name = source
                .name
                .as_ref()
                .expect("an element has a name or a class");
            let found = self
                .find(name)
                .ok_or_else(|| name.error("nothing with this name has been matched"))?;
            let fits = matches!(
                (&found.value_type, kind),
                (Is(ValueType::Node(_)), Kind::Node) | (Is(ValueType::Edge(_)), Kind::Edge)
            );
            return fits
                .then_some(found.slot)
                .ok_or_else(|| name.error("this is the wrong kind of thing to use here"));
        };
        if !source.values.is_empty() {
            return Err(source
                .at
                .error("attributes cannot be set in the pattern being matched"));
        }
        let model = self.model();
        let classes = match kind {
            Kind::Node => &model.nodes,
            Kind::Edge => &model.edges,
        };
        let mut like = None;
        let base = match &class.base {
            ClassSource::Named(name) => classes
                .find(name)
                .ok_or_else(|| name.error("there is no such class"))?,
            ClassSource::SameAs(name) => {
                let of = self
                    .find(name)
                    .ok_or_else(|| name.error("nothing with this name has been matched"))?;
                like = Some(of.slot);
                match (&of.value_type, kind) {
                    (Is(ValueType::Node(class)), Kind::Node)
                    | (Is(ValueType::Edge(class)), Kind::Edge) => *class,
                    _ => return Err(name.error("this is the wrong kind of thing to use here")),
                }
            }
            ClassSource::CloneOf => {
                return Err(source.at.error("clones can only be made in a rewrite"));
            }
        };
        let except: Vec<TypeId> = class
            .except
            .iter()
            .map(|name| {
                classes
                    .find(name)
                    .ok_or_else(|| name.error("there is no such class"))
            })
            .collect::<Checked<_>>()?;
        let direction = |c: TypeId| match shape {
            None | Some(Shape::Any) => true,
            Some(Shape::Undirected) => classes[c].direction == Direction::Undirected,
            Some(_) => classes[c].direction == Direction::Directed,
        };
        let wanted = |c| {
            classes.is_a(c, base) && direction(c) && !except.iter().any(|&e| classes.is_a(c, e))
        };
        let (accepts, classes) = accepting(classes, wanted);
        let cast_from = match &class.from[..] {
            [] => None,
            [from] => {
                let found = self
                    .find(from)
                    .ok_or_else(|| from.error("nothing with this name has been matched"))?;
                Some(found.slot)
            }
            [_, second, ..] => return Err(second.error("only a rewrite can merge things")),
        };
        let value_type = Is(match kind {
            Kind::Node => ValueType::Node(base),
            Kind::Edge => ValueType::Edge(base),
        });
        let slot = match &source.name {
            Some(name) => self.declare(name, value_type)?,
            None => self.slot(),
        };
        pattern.elements.push(Element {
            slot,
            kind,
            accepts,
            classes,
            may_equal: Vec::new(),
            cast_from,
            like,
        });
        Ok(slot)
    }

    fn path(
        &mut self,
        path: &ast::Path,
        pattern: &mut Pattern,
        mentioned: &mut Vec<(Kind, Slot)>,
    ) -> Checked<()> {
        let mut node = |body: &mut Self, element: &Option<ast::Element>, pattern: &mut Pattern| {
            let Some(element) = element else {
                return Ok(None);
            };
            let slot = body.element(element, Kind::Node, None, pattern)?;
            if element.class.is_none() {
                mentioned.push((Kind::Node, slot));
            }
            Ok(Some(slot))
        };
        let mut left = node(self, &path.first, pattern)?;
        let mut edges = Vec::new();
        for (edge, right) in &path.steps {
            let right = node(self, right, pattern)?;
            if edge.moves_left || edge.moves_right {
                return Err(edge.at.error("edges can only be moved in a rewrite"));
            }
            edges.push((edge, left, right));
            left = right;
        }
        for (edge, left, right) in edges {
            let slot = match &edge.element {
                Some(element) => {
                    let slot = self.element(element, Kind::Edge, Some(edge.shape), pattern)?;
                    if element.class.is_none() {
                        mentioned.push((Kind::Edge, slot));
                    }
                    slot
                }
                None => {
                    let (class, of) = match edge.shape {
                        Shape::Any => (0, None),
                        Shape::Undirected => (2, Some(Direction::Undirected)),
                        _ => (1, Some(Direction::Directed)),
                    };
                    let classes = &self.model().edges;
                    let (accepts, classes) = accepting(classes, |c| {
                        classes.is_a(c, TypeId(class))
                            && of.is_none_or(|d| classes[c].direction == d)
                    });
                    let slot = self.slot();
                    let element = Element {
                        slot,
                        kind: Kind::Edge,
                        accepts,
                        classes,
                        may_equal: Vec::new(),
                        cast_from: None,
                        like: None,
                    };
                    pattern.elements.push(element);
                    slot
                }
            };
            let ends = if edge.shape == Shape::Backward {
                [right, left]
            } else {
                [left, right]
            };
            let either_way = matches!(
                edge.shape,
                Shape::Any | Shape::Undirected | Shape::EitherWay
            );
            pattern.links.push(Link {
                edge: slot,
                ends,
                either_way,
            });
        }
        Ok(())
    }

    /// Checks a pattern and, if asked, its rewrite. Rewrites are left out the
    /// first time round, when only the names are wanted.
    fn pattern(
        &mut self,
        source: &ast::Pattern,
        with_rewrite: bool,
    ) -> Checked<(Pattern, Rewrite)> {
        let mut pattern = Pattern::default();
        let mut parts = Vec::new();
        let mut mentioned = Vec::new();
        let begun = self.pattern_items(
            source,
            with_rewrite,
            &mut pattern,
            &mut parts,
            &mut mentioned,
        )?;
        let mut rewrite = match &source.rewrite {
            Some(rewrite) if with_rewrite => {
                self.in_rewrite = true;
                let rewrite =
                    self.scoped(|body| body.rewrite(rewrite, &pattern, &mentioned, begun));
                self.in_rewrite = false;
                rewrite?
            }
            _ => Rewrite::default(),
        };
        for retype in rewrite
            .node_retypes
            .iter_mut()
            .chain(&mut rewrite.edge_retypes)
        {
            for &from in &retype.from {
                if self
                    .kept
                    .get(&from)
                    .is_some_and(|k| k.depth == self.scopes.len())
                    && let Some(Kept {
                        slot, used: true, ..
                    }) = self.kept.remove(&from)
                {
                    retype.keep.push((from, slot));
                }
            }
        }
        rewrite.parts = parts;
        rewrite.only_evaluates = rewrite.defines.is_empty()
            && rewrite.nodes.is_empty()
            && rewrite.node_retypes.is_empty()
            && rewrite.edge_retypes.is_empty()
            && rewrite.moves.is_empty()
            && rewrite.edges.is_empty()
            && rewrite.parts.is_empty()
            && rewrite.here.is_empty()
            && rewrite.delete.is_empty()
            && rewrite.returns.is_empty()
            && rewrite.later.is_empty();
        Ok((pattern, rewrite))
    }

    fn pattern_items(
        &mut self,
        source: &ast::Pattern,
        with_rewrite: bool,
        pattern: &mut Pattern,
        parts: &mut Vec<PartRewrite>,
        mentioned: &mut Vec<(Kind, Slot)>,
    ) -> Checked<Rewrite> {
        let items = || source.items.iter().chain(&source.late_items);
        // Elements first: conditions may come before what they mention.
        self.each(items(), |body, item| {
            match item {
                PatternItem::Path(path) => body.path(path, pattern, mentioned)?,
                PatternItem::Define(definition) => {
                    let define = body.define(definition)?;
                    pattern.defines.push(define);
                }
                _ => {}
            }
            Ok(())
        })?;
        let begun = match &source.rewrite {
            Some(rewrite) if with_rewrite => self.rewrite_variables(rewrite)?,
            _ => Rewrite::default(),
        };
        // Mistakes in these are noted, and do not get in the way of the rest.
        let _ = self.each(items(), |body, item| {
            body.pattern_item(item, with_rewrite, pattern, parts)
        });
        Ok(begun)
    }

    /// Anything in a pattern but what it declares.
    fn pattern_item(
        &mut self,
        item: &ast::PatternItem,
        with_rewrite: bool,
        pattern: &mut Pattern,
        parts: &mut Vec<PartRewrite>,
    ) -> Checked<()> {
        match item {
            PatternItem::Path(_) | PatternItem::Define(_) => {}
            PatternItem::Conditions(conditions) => {
                self.each(conditions.iter(), |body, condition| {
                    let check = body.expect(condition, &ValueType::Boolean)?;
                    split(check, &mut pattern.checks);
                    Ok(())
                })?;
            }
            PatternItem::MayCoincide(names) => {
                let slots: Vec<Slot> = names
                    .iter()
                    .map(|n| {
                        self.find(n)
                            .map(|v| v.slot)
                            .ok_or_else(|| n.error("nothing with this name has been matched"))
                    })
                    .collect::<Checked<_>>()?;
                for &slot in slots
                    .iter()
                    .filter(|&&s| !pattern.elements.iter().any(|e| e.slot == s))
                {
                    let others = slots.iter().filter(|&&s| s != slot);
                    pattern
                        .given_may_equal
                        .extend(others.map(|&other| (slot, other)));
                }
                for element in pattern
                    .elements
                    .iter_mut()
                    .filter(|e| slots.contains(&e.slot))
                {
                    element
                        .may_equal
                        .extend(slots.iter().filter(|&&s| s != element.slot));
                }
            }
            PatternItem::Nested(_, nesting @ (Nesting::Negative | Nesting::Independent), inner) => {
                let mut absent = Pattern::default();
                let mut inside = Vec::new();
                self.scoped(|body| {
                    body.pattern_items(inner, false, &mut absent, &mut Vec::new(), &mut inside)
                })?;
                inside.retain(|(_, slot)| !absent.elements.iter().any(|e| e.slot == *slot));
                let wanted = *nesting == Nesting::Independent;
                pattern.absences.push(Absence {
                    pattern: absent,
                    mentioned: inside,
                    wanted,
                });
            }
            PatternItem::Nested(_, nesting, inner) => {
                let site = self.site();
                let first = self.next;
                let (inner, rewrite) = self.scoped(|body| body.pattern(inner, with_rewrite))?;
                let slots = [first, self.next];
                let (least, most) = match nesting {
                    Nesting::Multiple => (1, None),
                    Nesting::Optional => (0, Some(1)),
                    _ => (0, None),
                };
                pattern.parts.push(Part::Iterated(Repeated {
                    site,
                    slots,
                    least,
                    most,
                    pattern: inner,
                }));
                parts.push(PartRewrite::Iterated {
                    site,
                    slots,
                    rewrite,
                });
            }
            PatternItem::Alternative(cases) => {
                let slot = self.slot();
                let mut patterns = Vec::new();
                let mut rewrites = Vec::new();
                for (_, case) in cases {
                    let (case, rewrite) = self.scoped(|body| body.pattern(case, with_rewrite))?;
                    patterns.push(case);
                    rewrites.push(rewrite);
                }
                pattern.parts.push(Part::Alternative(slot, patterns));
                parts.push(PartRewrite::Alternative(slot, rewrites));
            }
            PatternItem::Use {
                name,
                subpattern,
                arguments,
            } => {
                let number = *self
                    .shared
                    .subpatterns
                    .get(&subpattern.text)
                    .ok_or_else(|| subpattern.error("there is no pattern with this name"))?;
                let signature = &self.shared.subpattern_signatures[number].parameters;
                let site = self.site();
                if let Some(name) = name {
                    self.uses
                        .last_mut()
                        .expect("there is always a scope")
                        .insert(name.text.clone(), (site, number));
                }
                let arguments = self.arguments(subpattern, arguments, signature)?;
                pattern.parts.push(Part::Use {
                    site,
                    subpattern: number,
                    arguments,
                });
            }
            PatternItem::Yield(body) => {
                self.in_yield = true;
                let block = self.scoped(|b| b.block(body));
                self.in_yield = false;
                pattern.yields.push(block?);
            }
        }
        Ok(())
    }

    fn site(&mut self) -> u16 {
        self.sites += 1;
        self.sites - 1
    }

    // Rewrites

    /// The variables of a rewrite, which nested rewrites can also set.
    fn rewrite_variables(&mut self, source: &ast::Rewrite) -> Checked<Rewrite> {
        let mut rewrite = Rewrite::default();
        for parameter in &source.parameters {
            let value_type = self.shared.parameter_type(parameter)?;
            rewrite
                .parameters
                .push(self.declare(parameter.name(), Is(value_type))?);
        }
        for output in &source.yielded {
            let define = self.define(output)?;
            rewrite.outputs.push(define.0);
            rewrite.defines.push(define);
        }
        for item in source.items.iter().chain(&source.late_items) {
            if let RewriteItem::Define(definition) = item {
                let define = self.define(definition)?;
                rewrite.defines.push(define);
            }
        }
        // Nested rewrites are checked before this one, but run after it has retyped
        // things.
        let paths = source
            .items
            .iter()
            .chain(&source.late_items)
            .filter_map(|item| match item {
                RewriteItem::Path(path) => Some(path),
                _ => None,
            });
        for path in paths {
            let edges = path.steps.iter().map(|(edge, _)| &edge.element);
            let nodes = path.steps.iter().map(|(_, node)| node);
            let classes = nodes
                .chain(edges)
                .chain([&path.first])
                .filter_map(|element| element.as_ref()?.class.as_ref());
            for name in classes.filter(|c| is_retype(c)).flat_map(|c| &c.from) {
                if let Some(slot) = self.find(name).map(|v| v.slot) {
                    self.keep(slot, self.scopes.len());
                }
            }
        }
        Ok(rewrite)
    }

    /// From now on, rewrites read the old attributes of this.
    fn keep(&mut self, of: Slot, depth: usize) {
        if !self.kept.contains_key(&of) {
            let kept = Kept {
                slot: self.slot(),
                used: false,
                depth,
            };
            self.kept.insert(of, kept);
        }
    }

    fn rewrite(
        &mut self,
        source: &ast::Rewrite,
        pattern: &Pattern,
        mentioned: &[(Kind, Slot)],
        mut rewrite: Rewrite,
    ) -> Checked<Rewrite> {
        let items = || source.items.iter().chain(&source.late_items);
        // Name everything new, then check the values, which may mention it.
        let mut pieces = Pieces {
            retypes: Vec::new(),
            nodes: Vec::new(),
            edges: Vec::new(),
        };
        let mut kept: Vec<Slot> = Vec::new();
        self.each(items(), |body, item| match item {
            RewriteItem::Path(path) => {
                body.rewrite_path(path, &mut pieces, &mut rewrite, &mut kept)
            }
            _ => Ok(()),
        })?;
        let retyped: Vec<Slot> = rewrite
            .node_retypes
            .iter()
            .chain(&rewrite.edge_retypes)
            .flat_map(|r| r.from.clone())
            .collect();
        for &slot in &retyped {
            self.keep(slot, self.scopes.len() - 1);
        }
        let _ = self.each(pieces.retypes.into_iter(), |body, (element, slot, kind)| {
            let values = body.initial_values(element, kind)?;
            let mut retypes = rewrite
                .node_retypes
                .iter_mut()
                .chain(&mut rewrite.edge_retypes);
            let retype = retypes.find(|r| r.slot == slot);
            retype.expect("it was just added").values = values;
            Ok(())
        });
        let _ = self.each(pieces.nodes.into_iter(), |body, (element, slot)| {
            let class = body.new_class(element, Kind::Node)?;
            let values = body.initial_values(element, Kind::Node)?;
            rewrite.nodes.push(NewElement {
                slot,
                class,
                values,
                ends: [0; 2],
            });
            Ok(())
        });
        let _ = self.each(pieces.edges.into_iter(), |body, (element, slot, ends)| {
            let [Some(source), Some(target)] = ends else {
                return Err(element.at.error("a new edge needs a node at both ends"));
            };
            let class = body.new_class(element, Kind::Edge)?;
            let values = body.initial_values(element, Kind::Edge)?;
            rewrite.edges.push(NewElement {
                slot,
                class,
                values,
                ends: [source, target],
            });
            Ok(())
        });

        let _ = self.each(items(), |body, item| body.rewrite_item(item, &mut rewrite));
        if source.replaces {
            let matched = pattern
                .elements
                .iter()
                .map(|e| e.slot)
                .chain(mentioned.iter().map(|(_, slot)| *slot));
            for slot in matched {
                if !kept.contains(&slot)
                    && !retyped.contains(&slot)
                    && !rewrite.delete.contains(&slot)
                {
                    rewrite.delete.push(slot);
                }
            }
        }
        Ok(rewrite)
    }

    /// Anything in a rewrite but its elements and variables.
    fn rewrite_item(&mut self, item: &ast::RewriteItem, rewrite: &mut Rewrite) -> Checked<()> {
        match item {
            RewriteItem::Path(_) | RewriteItem::Define(_) => {}
            RewriteItem::Delete(names) => {
                for name in names {
                    let found = self
                        .find(name)
                        .ok_or_else(|| name.error("there is nothing with this name"))?;
                    if !matches!(
                        found.value_type,
                        Is(ValueType::Node(_) | ValueType::Edge(_))
                    ) {
                        return Err(name.error("only nodes and edges can be deleted"));
                    }
                    rewrite.delete.push(found.slot);
                }
            }
            RewriteItem::Evaluate { here, body, .. } => {
                let block = self.scoped(|b| b.block(body))?;
                match here {
                    true => rewrite.here.push(Here::Evaluate(block)),
                    false => rewrite.evaluate.push(block),
                }
            }
            RewriteItem::Emit { here, values, .. } => {
                let values = self.texts(values)?;
                match here {
                    true => rewrite.here.push(Here::Emit(values)),
                    false => rewrite.later.push(Later::Emit(values)),
                }
            }
            RewriteItem::Execute(_, sequence) => {
                let sequence = self.scoped(|b| b.sequence(sequence))?;
                rewrite.later.push(Later::Execute(sequence));
            }
            RewriteItem::Apply {
                name,
                arguments,
                yields,
            } => {
                let found = self.uses.iter().rev().find_map(|u| u.get(&name.text));
                let &(site, subpattern) =
                    found.ok_or_else(|| name.error("no pattern was matched under this name"))?;
                let signature = &self.shared.subpattern_signatures[subpattern];
                let arguments = self.arguments(name, arguments, &signature.rewrite_parameters)?;
                if yields.len() != signature.outputs.len() {
                    return Err(
                        name.error(format!("this yields {} values", signature.outputs.len()))
                    );
                }
                let outputs = yields
                    .iter()
                    .map(|y| {
                        self.find(y)
                            .map(|v| v.slot)
                            .ok_or_else(|| y.error("there is no variable with this name"))
                    })
                    .collect::<Checked<_>>()?;
                rewrite.here.push(Here::Apply {
                    site,
                    subpattern,
                    arguments,
                    outputs,
                });
            }
            RewriteItem::Return(at, values) => {
                let returns = self.returns.clone();
                if values.len() != returns.len() {
                    return Err(at.error(format!("this should return {} values", returns.len())));
                }
                rewrite.returns = values
                    .iter()
                    .zip(&returns)
                    .map(|(v, t)| self.expect(v, t))
                    .collect::<Checked<_>>()?;
            }
        }
        Ok(())
    }

    fn rewrite_path<'s>(
        &mut self,
        path: &'s ast::Path,
        pieces: &mut Pieces<'s>,
        rewrite: &mut Rewrite,
        kept: &mut Vec<Slot>,
    ) -> Checked<()> {
        let mut left = self.rewrite_node(&path.first, pieces, rewrite, kept)?;
        for (edge, right) in &path.steps {
            let right = self.rewrite_node(right, pieces, rewrite, kept)?;
            let ends = if edge.shape == Shape::Backward {
                [right, left]
            } else {
                [left, right]
            };
            let moves = match edge.shape {
                Shape::Backward => [edge.moves_right, edge.moves_left],
                _ => [edge.moves_left, edge.moves_right],
            };
            left = right;
            let Some(element) = &edge.element else {
                let class = if edge.shape == Shape::Undirected {
                    2
                } else {
                    1
                };
                let [Some(source), Some(target)] = ends else {
                    return Err(edge.at.error("a new edge needs a node at both ends"));
                };
                let class = NewClass::Fixed(TypeId(class));
                let slot = self.slot();
                rewrite.edges.push(NewElement {
                    slot,
                    class,
                    values: Vec::new(),
                    ends: [source, target],
                });
                continue;
            };
            let slot = match &element.class {
                None => {
                    let name = element
                        .name
                        .as_ref()
                        .expect("an element has a name or a class");
                    let found = self
                        .find(name)
                        .ok_or_else(|| name.error("there is no edge with this name"))?;
                    if !matches!(found.value_type, Is(ValueType::Edge(_))) {
                        return Err(name.error("this is not an edge"));
                    }
                    kept.push(found.slot);
                    found.slot
                }
                Some(class) if is_retype(class) => {
                    let retype = self.retype(element, class, Kind::Edge)?;
                    let slot = retype.slot;
                    pieces.retypes.push((element, slot, Kind::Edge));
                    rewrite.edge_retypes.push(retype);
                    slot
                }
                Some(_) => {
                    let value_type = self.element_type(element, Kind::Edge)?;
                    let slot = self.declare_element(element, value_type)?;
                    pieces.edges.push((element, slot, ends));
                    continue;
                }
            };
            for end in [0, 1] {
                if moves[end] {
                    let to = ends[end].ok_or_else(|| {
                        edge.at.error("there is no node here to move the edge to")
                    })?;
                    rewrite.moves.push((slot, end, to));
                }
            }
        }
        Ok(())
    }

    fn rewrite_node<'s>(
        &mut self,
        element: &'s Option<ast::Element>,
        pieces: &mut Pieces<'s>,
        rewrite: &mut Rewrite,
        kept: &mut Vec<Slot>,
    ) -> Checked<Option<Slot>> {
        let Some(element) = element else {
            return Ok(None);
        };
        let slot = match &element.class {
            None => {
                let name = element
                    .name
                    .as_ref()
                    .expect("an element has a name or a class");
                let found = self
                    .find(name)
                    .ok_or_else(|| name.error("there is no node with this name"))?;
                if !matches!(found.value_type, Is(ValueType::Node(_))) {
                    return Err(name.error("this is not a node"));
                }
                kept.push(found.slot);
                found.slot
            }
            Some(class) if is_retype(class) => {
                let retype = self.retype(element, class, Kind::Node)?;
                let slot = retype.slot;
                pieces.retypes.push((element, slot, Kind::Node));
                rewrite.node_retypes.push(retype);
                slot
            }
            Some(_) => {
                let value_type = self.element_type(element, Kind::Node)?;
                let slot = self.declare_element(element, value_type)?;
                pieces.nodes.push((element, slot));
                slot
            }
        };
        Ok(Some(slot))
    }

    fn declare_element(&mut self, element: &ast::Element, value_type: Type) -> Checked<Slot> {
        match &element.name {
            Some(name) => self.declare(name, value_type),
            None => Ok(self.slot()),
        }
    }

    fn retype(
        &mut self,
        element: &ast::Element,
        class: &ast::ElementClass,
        kind: Kind,
    ) -> Checked<Retype> {
        let from: Vec<Slot> = class
            .from
            .iter()
            .map(|n| {
                self.find(n)
                    .map(|v| v.slot)
                    .ok_or_else(|| n.error("there is nothing with this name"))
            })
            .collect::<Checked<_>>()?;
        if kind == Kind::Edge && from.len() > 1 {
            return Err(element.at.error("edges cannot be merged"));
        }
        let new = self.new_class(element, kind)?;
        let value_type = self.element_type(element, kind)?;
        let slot = self.declare_element(element, value_type)?;
        Ok(Retype {
            slot,
            from,
            class: new,
            values: Vec::new(),
            keep: Vec::new(),
        })
    }

    /// The class a new element is sure to have at least.
    fn element_type(&self, element: &ast::Element, kind: Kind) -> Checked<Type> {
        let class = element.class.as_ref().expect("only new elements get here");
        let known = |name: &Name| {
            let found = self
                .find(name)
                .ok_or_else(|| name.error("there is nothing with this name"))?;
            Ok(found.value_type.clone())
        };
        match &class.base {
            ClassSource::SameAs(name) => known(name),
            ClassSource::CloneOf => match &class.from[..] {
                [name] => known(name),
                _ => Err(element.at.error("a clone is made from one thing")),
            },
            ClassSource::Named(name) => match kind {
                Kind::Node => self
                    .model()
                    .nodes
                    .find(name)
                    .map(|c| Is(ValueType::Node(c))),
                Kind::Edge => self
                    .model()
                    .edges
                    .find(name)
                    .map(|c| Is(ValueType::Edge(c))),
            }
            .ok_or_else(|| name.error("there is no such class")),
        }
    }

    fn new_class(&self, element: &ast::Element, kind: Kind) -> Checked<NewClass> {
        let class = element.class.as_ref().expect("only new elements get here");
        if let Some(except) = class.except.first() {
            return Err(except.error("a new element has one definite class"));
        }
        let of = |name: &Name| {
            self.find(name)
                .map(|v| v.slot)
                .ok_or_else(|| name.error("there is nothing with this name"))
        };
        Ok(match (&class.base, self.element_type(element, kind)?) {
            (ClassSource::SameAs(name), _) => NewClass::Like(of(name)?),
            (ClassSource::CloneOf, _) => NewClass::CloneOf(of(&class.from[0])?),
            (ClassSource::Named(name), Is(ValueType::Node(class)))
                if self.model().nodes[class].is_abstract =>
            {
                return Err(name.error("this class is abstract"));
            }
            (ClassSource::Named(name), Is(ValueType::Edge(class)))
                if self.model().edges[class].is_abstract =>
            {
                return Err(name.error("this class is abstract"));
            }
            (_, Is(ValueType::Node(class) | ValueType::Edge(class))) => NewClass::Fixed(class),
            _ => {
                return Err(element
                    .at
                    .error("this is the wrong kind of thing to use here"));
            }
        })
    }

    fn initial_values(&mut self, element: &ast::Element, kind: Kind) -> Checked<Vec<(u32, Op)>> {
        let value_type = self.element_type(element, kind)?;
        self.attribute_values(&element.values, &value_type)
    }

    fn attribute_values(
        &mut self,
        values: &[(Name, ast::Expr)],
        of: &Type,
    ) -> Checked<Vec<(u32, Op)>> {
        let model = self.model();
        let class = match of {
            Is(ValueType::Node(class)) => &model.nodes[*class],
            Is(ValueType::Edge(class)) => &model.edges[*class],
            Is(ValueType::Object(class)) => &model.objects[*class],
            _ => unreachable!("only elements and objects have attributes"),
        };
        values
            .iter()
            // `$` names an element for display, which Winter does not do yet.
            .filter(|(name, _)| &*name.text != "$")
            .map(|(name, value)| {
                let attribute = class
                    .attribute(name)
                    .ok_or_else(|| name.error("there is no such attribute"))?;
                Ok((
                    attribute.slot as u32,
                    self.expect(value, &attribute.value_type)?,
                ))
            })
            .collect()
    }

    // Statements

    fn block(&mut self, statements: &[ast::Statement]) -> Checked<Vec<Statement>> {
        let mut checked = Vec::with_capacity(statements.len());
        for statement in statements {
            match self.statement(statement) {
                Ok(statement) => checked.push(statement),
                Err(problem) => {
                    self.shared.note(&problem);
                    if self.lacks_names(statement) {
                        return Err(problem);
                    }
                }
            }
        }
        Ok(checked)
    }

    /// Whether a statement failed before declaring what later ones may rely on.
    fn lacks_names(&self, statement: &ast::Statement) -> bool {
        let is_known = |definition: &ast::Definition| {
            let name = &definition.parameter.name().text;
            self.scopes.last().is_some_and(|s| s.contains_key(name))
        };
        match statement {
            ast::Statement::Define(definition) => !is_known(definition),
            ast::Statement::Call { targets, .. } => targets.iter().any(|target| match target {
                ast::Target::Define(definition) => !is_known(definition),
                ast::Target::Existing(_) => false,
            }),
            _ => false,
        }
    }

    fn loop_variable(&mut self, variable: &ast::Variable, value_type: Type) -> Checked<Slot> {
        self.declare(&variable.name, value_type)
    }

    fn statement(&mut self, statement: &ast::Statement) -> Checked<Statement> {
        use ast::Statement as S;
        let checked = match statement {
            S::Define(definition) => {
                let (slot, value) = self.define(definition)?;
                Statement::Set(Place::Slot(slot), value)
            }
            S::Assign { target, value, .. } => {
                let (place, value_type) = self.place(target)?;
                let value = self.expect(value, &value_type)?;
                self.now_set(&place);
                self.may_be_inside(&place, &value);
                Statement::Set(place, value)
            }
            S::Call { targets, call } => self.call(targets, call)?,
            S::If {
                condition,
                then,
                otherwise,
            } => Statement::If(
                self.expect(condition, &ValueType::Boolean)?,
                self.scoped(|b| b.block(then))?,
                self.scoped(|b| b.block(otherwise))?,
            ),
            S::ForRange {
                variable,
                from,
                to,
                body,
            } => {
                let (from, to) = (
                    self.expect(from, &ValueType::Int)?,
                    self.expect(to, &ValueType::Int)?,
                );
                self.scoped(|b| {
                    let slot = b.loop_variable(variable, Is(ValueType::Int))?;
                    Ok(Statement::ForRange(slot, from, to, b.block(body)?))
                })?
            }
            S::ForEach {
                variable,
                container,
                body,
            } => {
                let (container, slot_type) = self.container(container, variable)?;
                self.scoped(|b| {
                    let slot = b.loop_variable(variable, slot_type)?;
                    Ok(Statement::ForEach(slot, container, b.block(body)?))
                })?
            }
            S::While { condition, body } => Statement::While(
                self.expect(condition, &ValueType::Boolean)?,
                self.scoped(|b| b.block(body))?,
            ),
            S::Break(_) => Statement::Break,
            S::Continue(_) => Statement::Continue,
            S::Return(at, values) => {
                let returns = self.returns.clone();
                if values.len() != returns.len() {
                    return Err(at.error(format!("this should return {} values", returns.len())));
                }
                let values = values.iter().zip(&returns).map(|(v, t)| self.expect(v, t));
                Statement::Return(values.collect::<Checked<_>>()?)
            }
            S::Execute(_, sequence) => Statement::Execute(self.scoped(|b| b.sequence(sequence))?),
        };
        if self.in_yield
            && let Some(at) = changes_more(statement, &checked)
        {
            return Err(at.error("a yield can only set variables, not change the graph"));
        }
        Ok(checked)
    }

    /// Notes that a variable holds something of the graph being worked in here.
    fn now_set(&mut self, place: &Place) {
        if let Place::Slot(slot) = place {
            self.levels.insert(*slot, self.within.len());
        }
    }

    /// What is remembered in an attribute or a global variable may be of any graph,
    /// and a variable is the way to take it into the one it is of.
    fn may_be_inside(&mut self, place: &Place, value: &Op) {
        if let Place::Slot(slot) = place
            && let Op::Global(_)
            | Op::NodeAttribute(..)
            | Op::EdgeAttribute(..)
            | Op::ObjectAttribute(..) = value
        {
            self.levels.insert(*slot, usize::MAX);
        }
    }

    fn container(
        &mut self,
        container: &ast::Expr,
        variable: &ast::Variable,
    ) -> Checked<(Op, Type)> {
        let (op, value_type) = self.expr(container)?;
        let Is(ValueType::Array(item)) = value_type else {
            return Err(container.at.error("this is not something to loop over"));
        };
        let declared = self.model().value_type(&variable.value_type)?;
        if !self.suits(&Is(*item), &declared) {
            return Err(variable
                .name
                .error("this type does not suit what is being looped over"));
        }
        Ok((op, Is(declared)))
    }

    fn call(&mut self, targets: &[ast::Target], call: &ast::Expr) -> Checked<Statement> {
        let places = |body: &mut Self, returns: &[ValueType]| -> Checked<Vec<Place>> {
            if !targets.is_empty() && targets.len() != returns.len() {
                return Err(call
                    .at
                    .error(format!("this gives {} values", returns.len())));
            }
            targets
                .iter()
                .zip(returns)
                .map(|(target, given)| {
                    let (place, value_type) = match target {
                        ast::Target::Define(definition) => {
                            let value_type = body.shared.parameter_type(&definition.parameter)?;
                            let slot =
                                body.declare(definition.parameter.name(), Is(value_type.clone()))?;
                            (Place::Slot(slot), value_type)
                        }
                        ast::Target::Existing(target) => {
                            let (place, value_type) = body.place(target)?;
                            body.now_set(&place);
                            (place, value_type)
                        }
                    };
                    match body.suits(&Is(given.clone()), &value_type) {
                        true => Ok(place),
                        false => Err(call.at.error("the types of the results do not match")),
                    }
                })
                .collect()
        };
        match &call.kind {
            ExprKind::Method(object, name, arguments) => {
                let (place, value_type) = self.place(object)?;
                let ValueType::Array(item) = value_type else {
                    return Err(name.error("only arrays can be changed this way"));
                };
                let (change, wanted): (_, Vec<ValueType>) = match (&*name.text, arguments.len()) {
                    ("add" | "push", 1) => (ArrayChange::Add, vec![*item]),
                    ("addAll", 1) => (ArrayChange::AddAll, vec![ValueType::Array(item)]),
                    ("rem" | "pop", 0) => (ArrayChange::Remove, vec![]),
                    ("rem", 1) => (ArrayChange::Remove, vec![ValueType::Int]),
                    ("clear", 0) => (ArrayChange::Clear, vec![]),
                    _ => return Err(name.error("arrays have no such procedure")),
                };
                let arguments = self.arguments(name, arguments, &wanted)?;
                Ok(Statement::ChangeArray(change, place, arguments))
            }
            ExprKind::Call(name, arguments) => {
                if let Some(&number) = self.shared.procedures.get(&name.text) {
                    let signature = &self.shared.procedure_signatures[number];
                    let arguments = self.arguments(name, arguments, &signature.parameters)?;
                    return Ok(Statement::Call(
                        number,
                        arguments,
                        places(self, &signature.returns)?,
                    ));
                }
                if &*name.text == "emit" {
                    return Ok(Statement::Change(
                        Change::Emit,
                        self.texts(arguments)?,
                        Vec::new(),
                    ));
                }
                let mut ops = Vec::new();
                let mut types = Vec::new();
                for argument in arguments {
                    let (op, value_type) = self.expr(argument)?;
                    ops.push(op);
                    types.push(value_type);
                }
                let node = |i: usize| matches!(types[i], Is(ValueType::Node(_)));
                let edge = |i: usize| matches!(types[i], Is(ValueType::Edge(_)));
                let class = |i: usize| match (&types[i], &ops[i]) {
                    (Type::NodeClass, Op::Const(Value::NodeType(class))) => {
                        Some(ValueType::Node(*class))
                    }
                    (Type::EdgeClass, Op::Const(Value::EdgeType(class))) => {
                        Some(ValueType::Edge(*class))
                    }
                    (Type::NodeClass, _) => Some(ValueType::Node(TypeId(0))),
                    (Type::EdgeClass, _) => Some(ValueType::Edge(TypeId(0))),
                    _ => None,
                };
                let (change, returns) = match (&*name.text, ops.len()) {
                    ("add", 1) if types[0] == Type::NodeClass => (Change::AddNode, class(0)),
                    ("add", 3) if types[0] == Type::EdgeClass && node(1) && node(2) => {
                        (Change::AddEdge, class(0))
                    }
                    ("rem" | "delete", 1) if node(0) || edge(0) => (Change::Remove, None),
                    ("retype", 2) if node(0) && types[1] == Type::NodeClass => {
                        (Change::RetypeNode, class(1))
                    }
                    ("retype", 2) if edge(0) && types[1] == Type::EdgeClass => {
                        (Change::RetypeEdge, class(1))
                    }
                    ("redirectSource", 2) if edge(0) && node(1) => (Change::SetSource, None),
                    ("redirectTarget", 2) if edge(0) && node(1) => (Change::SetTarget, None),
                    ("clone", 1) if node(0) => {
                        let Is(kind) = types[0].clone() else {
                            unreachable!()
                        };
                        (Change::CloneNode, Some(kind))
                    }
                    _ => {
                        return Err(name.error(
                            "there is no procedure with this name that takes these arguments",
                        ));
                    }
                };
                let places = places(self, returns.as_slice())?;
                Ok(Statement::Change(change, ops, places))
            }
            _ => Err(call.at.error("expected a procedure call")),
        }
    }

    fn place(&mut self, target: &ast::Expr) -> Checked<(Place, ValueType)> {
        Ok(match &target.kind {
            ExprKind::Name(name) => {
                let found = self
                    .find(name)
                    .ok_or_else(|| name.error("there is no variable with this name"))?;
                match &found.value_type {
                    Is(value_type) => (Place::Slot(found.slot), value_type.clone()),
                    _ => return Err(name.error("this cannot be changed")),
                }
            }
            ExprKind::Global(name) => {
                let found = self.shared.globals.get(&name.text);
                let (number, value_type) =
                    found.ok_or_else(|| name.error("there is no such global variable"))?;
                (Place::Global(*number), value_type.clone())
            }
            ExprKind::Attribute(of, name) => {
                let (of_op, of_type) = self.expr(of)?;
                let (slot, value_type) = self.attribute(&of_type, name)?;
                let place = match of_type {
                    Is(ValueType::Node(_)) => Place::NodeAttribute(of_op, slot),
                    Is(ValueType::Edge(_)) => Place::EdgeAttribute(of_op, slot),
                    _ => Place::ObjectAttribute(of_op, slot),
                };
                (place, value_type)
            }
            ExprKind::Index(of, index) => {
                let (place, value_type) = self.place(of)?;
                let ValueType::Array(item) = value_type else {
                    return Err(of.at.error("this is not an array"));
                };
                (
                    Place::Index(place.into(), self.expect(index, &ValueType::Int)?),
                    *item,
                )
            }
            _ => return Err(target.at.error("this is not something that can be changed")),
        })
    }

    // Expressions

    /// Whether a value of one type can go where another is wanted.
    fn suits(&self, given: &Type, wanted: &ValueType) -> bool {
        let model = self.model();
        match (given, wanted) {
            (
                Type::Null,
                ValueType::String
                | ValueType::Node(_)
                | ValueType::Edge(_)
                | ValueType::Object(_)
                | ValueType::Graph,
            ) => true,
            (Is(ValueType::Node(a)), ValueType::Node(b)) => model.nodes.is_a(*a, *b),
            (Is(ValueType::Edge(a)), ValueType::Edge(b)) => model.edges.is_a(*a, *b),
            (Is(ValueType::Object(a)), ValueType::Object(b)) => model.objects.is_a(*a, *b),
            (Is(ValueType::Array(a)), ValueType::Array(b)) => self.suits(&Is((**a).clone()), b),
            (Is(given), wanted) => given == wanted,
            _ => false,
        }
    }

    fn expect(&mut self, source: &ast::Expr, wanted: &ValueType) -> Checked<Op> {
        let (op, given) = self.expr(source)?;
        self.convert(op, given, wanted, &source.at)
    }

    fn convert(&self, op: Op, given: Type, wanted: &ValueType, at: &Position) -> Checked<Op> {
        match (&given, wanted) {
            _ if self.suits(&given, wanted) => Ok(op),
            (Is(ValueType::Int | ValueType::Enum(_)), ValueType::Double) => {
                Ok(Op::ToDouble(op.into()))
            }
            (Is(ValueType::Enum(_)), ValueType::Int) => Ok(Op::ToInt(op.into())),
            (Is(_), ValueType::String) => Ok(Op::ToText(op.into())),
            _ => Err(at.error(format!(
                "expected {}, found {}",
                self.describe(&Is(wanted.clone())),
                self.describe(&given)
            ))),
        }
    }

    fn describe(&self, value_type: &Type) -> String {
        let model = self.model();
        match value_type {
            Type::Null => "null".into(),
            Type::NodeClass | Type::EdgeClass => "a class".into(),
            Type::Match(_) => "a match".into(),
            Is(value_type) => match value_type {
                ValueType::Boolean => "boolean".into(),
                ValueType::Int => "int".into(),
                ValueType::Double => "double".into(),
                ValueType::String => "string".into(),
                ValueType::Enum(id) => model.enums[usize::from(*id)].name.clone(),
                ValueType::Node(class) => model.nodes[*class].name.clone(),
                ValueType::Edge(class) => model.edges[*class].name.clone(),
                ValueType::Object(class) => model.objects[*class].name.clone(),
                ValueType::Graph => "graph".into(),
                ValueType::Array(item) => {
                    format!("array<{}>", self.describe(&Is((**item).clone())))
                }
            },
        }
    }

    fn arguments(
        &mut self,
        name: &Name,
        arguments: &[ast::Expr],
        wanted: &[ValueType],
    ) -> Checked<Vec<Op>> {
        if arguments.len() != wanted.len() {
            return Err(name.error(format!(
                "this takes {} arguments, not {}",
                wanted.len(),
                arguments.len()
            )));
        }
        arguments
            .iter()
            .zip(wanted)
            .map(|(a, w)| self.expect(a, w))
            .collect()
    }

    fn texts(&mut self, values: &[ast::Expr]) -> Checked<Vec<Op>> {
        values
            .iter()
            .map(|v| Ok(Op::ToText(self.expr(v)?.0.into())))
            .collect()
    }

    fn attribute(&self, of: &Type, name: &Name) -> Checked<(u32, ValueType)> {
        let model = self.model();
        let class = match of {
            Is(ValueType::Node(class)) => &model.nodes[*class],
            Is(ValueType::Edge(class)) => &model.edges[*class],
            Is(ValueType::Object(class)) => &model.objects[*class],
            _ => return Err(name.error(format!("{} has no attributes", self.describe(of)))),
        };
        let found = class
            .attribute(name)
            .ok_or_else(|| name.error(format!("{} has no such attribute", class.name)))?;
        Ok((found.slot as u32, found.value_type.clone()))
    }

    fn expr(&mut self, source: &ast::Expr) -> Checked<(Op, Type)> {
        let (op, value_type) = self.expr_from_anywhere(source)?;
        match self.outside(&op, &value_type) {
            None => Ok((op, value_type)),
            Some(_) => Err(source.at.error(
                "this belongs to the graph outside: take what is needed from it before going in",
            )),
        }
    }

    /// For something that belongs to a graph outside the one being worked in, how
    /// many are around that one. In here, its number stands for something else.
    fn outside(&self, op: &Op, value_type: &Type) -> Option<usize> {
        fn belongs(value_type: &ValueType) -> bool {
            match value_type {
                ValueType::Node(_)
                | ValueType::Edge(_)
                | ValueType::Object(_)
                | ValueType::Graph => true,
                ValueType::Array(item) => belongs(item),
                _ => false,
            }
        }
        let from = match op {
            // What was matched or kept is read by its place.
            Op::Index(of, _) => of,
            op => op,
        };
        let (Op::Slot(slot), Is(value_type)) = (from, value_type) else {
            return None;
        };
        let level = self.levels.get(slot).copied().unwrap_or(0);
        (level < self.within.len() && belongs(value_type)).then_some(level)
    }

    /// As `expr`, but may give something from outside the graph being worked in.
    fn expr_from_anywhere(&mut self, source: &ast::Expr) -> Checked<(Op, Type)> {
        let at = &source.at;
        Ok(match &source.kind {
            ExprKind::Literal(literal) => match literal {
                Literal::Null => (Op::Const(Value::Null), Type::Null),
                Literal::Boolean(b) => (Op::Const((*b).into()), Is(ValueType::Boolean)),
                Literal::Int(i) => (Op::Const((*i).into()), Is(ValueType::Int)),
                Literal::Double(d) => (Op::Const((*d).into()), Is(ValueType::Double)),
                Literal::String(s) => (Op::Const((&**s).into()), Is(ValueType::String)),
            },
            ExprKind::Name(name) => {
                if let Some(found) = self.find(name) {
                    return Ok((Op::Slot(found.slot), found.value_type.clone()));
                }
                let model = self.model();
                if let Some(class) = model.nodes.find(name) {
                    (Op::Const(Value::NodeType(class)), Type::NodeClass)
                } else if let Some(class) = model.edges.find(name) {
                    (Op::Const(Value::EdgeType(class)), Type::EdgeClass)
                } else {
                    return Err(name.error("there is nothing with this name"));
                }
            }
            ExprKind::Global(name) => {
                let found = self.shared.globals.get(&name.text);
                let (number, value_type) =
                    found.ok_or_else(|| name.error("there is no such global variable"))?;
                (Op::Global(*number), Is(value_type.clone()))
            }
            ExprKind::EnumItem(name, item) => {
                let value = self
                    .model()
                    .enum_item(name, item)
                    .ok_or_else(|| item.error("there is no such enum item"))?;
                let Value::Enum(id, _) = value else {
                    unreachable!("enum items are enum values")
                };
                (Op::Const(value), Is(ValueType::Enum(id)))
            }
            ExprKind::Attribute(of, name) => {
                let (op, of_type) = self.expr_from_anywhere(of)?;
                if let Type::Match(rule) = of_type {
                    let names = self
                        .shared
                        .matches
                        .get(rule)
                        .expect("patterns are checked first");
                    let found = names
                        .get(&name.text)
                        .ok_or_else(|| name.error("the rule matches nothing with this name"))?;
                    let index = Op::Const(Value::Int(found.slot as i32));
                    return Ok((Op::Index(op.into(), index.into()), found.value_type.clone()));
                }
                let (slot, value_type) = self.attribute(&of_type, name)?;
                // After a retype, the old name still has the old values.
                let kept = match op {
                    Op::Slot(element) if self.in_rewrite => self.kept.get_mut(&element),
                    _ => None,
                };
                let keep = if let Some(kept) = kept {
                    kept.used = true;
                    Some(kept.slot)
                } else {
                    self.outside(&op, &of_type)
                        .map(|level| self.keep_outside(level, &op))
                };
                if let Some(keep) = keep {
                    let index = Op::Const(Value::Int(slot as i32));
                    return Ok((
                        Op::Index(Op::Slot(keep).into(), index.into()),
                        Is(value_type),
                    ));
                }
                let op = match of_type {
                    Is(ValueType::Node(_)) => Op::NodeAttribute(op.into(), slot),
                    Is(ValueType::Edge(_)) => Op::EdgeAttribute(op.into(), slot),
                    _ => Op::ObjectAttribute(op.into(), slot),
                };
                (op, Is(value_type))
            }
            ExprKind::Index(of, index) => {
                let (op, value_type) = self.expr(of)?;
                let Is(ValueType::Array(item)) = value_type else {
                    return Err(of.at.error("this is not an array"));
                };
                (
                    Op::Index(op.into(), self.expect(index, &ValueType::Int)?.into()),
                    Is(*item),
                )
            }
            ExprKind::New(name, values) => {
                let class = self
                    .model()
                    .objects
                    .find(name)
                    .ok_or_else(|| name.error("there is no such class"))?;
                let value_type = Is(ValueType::Object(class));
                (
                    Op::New(class, self.attribute_values(values, &value_type)?),
                    value_type,
                )
            }
            ExprKind::Array(item, items) => {
                let item = self.model().value_type(item)?;
                let items = items
                    .iter()
                    .map(|i| self.expect(i, &item))
                    .collect::<Checked<_>>()?;
                (Op::Array(items), Is(ValueType::Array(item.into())))
            }
            ExprKind::Cast(to, value) => {
                let to = self.model().value_type(to)?;
                let (op, given) = self.expr(value)?;
                let op = match (&given, &to) {
                    (Is(given), to) if given == to => op,
                    (Is(ValueType::Int | ValueType::Enum(_)), ValueType::Double) => {
                        Op::ToDouble(op.into())
                    }
                    (Is(ValueType::Double | ValueType::Enum(_)), ValueType::Int) => {
                        Op::ToInt(op.into())
                    }
                    (_, ValueType::String) => Op::ToText(op.into()),
                    _ => {
                        return Err(
                            at.error(format!("{} cannot be cast to this", self.describe(&given)))
                        );
                    }
                };
                (op, Is(to))
            }
            ExprKind::Unary(operator, value) => {
                let (op, given) = self.expr(value)?;
                match (operator, &given) {
                    (Unary::Not, Is(ValueType::Boolean)) => (Op::Not(op.into()), given),
                    (Unary::Negate, Is(ValueType::Int | ValueType::Double)) => {
                        (Op::Negate(op.into()), given)
                    }
                    _ => {
                        return Err(
                            at.error(format!("this cannot be done to {}", self.describe(&given)))
                        );
                    }
                }
            }
            ExprKind::Choose(condition, yes, no) => {
                let condition = self.expect(condition, &ValueType::Boolean)?;
                let (yes, yes_type) = self.expr(yes)?;
                let (no, no_type) = self.expr(no)?;
                let (yes, no, value_type) = self.common(yes, yes_type, no, no_type, at)?;
                (
                    Op::Choose(condition.into(), yes.into(), no.into()),
                    value_type,
                )
            }
            ExprKind::Binary(operator, a, b) => self.binary(*operator, a, b, at)?,
            ExprKind::Method(of, name, arguments) => {
                let (op, value_type) = self.expr(of)?;
                let (builtin, wanted, returns) = match (&value_type, &*name.text) {
                    (Is(ValueType::Array(_)), "size") => (Builtin::Size, None, ValueType::Int),
                    (Is(ValueType::Array(_)), "empty") => {
                        (Builtin::Empty, None, ValueType::Boolean)
                    }
                    (Is(ValueType::Array(item)), "peek") if arguments.is_empty() => {
                        (Builtin::Peek, None, (**item).clone())
                    }
                    (Is(ValueType::Array(item)), "indexOf") => {
                        (Builtin::IndexOf, Some((**item).clone()), ValueType::Int)
                    }
                    (Is(ValueType::String), "length") => (Builtin::Size, None, ValueType::Int),
                    _ => {
                        return Err(name.error(format!(
                            "{} has no such function",
                            self.describe(&value_type)
                        )));
                    }
                };
                let mut ops = vec![op];
                ops.extend(self.arguments(name, arguments, wanted.as_slice())?);
                (Op::Builtin(builtin, ops), Is(returns))
            }
            ExprKind::Call(name, arguments) => self.function(name, arguments)?,
        })
    }

    /// Where to find the attributes of something outside the graph being worked in.
    fn keep_outside(&mut self, level: usize, of: &Op) -> Slot {
        let same = |op: &Op| matches!((op, of), (Op::Slot(a), Op::Slot(b)) if a == b);
        if let Some((_, slot)) = self.within[level].iter().find(|(op, _)| same(op)) {
            return *slot;
        }
        let slot = self.slot();
        self.levels.insert(slot, level);
        self.within[level].push((of.clone(), slot));
        slot
    }

    /// Brings two values to one type.
    fn common(
        &self,
        a: Op,
        a_type: Type,
        b: Op,
        b_type: Type,
        at: &Position,
    ) -> Checked<(Op, Op, Type)> {
        if let Is(wanted) = &a_type
            && let Ok(b) = self.convert(b.clone(), b_type.clone(), wanted, at)
            && !(*wanted == ValueType::Int && b_type == Is(ValueType::Double))
        {
            return Ok((a, b, a_type));
        }
        let Is(wanted) = &b_type else {
            return Err(at.error("these have different types"));
        };
        Ok((self.convert(a, a_type, wanted, at)?, b, b_type))
    }

    fn binary(
        &mut self,
        operator: Binary,
        a: &ast::Expr,
        b: &ast::Expr,
        at: &Position,
    ) -> Checked<(Op, Type)> {
        let boolean = Is(ValueType::Boolean);
        if let Binary::And | Binary::Or | Binary::BitAnd | Binary::BitOr = operator {
            let a = self.expect(a, &ValueType::Boolean)?.into();
            let b = self.expect(b, &ValueType::Boolean)?.into();
            let op = match operator {
                Binary::And | Binary::BitAnd => Op::And(a, b),
                _ => Op::Or(a, b),
            };
            return Ok((op, boolean));
        }
        // Whether something is null can be asked wherever it is from.
        let is_null = |e: &ast::Expr| matches!(e.kind, ExprKind::Literal(Literal::Null));
        let (a, a_type) = match is_null(b) {
            true => self.expr_from_anywhere(a)?,
            false => self.expr(a)?,
        };
        let (b, b_type) = match a_type {
            Type::Null => self.expr_from_anywhere(b)?,
            _ => self.expr(b)?,
        };
        if operator == Binary::In {
            let Is(ValueType::Array(item)) = &b_type else {
                return Err(at.error("the right side of 'in' must be an array"));
            };
            let a = self.convert(a, a_type, item, at)?;
            return Ok((Op::In(a.into(), b.into()), boolean));
        }
        let compare = match operator {
            Binary::Less => Some(Compare::Less),
            Binary::LessEqual => Some(Compare::LessEqual),
            Binary::Greater => Some(Compare::Greater),
            Binary::GreaterEqual => Some(Compare::GreaterEqual),
            _ => None,
        };
        let classes = match (&a_type, &b_type) {
            (Type::NodeClass, Type::NodeClass) => Some(Kind::Node),
            (Type::EdgeClass, Type::EdgeClass) => Some(Kind::Edge),
            _ => None,
        };
        if let Some(kind) = classes {
            let (a, b) = (a.into(), b.into());
            let op = match (operator, compare) {
                (Binary::Equal, _) => Op::Equal(a, b),
                (Binary::NotEqual, _) => Op::NotEqual(a, b),
                (_, Some(compare)) => Op::Derives(compare, kind, a, b),
                _ => return Err(at.error("this cannot be done to classes")),
            };
            return Ok((op, boolean));
        }
        if a_type == Is(ValueType::Graph) && b_type == Is(ValueType::Graph) {
            return Err(at.error("Winter does not support comparing graphs yet"));
        }
        if let Binary::Equal | Binary::NotEqual = operator {
            // Two elements can be compared if either could be the other.
            let related = match (&a_type, &b_type) {
                (Is(a), Is(b)) => self.suits(&a_type, b) || self.suits(&b_type, a),
                (Type::Null, Type::Null) => true,
                (Type::Null, other) | (other, Type::Null) => {
                    matches!(other, Is(ValueType::Array(_)))
                        || matches!(other, Is(w) if self.suits(&Type::Null, w))
                }
                _ => false,
            };
            let (a, b) = if related {
                (a, b)
            } else {
                let (a, b, _) = self.common(a, a_type, b, b_type, at)?;
                (a, b)
            };
            let op = match operator {
                Binary::Equal => Op::Equal(a.into(), b.into()),
                _ => Op::NotEqual(a.into(), b.into()),
            };
            return Ok((op, boolean));
        }
        let text = Is(ValueType::String);
        if operator == Binary::Add && (a_type == text || b_type == text) {
            let a = self.convert(a, a_type, &ValueType::String, at)?;
            let b = self.convert(b, b_type, &ValueType::String, at)?;
            return Ok((Op::Concatenate(a.into(), b.into()), text));
        }
        let number = |t: &Type| {
            matches!(
                t,
                Is(ValueType::Int | ValueType::Double | ValueType::Enum(_))
            )
        };
        if !number(&a_type) || !number(&b_type) {
            let problem = format!(
                "this cannot be done to {} and {}",
                self.describe(&a_type),
                self.describe(&b_type)
            );
            return Err(at.error(problem));
        }
        let double = Is(ValueType::Double);
        let wanted = if a_type == double || b_type == double {
            ValueType::Double
        } else {
            ValueType::Int
        };
        let a = self.convert(a, a_type, &wanted, at)?.into();
        let b = self.convert(b, b_type, &wanted, at)?.into();
        if let Some(compare) = compare {
            let op = match wanted {
                ValueType::Double => Op::CompareDoubles(compare, a, b),
                _ => Op::Compare(compare, a, b),
            };
            return Ok((op, boolean));
        }
        let arithmetic = match operator {
            Binary::Add => Arithmetic::Add,
            Binary::Subtract => Arithmetic::Subtract,
            Binary::Multiply => Arithmetic::Multiply,
            Binary::Divide => Arithmetic::Divide,
            Binary::Remainder => Arithmetic::Remainder,
            _ => return Err(at.error("Winter does not support this operator yet")),
        };
        let op = match wanted {
            ValueType::Double => Op::DoubleArithmetic(arithmetic, a, b),
            _ => Op::Arithmetic(arithmetic, a, b),
        };
        Ok((op, Is(wanted)))
    }

    fn function(&mut self, name: &Name, arguments: &[ast::Expr]) -> Checked<(Op, Type)> {
        if let Some(&number) = self.shared.functions.get(&name.text) {
            let signature = &self.shared.function_signatures[number];
            let arguments = self.arguments(name, arguments, &signature.parameters)?;
            return Ok((
                Op::Call(number, arguments),
                Is(signature.returns[0].clone()),
            ));
        }
        use Builtin as B;
        use ValueType::{Boolean, Double, Int};
        if &*name.text == "typeof" {
            let [value] = arguments else {
                return Err(name.error("this takes 1 argument"));
            };
            let (op, value_type) = self.expr(value)?;
            let class = match value_type {
                Is(ValueType::Node(_)) => Type::NodeClass,
                Is(ValueType::Edge(_)) => Type::EdgeClass,
                _ => {
                    return Err(value
                        .at
                        .error("only nodes and edges have a class to ask for"));
                }
            };
            return Ok((Op::TypeOf(op.into()), class));
        }
        if &*name.text == "copy" {
            let [of] = arguments else {
                return Err(name.error("this takes 1 argument"));
            };
            let of = match &of.kind {
                ExprKind::Name(this) if &*this.text == "this" => None,
                _ => Some(self.expect(of, &ValueType::Graph)?.into()),
            };
            return Ok((Op::CopyGraph(of), Is(ValueType::Graph)));
        }
        let any_node = ValueType::Node(TypeId(0));
        let any_edge = ValueType::Edge(TypeId(0));
        let array = |item: ValueType| ValueType::Array(item.into());
        // Functions about a node's surroundings, which can be told which edge
        // and node classes to consider.
        let around = |prefix: &str| {
            let rest = name.text.strip_prefix(prefix)?;
            match rest {
                "Outgoing" => Some(Way::Out),
                "Incoming" => Some(Way::In),
                "" | "Incident" => Some(Way::Both),
                _ => None,
            }
        };
        let surroundings = if let Some(way) = around("isReachable") {
            Some((B::Reachable(way), 2, Boolean))
        } else if let Some(way) = around("count") {
            Some((B::Count(way), 1, Int))
        } else if let Some(way) = around("adjacent") {
            Some((B::Adjacent(way), 1, array(any_node.clone())))
        } else {
            match &*name.text {
                "outgoing" => Some((B::Edges(Way::Out), 1, array(any_edge.clone()))),
                "incoming" => Some((B::Edges(Way::In), 1, array(any_edge.clone()))),
                "incident" => Some((B::Edges(Way::Both), 1, array(any_edge.clone()))),
                _ => None,
            }
        };
        if let Some((builtin, nodes, returns)) = surroundings {
            if arguments.len() < nodes || arguments.len() > nodes + 2 {
                return Err(name.error("this has the wrong number of arguments"));
            }
            let mut ops = Vec::new();
            for node in &arguments[..nodes] {
                ops.push(self.expect(node, &any_node)?);
            }
            let mut classes =
                [Value::EdgeType(TypeId(0)), Value::NodeType(TypeId(0))].map(Op::Const);
            let mut returns = returns;
            for (i, class) in arguments[nodes..].iter().enumerate() {
                let (op, value_type) = self.expr(class)?;
                match (i, value_type, &op) {
                    (0, Type::EdgeClass, Op::Const(Value::EdgeType(class))) => {
                        if let B::Edges(_) = builtin {
                            returns = array(ValueType::Edge(*class));
                        }
                    }
                    (1, Type::NodeClass, Op::Const(Value::NodeType(class))) => {
                        if let B::Adjacent(_) = builtin {
                            returns = array(ValueType::Node(*class));
                        }
                    }
                    (0, Type::EdgeClass, _) | (1, Type::NodeClass, _) => {}
                    _ => return Err(class.at.error("expected an edge class, then a node class")),
                }
                classes[i] = op;
            }
            ops.extend(classes);
            return Ok((Op::Builtin(builtin, ops), Is(returns)));
        }
        let (builtin, wanted, returns): (B, &[ValueType], ValueType) =
            match (&*name.text, arguments.len()) {
                ("random", 0) => (B::Random, &[], Double),
                ("random", 1) => (B::RandomBelow, &[Int], Int),
                ("source", 1) => (B::Source, &[any_edge], any_node),
                ("target", 1) => (B::Target, &[any_edge], any_node),
                ("opposite", 2) => (B::Opposite, &[any_edge, any_node.clone()], any_node),
                ("Math::floor", 1) => (B::Floor, &[Double], Double),
                ("Math::ceil", 1) => (B::Ceil, &[Double], Double),
                ("Math::round", 1) => (B::Round, &[Double], Double),
                ("Math::sqrt", 1) => (B::Sqrt, &[Double], Double),
                ("Math::sin", 1) => (B::Sin, &[Double], Double),
                ("Math::cos", 1) => (B::Cos, &[Double], Double),
                ("Math::tan", 1) => (B::Tan, &[Double], Double),
                ("Math::arctan", 1) => (B::Arctan, &[Double], Double),
                ("Math::log", 1) => (B::Log, &[Double], Double),
                ("Math::sgn", 1) => (B::Sign, &[Double], Double),
                ("Math::pow", 2) => (B::Pow, &[Double, Double], Double),
                ("Math::pi", 0) => return Ok((Op::Const(std::f64::consts::PI.into()), Is(Double))),
                ("nodes", 0 | 1) | ("edges", 0 | 1) => {
                    let nodes = &*name.text == "nodes";
                    let (class, item) = match arguments.first() {
                        None if nodes => (Op::Const(Value::NodeType(TypeId(0))), any_node),
                        None => (Op::Const(Value::EdgeType(TypeId(0))), any_edge),
                        Some(class) => match self.expr(class)? {
                            (op @ Op::Const(Value::NodeType(class)), _) if nodes => {
                                (op, ValueType::Node(class))
                            }
                            (op @ Op::Const(Value::EdgeType(class)), _) if !nodes => {
                                (op, ValueType::Edge(class))
                            }
                            _ => return Err(class.at.error("expected a class")),
                        },
                    };
                    let builtin = if nodes { B::AllNodes } else { B::AllEdges };
                    return Ok((Op::Builtin(builtin, vec![class]), Is(array(item))));
                }
                ("Math::min" | "Math::max", 2) | ("Math::abs", 1) => {
                    // These keep whole numbers whole.
                    let builtin = match &*name.text {
                        "Math::min" => B::Min,
                        "Math::max" => B::Max,
                        _ => B::Abs,
                    };
                    let mut ops = Vec::new();
                    for argument in arguments {
                        ops.push(self.expr(argument)?);
                    }
                    let whole = ops.iter().all(|(_, t)| *t == Is(Int));
                    let wanted = if whole { Int } else { Double };
                    let ops = ops
                        .into_iter()
                        .zip(arguments)
                        .map(|((op, t), a)| self.convert(op, t, &wanted, &a.at))
                        .collect::<Checked<_>>()?;
                    return Ok((Op::Builtin(builtin, ops), Is(wanted)));
                }
                _ => {
                    return Err(name
                        .error("there is no function with this name that takes these arguments"));
                }
            };
        Ok((
            Op::Builtin(builtin, self.arguments(name, arguments, wanted)?),
            Is(returns),
        ))
    }

    // Sequences

    fn sequence_place(&mut self, variable: &ast::SequenceVariable, given: &Type) -> Checked<Place> {
        let (place, value_type) = if variable.is_global {
            let found = self.shared.globals.get(&variable.name.text);
            let (number, value_type) =
                found.ok_or_else(|| variable.name.error("there is no such global variable"))?;
            (Place::Global(*number), value_type.clone())
        } else if let Some(value_type) = &variable.value_type {
            let value_type = self.model().value_type(value_type)?;
            (
                Place::Slot(self.declare(&variable.name, Is(value_type.clone()))?),
                value_type,
            )
        } else {
            match self.find(&variable.name) {
                Some(Variable {
                    slot,
                    value_type: Is(value_type),
                }) => (Place::Slot(*slot), value_type.clone()),
                _ => return Err(variable.name.error("there is no variable with this name")),
            }
        };
        self.now_set(&place);
        match self.suits(given, &value_type) {
            true => Ok(place),
            false => {
                let wanted = self.describe(&Is(value_type));
                Err(variable
                    .name
                    .error(format!("this holds {wanted}, not {}", self.describe(given))))
            }
        }
    }

    /// One side of an operator. A mistake in applying a rule is noted, and does not
    /// get in the way of the other side unless that may need the rule's results.
    fn side(&mut self, source: &ast::Sequence) -> Checked<Sequence> {
        let result = self.sequence(source);
        match (source, result) {
            (ast::Sequence::Apply { outputs, .. }, Err(problem)) if outputs.is_empty() => {
                self.shared.note(&problem);
                Ok(Sequence::Literal(true))
            }
            (_, result) => result,
        }
    }

    fn sequence(&mut self, source: &ast::Sequence) -> Checked<Sequence> {
        use ast::Sequence as S;
        let boolean = Is(ValueType::Boolean);
        Ok(match source {
            S::Apply {
                outputs,
                rule,
                arguments,
                how,
            } => {
                let Some(&number) = self.shared.rules.get(&rule.text) else {
                    // With nothing around it, it may be a variable instead.
                    let is_plain =
                        outputs.is_empty() && arguments.is_empty() && *how == ast::Apply::First;
                    return match self.find(rule) {
                        Some(found) if is_plain && found.value_type == boolean => {
                            Ok(Sequence::Value(Op::Slot(found.slot)))
                        }
                        _ => Err(rule.error("there is no rule with this name")),
                    };
                };
                let signature = &self.shared.rule_signatures[number];
                let arguments = self.arguments(rule, arguments, &signature.parameters)?;
                if !outputs.is_empty() && outputs.len() != signature.returns.len() {
                    return Err(
                        rule.error(format!("this returns {} values", signature.returns.len()))
                    );
                }
                let many = matches!(how, ast::Apply::All | ast::Apply::Random(_));
                let outputs = outputs
                    .iter()
                    .zip(&signature.returns)
                    .map(|(output, given)| {
                        let given = if many {
                            ValueType::Array(given.clone().into())
                        } else {
                            given.clone()
                        };
                        self.sequence_place(output, &Is(given))
                    })
                    .collect::<Checked<_>>()?;
                Sequence::Apply {
                    rule: number,
                    arguments,
                    outputs,
                    how: *how,
                }
            }
            S::Declare(variable) => {
                let value_type = self.model().value_type(&variable.value_type)?;
                let initial = Op::Const(self.model().initial(&value_type));
                Sequence::Assign(
                    Place::Slot(self.declare(&variable.name, Is(value_type))?),
                    initial,
                )
            }
            S::Assign { target, value } => {
                let (value, given) = self.expr(value)?;
                let place = self.sequence_place(target, &given)?;
                self.may_be_inside(&place, &value);
                Sequence::Assign(place, value)
            }
            S::Store(body, target) => {
                let body = self.sequence(body)?;
                Sequence::Store(body.into(), self.sequence_place(target, &boolean)?)
            }
            S::Literal(value) => Sequence::Literal(*value),
            S::Not(body) => Sequence::Not(self.sequence(body)?.into()),
            S::Binary { .. } => {
                // Long ones lean to the left, too far for the stack to follow them down.
                let (mut first, mut rest) = (source, Vec::new());
                while let S::Binary {
                    operator,
                    random,
                    left,
                    right,
                } = first
                {
                    rest.push((*operator, *random, &**right));
                    first = left;
                }
                let mut joined = self.side(first)?;
                for (operator, random, right) in rest.into_iter().rev() {
                    let right = self.side(right)?;
                    joined = match (joined, operator, random) {
                        (Sequence::Each(mut all), ast::Join::ThenRight, false) => {
                            all.push(right);
                            Sequence::Each(all)
                        }
                        (left, ast::Join::ThenRight, false) => Sequence::Each(vec![left, right]),
                        (left, operator, random) => Sequence::Binary {
                            operator,
                            random,
                            sides: Box::new([left, right]),
                        },
                    };
                }
                joined
            }
            S::Repeat { body, least, most } => {
                // Declarations inside a repeated part start afresh each time.
                Sequence::Repeat {
                    body: self.sequence(body)?.into(),
                    least: *least,
                    most: *most,
                }
            }
            S::If {
                condition,
                then,
                otherwise,
            } => {
                let condition = self.sequence(condition)?.into();
                let then = self.scoped(|b| b.sequence(then))?.into();
                let otherwise = otherwise
                    .as_ref()
                    .map(|o| self.scoped(|b| b.sequence(o)))
                    .transpose()?;
                Sequence::If(condition, then, otherwise.map(Box::new))
            }
            S::While { condition, body } => Sequence::While(
                self.sequence(condition)?.into(),
                self.scoped(|b| b.sequence(body))?.into(),
            ),
            S::ForMatches {
                variable,
                rule,
                arguments,
                body,
            } => {
                let found = self.shared.rules.get(&rule.text);
                let &number = found.ok_or_else(|| rule.error("there is no rule with this name"))?;
                let named = variable.value_type.arguments.first();
                if &*variable.value_type.name.text != "match"
                    || named.is_none_or(|n| n.name.text != rule.text)
                {
                    return Err(variable
                        .name
                        .error(format!("this should be a match<{}>", rule.text)));
                }
                let arguments = self.arguments(
                    rule,
                    arguments,
                    &self.shared.rule_signatures[number].parameters,
                )?;
                self.scoped(|b| {
                    let slot = b.declare(&variable.name, Type::Match(number))?;
                    Ok(Sequence::ForMatches {
                        slot,
                        rule: number,
                        arguments,
                        body: b.sequence(body)?.into(),
                    })
                })?
            }
            S::ForEach {
                variable,
                container,
                body,
            } => {
                let (container, value_type) = self.container(container, variable)?;
                self.scoped(|b| {
                    let slot = b.declare(&variable.name, value_type)?;
                    Ok(Sequence::ForEach {
                        slot,
                        container,
                        body: b.sequence(body)?.into(),
                    })
                })?
            }
            S::Within { graph, body } => {
                let graph = self.expect(graph, &ValueType::Graph)?;
                self.within.push(Vec::new());
                let body = self.scoped(|b| b.sequence(body));
                let keep = self.within.pop().expect("it was just added");
                Sequence::Within {
                    graph,
                    keep,
                    body: body?.into(),
                }
            }
            S::Weighted(choices) => {
                let choices = choices
                    .iter()
                    .map(|(weight, s)| Ok((*weight, self.sequence(s)?)));
                Sequence::Weighted(choices.collect::<Checked<_>>()?)
            }
            S::Compute(body) => Sequence::Compute(self.scoped(|b| b.block(body))?),
        })
    }
}

/// Whether an element of a rewrite is an old one with a new class.
fn is_retype(class: &ast::ElementClass) -> bool {
    !class.from.is_empty() && !matches!(class.base, ClassSource::CloneOf)
}

/// Where a statement does more than set variables or print, if it does. Statements
/// inside it are looked at by themselves.
fn changes_more<'a>(source: &'a ast::Statement, checked: &Statement) -> Option<&'a Position> {
    use ast::Statement as S;
    fn is_variable(place: &Place) -> bool {
        match place {
            Place::Slot(_) => true,
            Place::Index(of, _) => is_variable(of),
            _ => false,
        }
    }
    let (at, is_fine) = match (source, checked) {
        (S::Assign { target, .. }, Statement::Set(place, _)) => (&target.at, is_variable(place)),
        (S::Call { call, .. }, Statement::ChangeArray(_, place, _)) => {
            (&call.at, is_variable(place))
        }
        (S::Call { call, .. }, Statement::Change(change, ..)) => {
            (&call.at, *change == Change::Emit)
        }
        (S::Call { call, .. }, _) => (&call.at, false),
        (S::Execute(at, _), _) => (at, false),
        _ => return None,
    };
    (!is_fine).then_some(at)
}

/// Separates conditions joined by `&&`, so each can be checked as early as
/// possible.
fn split(check: Op, checks: &mut Vec<Op>) {
    match check {
        Op::And(a, b) => {
            split(*a, checks);
            split(*b, checks);
        }
        check => checks.push(check),
    }
}
