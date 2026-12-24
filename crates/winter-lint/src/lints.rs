//! Looks for things that are allowed but probably not meant, and for things that
//! GrGen refuses although Winter does not. What GrGen refuses was found by giving
//! it small files, using version 8.6.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use winter_graph::{
    Classes, Direction, Model, TypeId,
    syntax::{
        Name, Position,
        ast::{
            Apply, Binary, Class, ClassSource, Definition, Element, ElementClass, Expr, ExprKind,
            Literal, Nesting, Parameter, Path, Pattern, PatternItem, Rewrite, RewriteItem, Rules,
            Sequence, SequenceVariable, Shape, Statement, Target, Unary,
        },
    },
};

use crate::{Finding, Level};

/// Words that GrGen does not take as names unless they are in quotes.
const RESERVED: [&str; 73] = [
    "abstract",
    "alternative",
    "arbitrary",
    "auto",
    "break",
    "case",
    "class",
    "clone",
    "connect",
    "const",
    "continue",
    "copy",
    "count",
    "def",
    "delete",
    "directed",
    "do",
    "edge",
    "else",
    "emit",
    "emitdebug",
    "emithere",
    "emitheredebug",
    "enum",
    "eval",
    "evalhere",
    "exact",
    "exec",
    "extends",
    "external",
    "false",
    "filter",
    "for",
    "function",
    "hom",
    "if",
    "implements",
    "in",
    "independent",
    "index",
    "induced",
    "iterated",
    "lock",
    "match",
    "modify",
    "multiple",
    "nameof",
    "negative",
    "new",
    "node",
    "null",
    "optional",
    "package",
    "pattern",
    "patternpath",
    "procedure",
    "replace",
    "return",
    "rule",
    "scan",
    "sequence",
    "switch",
    "test",
    "this",
    "transient",
    "true",
    "tryscan",
    "typeof",
    "undirected",
    "using",
    "visited",
    "while",
    "yield",
];

/// Types that GrGen has already, which no class can be called. Oddly, it lets one
/// other thing have each of these names, and refuses the second.
const BUILT_IN: [&str; 10] = [
    "boolean", "byte", "double", "float", "graph", "int", "long", "object", "short", "string",
];

/// `is_quoted` says whether the name at a place is written in quotes.
pub fn lint(rules: &Rules, model: &Model, is_quoted: &dyn Fn(&Position) -> bool) -> Vec<Finding> {
    let mut linter = Linter {
        rules,
        model,
        is_quoted,
        found: Vec::new(),
        scopes: Vec::new(),
        things: Vec::new(),
        called: HashSet::new(),
        borrowed: HashMap::new(),
        within: None,
        loops: 0,
        setting: Setting::Rule,
    };
    linter.everything();
    linter.found
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Node(Option<TypeId>),
    Edge(Option<TypeId>),
    Variable,
}

/// Something with a name, declared in a rule or routine.
struct Thing {
    name: Name,
    kind: Kind,
    /// A `def` of a pattern or rewrite, which GrGen wants to be set with `yield`.
    is_output: bool,
    is_used: bool,
    /// What to call it if nothing uses it. None if that is nothing odd.
    unused: Option<&'static str>,
}

#[derive(Clone, Copy, PartialEq)]
enum Setting {
    Function,
    Procedure,
    /// Something other than the below, where most things are allowed.
    Rule,
    /// An `eval` before the `---`.
    EarlyEval,
    /// Inside a sequence.
    Sequence,
}

struct Linter<'a> {
    rules: &'a Rules,
    model: &'a Model,
    is_quoted: &'a dyn Fn(&Position) -> bool,
    found: Vec<Finding>,
    scopes: Vec<HashMap<Arc<str>, usize>>,
    things: Vec<Thing>,
    /// Functions, procedures and subpatterns that something else uses.
    called: HashSet<Arc<str>>,
    /// Where names of built-in types are used for something else.
    borrowed: HashMap<Arc<str>, Vec<Position>>,
    /// The function, procedure or subpattern being read.
    within: Option<Arc<str>>,
    loops: usize,
    setting: Setting,
}

impl Linter<'_> {
    fn report(&mut self, lint: &'static str, level: Level, at: &Position, message: String) {
        self.found.push(Finding {
            lint,
            level,
            at: at.clone(),
            message,
            also: None,
        });
    }

    fn warn(&mut self, lint: &'static str, at: &Position, message: impl Into<String>) {
        self.report(lint, Level::Warning, at, message.into());
    }

    /// Something that works in Winter but not in GrGen.
    fn differs(&mut self, lint: &'static str, at: &Position, message: impl Into<String>) {
        self.report(lint, Level::Information, at, message.into());
    }

    fn everything(&mut self) {
        let rules = self.rules;
        for class in &rules.model.classes {
            self.class(class);
        }
        for item in &rules.model.enums {
            self.check_name(&item.name);
            item.items
                .iter()
                .for_each(|(name, _)| self.check_member_name(name));
        }
        for global in &rules.globals {
            self.check_member_name(&global.name);
        }
        for rule in &rules.rules {
            self.check_name(&rule.name);
            self.scoped(|l| {
                l.parameters(&rule.parameters);
                // The game can read a match by the names in the rule.
                l.pattern(&rule.pattern, false);
            });
        }
        for subpattern in &rules.subpatterns {
            self.check_name(&subpattern.name);
            self.within = Some(subpattern.name.text.clone());
            self.scoped(|l| {
                l.parameters(&subpattern.parameters);
                l.pattern(&subpattern.pattern, true);
            });
        }
        for function in &rules.functions {
            self.check_name(&function.name);
            self.within = Some(function.name.text.clone());
            self.setting = Setting::Function;
            self.scoped(|l| {
                l.parameters(&function.parameters);
                l.block(&function.body);
            });
            self.returns(&function.name, &function.body, "function");
        }
        for procedure in &rules.procedures {
            self.check_name(&procedure.name);
            self.within = Some(procedure.name.text.clone());
            self.setting = Setting::Procedure;
            self.scoped(|l| {
                l.parameters(&procedure.parameters);
                l.block(&procedure.body);
            });
            if !procedure.returns.is_empty() {
                self.returns(&procedure.name, &procedure.body, "procedure");
            }
        }
        self.borrowed_names();
        let routines = (rules.functions.iter().map(|f| ("function", &f.name)))
            .chain(rules.procedures.iter().map(|p| ("procedure", &p.name)))
            .chain(rules.subpatterns.iter().map(|s| ("pattern", &s.name)));
        for (what, name) in routines {
            if !self.called.contains(&name.text) {
                let message = format!("nothing uses the {what} '{}'", &**name);
                self.report("unused-routine", Level::Hint, &name.at, message);
            }
        }
    }

    fn borrowed_names(&mut self) {
        for (name, places) in std::mem::take(&mut self.borrowed) {
            if places.len() > 1 {
                for at in places {
                    let message = format!(
                        "'{name}' is a type in GrGen, which refuses it as a name more than once"
                    );
                    self.differs("reserved-name", &at, message);
                }
            }
        }
    }

    fn class(&mut self, class: &Class) {
        self.check_name(&class.name);
        if BUILT_IN.contains(&&*class.name) {
            let message = format!("GrGen has a type called '{}' already", &*class.name);
            self.differs("reserved-name", &class.name.at, message);
        }
        for attribute in &class.attributes {
            self.check_member_name(&attribute.name);
            attribute.default.iter().for_each(|e| self.expr(e));
        }
        class.overrides.iter().for_each(|(_, e)| self.expr(e));
    }

    // Names

    fn check_name(&mut self, name: &Name) {
        if RESERVED.contains(&&**name) && !(self.is_quoted)(&name.at) {
            let message = format!(
                "'{name}' is a keyword in GrGen, which only takes it as a name in single quotes",
                name = &**name
            );
            self.differs("reserved-name", &name.at, message);
        }
    }

    /// As above, for anything but rules and routines, which GrGen keeps apart.
    fn check_member_name(&mut self, name: &Name) {
        self.check_name(name);
        if BUILT_IN.contains(&&**name) {
            let places = self.borrowed.entry(name.text.clone()).or_default();
            places.push(name.at.clone());
        }
    }

    fn scoped(&mut self, read: impl FnOnce(&mut Self)) {
        self.scopes.push(HashMap::new());
        read(self);
        let scope = self.scopes.pop().expect("it was just added");
        let mut unused: Vec<usize> = scope.into_values().collect();
        unused.sort_unstable();
        for thing in unused {
            let Thing {
                name,
                is_used: false,
                unused: Some(what),
                ..
            } = &self.things[thing]
            else {
                continue;
            };
            // As in other languages, an underscore says that this is known.
            if !name.starts_with('_') {
                let (at, message) = (name.at.clone(), format!("nothing uses this {what}"));
                self.report("unused-name", Level::Hint, &at, message);
            }
        }
    }

    fn find(&self, name: &str) -> Option<usize> {
        self.scopes.iter().rev().find_map(|s| s.get(name)).copied()
    }

    fn declare(&mut self, name: &Name, kind: Kind, is_output: bool, unused: Option<&'static str>) {
        self.check_member_name(name);
        if let Some(outer) = self.find(name) {
            let message = format!(
                "this hides another '{}' from further out, which GrGen refuses",
                &**name
            );
            self.warn("hidden-name", &name.at, message);
            let earlier = self.things[outer].name.at.clone();
            let finding = self.found.last_mut().expect("it was just added");
            finding.also = Some((earlier, "the one it hides"));
        }
        self.things.push(Thing {
            name: name.clone(),
            kind,
            is_output,
            is_used: false,
            unused,
        });
        let scope = self.scopes.last_mut().expect("there is always a scope");
        scope.insert(name.text.clone(), self.things.len() - 1);
    }

    fn mention(&mut self, name: &Name) {
        if let Some(thing) = self.find(name) {
            self.things[thing].is_used = true;
        }
    }

    /// Notes that a function, procedure or subpattern is used by something else.
    fn call(&mut self, name: &Name) {
        if self.within.as_ref() != Some(&name.text) {
            self.called.insert(name.text.clone());
        }
    }

    fn parameter(&mut self, parameter: &Parameter, is_output: bool, unused: Option<&'static str>) {
        let kind = match parameter {
            Parameter::Node(_, class) => Kind::Node(self.model.nodes.find(&class.name)),
            Parameter::Edge(_, class, _) => Kind::Edge(self.model.edges.find(&class.name)),
            Parameter::Variable(_) => Kind::Variable,
        };
        self.declare(parameter.name(), kind, is_output, unused);
    }

    fn parameters(&mut self, parameters: &[Parameter]) {
        for parameter in parameters {
            self.parameter(parameter, false, Some("parameter"));
        }
    }

    fn define(&mut self, definition: &Definition, is_output: bool, unused: Option<&'static str>) {
        definition.value.iter().for_each(|e| self.expr(e));
        self.parameter(&definition.parameter, is_output, unused);
    }

    // Patterns

    /// `is_private` unless something outside can read the match by its names.
    fn pattern(&mut self, pattern: &Pattern, is_private: bool) {
        let items = || pattern.items.iter().chain(&pattern.late_items);
        let watched = |what| is_private.then_some(what);
        for item in items() {
            match item {
                PatternItem::Path(path) => self.new_elements(path, is_private, true),
                PatternItem::Define(d) => self.define(d, true, watched("variable")),
                _ => {}
            }
        }
        if let Some(rewrite) = &pattern.rewrite {
            for parameter in &rewrite.parameters {
                self.parameter(parameter, false, Some("parameter"));
            }
            rewrite
                .yielded
                .iter()
                .for_each(|d| self.define(d, true, None));
            for item in rewrite.items.iter().chain(&rewrite.late_items) {
                if let RewriteItem::Define(d) = item {
                    self.define(d, true, watched("variable"));
                }
            }
        }
        for item in items() {
            match item {
                PatternItem::Path(path) => self.mentions(path),
                PatternItem::Define(_) => {}
                PatternItem::Use {
                    subpattern,
                    arguments,
                    ..
                } => {
                    self.call(subpattern);
                    arguments.iter().for_each(|a| self.expr(a));
                }
                PatternItem::Conditions(conditions) => {
                    conditions.iter().for_each(|c| self.expr(c));
                }
                PatternItem::MayCoincide(names) => self.hom(names),
                PatternItem::Nested(at, nesting, inner) => {
                    self.scoped(|l| l.pattern(inner, true));
                    let name = match nesting {
                        Nesting::Negative | Nesting::Independent => continue,
                        Nesting::Iterated => "iterated",
                        Nesting::Multiple => "multiple",
                        Nesting::Optional => "optional",
                    };
                    if pattern.rewrite.is_some() && inner.rewrite.is_none() {
                        self.lacks_rewrite(at, &format!("this '{name}'"));
                    }
                    if *nesting != Nesting::Optional && !finds_anything(inner) {
                        let problem = format!(
                            "this '{name}' has no node, edge or pattern of its own, so nothing \
                             limits how often it matches"
                        );
                        self.warn("endless", at, problem);
                    }
                }
                PatternItem::Alternative(cases) => {
                    let mut seen = HashSet::new();
                    for (name, case) in cases {
                        self.check_name(name);
                        if !seen.insert(&name.text) {
                            let problem = format!("there is already a case called '{}'", &**name);
                            self.warn("duplicate-case", &name.at, problem);
                        }
                        self.scoped(|l| l.pattern(case, true));
                        if pattern.rewrite.is_some() && case.rewrite.is_none() {
                            self.lacks_rewrite(&name.at, "this case");
                        }
                    }
                }
                PatternItem::Yield(body) => self.scoped(|l| l.block(body)),
            }
        }
        if let Some(rewrite) = &pattern.rewrite {
            self.scoped(|l| l.rewrite(rewrite));
        }
    }

    fn lacks_rewrite(&mut self, at: &Position, what: &str) {
        let message =
            format!("{what} has no rewrite but what it is in does; GrGen wants a 'modify {{ }}'");
        self.differs("missing-rewrite", at, message);
    }

    /// Declares what a path has classes for.
    fn new_elements(&mut self, path: &Path, is_private: bool, is_matched: bool) {
        let nodes = path
            .first
            .iter()
            .chain(path.steps.iter().filter_map(|s| s.1.as_ref()));
        for node in nodes {
            self.new_element(node, None, is_private, is_matched);
        }
        for (edge, _) in &path.steps {
            if let Some(element) = &edge.element {
                self.new_element(element, Some(edge.shape), is_private, is_matched);
            }
        }
    }

    fn new_element(
        &mut self,
        element: &Element,
        edge: Option<Shape>,
        is_private: bool,
        is_matched: bool,
    ) {
        let Some(class) = &element.class else {
            return;
        };
        let base = self.base(class, edge.is_some());
        if is_matched && let Some(base) = base {
            self.can_match(element, class, base, edge);
        }
        if let Some(name) = &element.name {
            let (kind, what) = match edge {
                None => (Kind::Node(base), "node's name"),
                Some(_) => (Kind::Edge(base), "edge's name"),
            };
            self.declare(name, kind, false, is_private.then_some(what));
        }
    }

    fn base(&self, class: &ElementClass, is_edge: bool) -> Option<TypeId> {
        let of = |name: &Name| match self.things[self.find(name)?].kind {
            Kind::Node(class) if !is_edge => class,
            Kind::Edge(class) if is_edge => class,
            _ => None,
        };
        match &class.base {
            ClassSource::Named(name) if is_edge => self.model.edges.find(name),
            ClassSource::Named(name) => self.model.nodes.find(name),
            ClassSource::SameAs(name) => of(name),
            ClassSource::CloneOf => of(class.from.first()?),
        }
    }

    /// Warns if no class suits what a pattern asks for.
    fn can_match(
        &mut self,
        element: &Element,
        class: &ElementClass,
        base: TypeId,
        edge: Option<Shape>,
    ) {
        let classes = match edge {
            None => &self.model.nodes,
            Some(_) => &self.model.edges,
        };
        let subclasses = classes.subclasses(base);
        let except: Vec<TypeId> = class
            .except
            .iter()
            .filter_map(|n| classes.find(n))
            .collect();
        let suits_shape = |c: &TypeId| match edge {
            None | Some(Shape::Any) => true,
            Some(Shape::Undirected) => classes[*c].direction == Direction::Undirected,
            Some(_) => classes[*c].direction == Direction::Directed,
        };
        let is_allowed = |c: &TypeId| !except.iter().any(|&e| classes.is_a(*c, e));
        let name = &classes[base].name;
        let problem = if subclasses.is_empty() {
            format!("this never matches: {name} is abstract and nothing derives from it")
        } else if !subclasses.iter().any(suits_shape) {
            match edge {
                Some(Shape::Undirected) => {
                    format!("this never matches: {name} is directed, so it needs an arrow")
                }
                _ => {
                    format!("this never matches: {name} is undirected, so it is drawn '-:{name}-'")
                }
            }
        } else if !subclasses.iter().any(|c| suits_shape(c) && is_allowed(c)) {
            format!("this never matches: every kind of {name} is left out")
        } else {
            return;
        };
        self.warn("never-matches", &element.at, problem);
    }

    /// Uses whatever a path only refers to.
    fn mentions(&mut self, path: &Path) {
        let nodes = path
            .first
            .iter()
            .chain(path.steps.iter().filter_map(|s| s.1.as_ref()));
        let edges = path.steps.iter().filter_map(|s| s.0.element.as_ref());
        for element in nodes.chain(edges) {
            match (&element.class, &element.name) {
                (Some(class), _) => {
                    class.from.iter().for_each(|n| self.mention(n));
                    if let ClassSource::SameAs(name) = &class.base {
                        self.mention(name);
                    }
                }
                (None, Some(name)) => self.mention(name),
                (None, None) => {}
            }
            element
                .values
                .iter()
                .for_each(|(_, value)| self.expr(value));
        }
    }

    fn hom(&mut self, names: &[Name]) {
        let mut kinds = Vec::new();
        for name in names {
            self.mention(name);
            if let Some(thing) = self.find(name) {
                kinds.push((name, self.things[thing].kind));
            }
        }
        if let [name] = names {
            return self.warn("pointless-hom", &name.at, "'hom' needs at least two names");
        }
        for (name, kind) in &kinds {
            let could_be = |other: &Kind| match (kind, other) {
                (Kind::Node(Some(a)), Kind::Node(Some(b))) => overlap(&self.model.nodes, *a, *b),
                (Kind::Edge(Some(a)), Kind::Edge(Some(b))) => overlap(&self.model.edges, *a, *b),
                (Kind::Node(_), Kind::Edge(_)) | (Kind::Edge(_), Kind::Node(_)) => false,
                _ => true,
            };
            let others = || kinds.iter().filter(|(n, _)| n.text != name.text);
            if others().next().is_some() && !others().any(|(_, other)| could_be(other)) {
                let problem = format!("'{}' can never be the same as any of the others", &***name);
                self.warn("pointless-hom", &name.at, problem);
            }
        }
    }

    // Rewrites

    fn rewrite(&mut self, rewrite: &Rewrite) {
        let items = || rewrite.items.iter().chain(&rewrite.late_items);
        for item in items() {
            if let RewriteItem::Path(path) = item {
                self.new_elements(path, false, false);
                self.creations(path);
            }
        }
        let mut deleted = HashMap::new();
        for item in items() {
            if let RewriteItem::Delete(names) = item {
                for name in names {
                    deleted.insert(name.text.clone(), name);
                }
            }
        }
        let late = rewrite.items.len();
        for (i, item) in items().enumerate() {
            self.side(item, i >= late);
            match item {
                RewriteItem::Path(path) => {
                    self.mentions(path);
                    if let (
                        Some(Element {
                            name: Some(name),
                            class: None,
                            ..
                        }),
                        true,
                    ) = (&path.first, path.steps.is_empty())
                        && deleted.contains_key(&name.text)
                    {
                        let problem = format!("'{}' is both kept and deleted here", &**name);
                        self.warn("deleted", &name.at, problem);
                    }
                }
                RewriteItem::Define(_) => {}
                RewriteItem::Delete(names) => names.iter().for_each(|n| self.mention(n)),
                RewriteItem::Evaluate { here, body, .. } => {
                    let setting = match i < late && !here {
                        true => Setting::EarlyEval,
                        false => Setting::Rule,
                    };
                    self.within_setting(setting, |l| l.scoped(|l| l.block(body)));
                }
                RewriteItem::Emit { values, .. } => values.iter().for_each(|v| self.expr(v)),
                RewriteItem::Execute(at, sequence) => {
                    self.deleted_arguments(sequence, &deleted);
                    self.execute(sequence, Some(at));
                }
                RewriteItem::Apply {
                    arguments, yields, ..
                } => {
                    arguments.iter().for_each(|a| self.expr(a));
                    yields.iter().for_each(|n| self.mention(n));
                }
                RewriteItem::Return(_, values) => {
                    for value in values {
                        self.expr(value);
                        if let ExprKind::Name(name) = &value.kind
                            && deleted.contains_key(&name.text)
                        {
                            let problem = format!("'{}' is deleted by this rewrite", &**name);
                            self.warn("deleted", &name.at, problem);
                        }
                    }
                }
            }
        }
    }

    fn creations(&mut self, path: &Path) {
        let nodes = path
            .first
            .iter()
            .chain(path.steps.iter().filter_map(|s| s.1.as_ref()));
        let nodes = nodes.map(|n| (n, false));
        let edges = path
            .steps
            .iter()
            .filter_map(|s| s.0.element.as_ref())
            .map(|e| (e, true));
        for (element, is_edge) in nodes.chain(edges).collect::<Vec<_>>() {
            let Some(base) = element.class.as_ref().and_then(|c| self.base(c, is_edge)) else {
                continue;
            };
            let class = match is_edge {
                true => &self.model.edges[base],
                false => &self.model.nodes[base],
            };
            if class.is_const {
                let name = class.name.clone();
                for (value, _) in element.values.iter().filter(|(n, _)| &**n != "$") {
                    self.const_changed(&value.at, &name);
                }
            }
        }
    }

    fn const_changed(&mut self, at: &Position, class: &str) {
        let message = format!("{class} is const, so GrGen refuses to set its attributes");
        self.differs("const-changed", at, message);
    }

    /// GrGen has fixed sides of the `---` for everything in a rewrite.
    fn side(&mut self, item: &RewriteItem, is_late: bool) {
        let (at, what, wants_late) = match item {
            RewriteItem::Path(path) => {
                let first = path.first.as_ref().map(|e| &e.at);
                let edge = || path.steps.first().map(|(e, _)| &e.at);
                let Some(at) = first.or_else(edge) else {
                    return;
                };
                (at, "nodes and edges", false)
            }
            RewriteItem::Delete(names) => {
                let Some(name) = names.first() else {
                    return;
                };
                (&name.at, "'delete'", false)
            }
            RewriteItem::Apply { name, .. } => (&name.at, "the rewrites of patterns", false),
            RewriteItem::Evaluate { at, here: true, .. } => (at, "'evalhere'", true),
            RewriteItem::Emit { at, here, .. } => match here {
                true => (at, "'emithere'", true),
                false => (at, "'emit'", true),
            },
            RewriteItem::Execute(at, _) => (at, "'exec'", true),
            RewriteItem::Define(d) => (&d.parameter.name().at, "'def'", true),
            RewriteItem::Evaluate { here: false, .. } | RewriteItem::Return(..) => return,
        };
        if is_late != wants_late {
            let side = if wants_late { "after" } else { "before" };
            self.differs(
                "wrong-side",
                at,
                format!("GrGen wants {what} {side} the '---'"),
            );
        }
    }

    fn within_setting(&mut self, setting: Setting, read: impl FnOnce(&mut Self)) {
        let before = (self.setting, self.loops);
        (self.setting, self.loops) = (setting, 0);
        read(self);
        (self.setting, self.loops) = before;
    }

    // Statements

    fn block(&mut self, statements: &[Statement]) {
        for (i, statement) in statements.iter().enumerate() {
            self.statement(statement);
            let (Statement::Return(at, _) | Statement::Break(at) | Statement::Continue(at)) =
                statement
            else {
                continue;
            };
            if let Some(next) = statements.get(i + 1) {
                let at = place(next).unwrap_or(at).clone();
                self.warn("unreachable", &at, "nothing from here on is ever run");
                // One is enough, but names in the rest still count as used.
                return statements[i + 1..].iter().for_each(|s| self.statement(s));
            }
        }
    }

    fn statement(&mut self, statement: &Statement) {
        match statement {
            Statement::Define(definition) => self.define(definition, false, Some("variable")),
            Statement::Assign {
                target,
                value,
                yields,
            } => {
                self.expr(value);
                self.assign(target, *yields);
                if is_same(target, value) {
                    self.warn(
                        "same-thing",
                        &target.at,
                        "this gives something its own value",
                    );
                }
            }
            Statement::Call { targets, call } => {
                self.procedure(call);
                let is_only = targets.len() == 1;
                for target in targets {
                    match target {
                        // Results come all together, wanted or not.
                        Target::Define(d) => {
                            self.define(d, false, is_only.then_some("variable"));
                        }
                        Target::Existing(e) => {
                            self.target(e);
                            if !is_only && let ExprKind::Name(name) = &e.kind {
                                self.mention(name);
                            }
                        }
                    }
                }
            }
            Statement::If {
                condition,
                then,
                otherwise,
            } => {
                self.not_early(&condition.at, "'if'");
                self.expr(condition);
                self.scoped(|l| l.block(then));
                self.scoped(|l| l.block(otherwise));
            }
            Statement::ForRange {
                variable,
                from,
                to,
                body,
            } => {
                self.not_early(&variable.name.at, "'for'");
                self.expr(from);
                self.expr(to);
                self.repeated(|l| {
                    l.declare(&variable.name, Kind::Variable, false, None);
                    l.block(body);
                });
            }
            Statement::ForEach {
                variable,
                container,
                body,
            } => {
                self.not_early(&variable.name.at, "'for'");
                self.expr(container);
                let kind = self.kind_of(&variable.value_type.name);
                self.repeated(|l| {
                    l.declare(&variable.name, kind, false, None);
                    l.block(body);
                });
            }
            Statement::While { condition, body } => {
                self.not_early(&condition.at, "'while'");
                self.expr(condition);
                self.repeated(|l| l.block(body));
            }
            Statement::Break(at) => self.in_loop(at, "break"),
            Statement::Continue(at) => self.in_loop(at, "continue"),
            Statement::Return(_, values) => values.iter().for_each(|v| self.expr(v)),
            Statement::Execute(_, sequence) => {
                if self.setting == Setting::Function
                    && let Some(at) = first_rule(sequence)
                {
                    self.impure(at, "use 'exec'");
                }
                self.execute(sequence, None);
            }
        }
    }

    fn repeated(&mut self, read: impl FnOnce(&mut Self)) {
        self.loops += 1;
        self.scoped(read);
        self.loops -= 1;
    }

    fn in_loop(&mut self, at: &Position, what: &str) {
        if self.loops == 0 {
            self.warn(
                "outside-loop",
                at,
                format!("there is no loop here to '{what}'"),
            );
        }
    }

    fn not_early(&mut self, at: &Position, what: &str) {
        if self.setting == Setting::EarlyEval {
            let message = format!("GrGen refuses {what} in an 'eval' before the '---'");
            self.differs("early-eval", at, message);
        }
    }

    fn kind_of(&self, class: &Name) -> Kind {
        let nodes = self.model.nodes.find(class).map(|c| Kind::Node(Some(c)));
        let edges = self.model.edges.find(class).map(|c| Kind::Edge(Some(c)));
        nodes.or(edges).unwrap_or(Kind::Variable)
    }

    fn assign(&mut self, target: &Expr, yields: bool) {
        self.target(target);
        let place = &target.kind;
        if let ExprKind::Global(_) = place {
            self.not_early(&target.at, "setting a global variable");
        }
        if let (ExprKind::Attribute(..), Setting::Function) = (place, self.setting) {
            self.impure(&target.at, "set attributes");
        }
        if let ExprKind::Name(name) = place
            && !yields
            && self.setting != Setting::Sequence
            && self.find(name).is_some_and(|t| self.things[t].is_output)
        {
            let message = format!("GrGen wants 'yield {} = …' for a 'def' like this", &**name);
            self.differs("missing-yield", &name.at, message);
        }
    }

    /// Something that is given a value, which does not count as using it.
    fn target(&mut self, target: &Expr) {
        match &target.kind {
            ExprKind::Name(name) => {
                // Handing a value outwards is a use, though not one seen from here.
                if let Some(thing) = self.find(name)
                    && self.things[thing].is_output
                {
                    self.things[thing].is_used = true;
                }
            }
            ExprKind::Attribute(of, _) => {
                if let ExprKind::Name(name) = &of.kind
                    && let Some(thing) = self.find(name)
                {
                    let class = match self.things[thing].kind {
                        Kind::Node(Some(c)) => Some(&self.model.nodes[c]),
                        Kind::Edge(Some(c)) => Some(&self.model.edges[c]),
                        _ => None,
                    };
                    if let Some(class) = class.filter(|c| c.is_const) {
                        let name = class.name.clone();
                        self.const_changed(&target.at, &name);
                    }
                }
                self.expr(of);
            }
            _ => self.expr(target),
        }
    }

    /// A call made for what it does.
    fn procedure(&mut self, call: &Expr) {
        self.expr(call);
        match &call.kind {
            ExprKind::Method(of, ..) => match (&of.kind, self.setting) {
                (ExprKind::Global(_), Setting::EarlyEval) => {
                    self.not_early(&call.at, "changing a global variable");
                }
                (ExprKind::Attribute(..), Setting::Function) => {
                    self.impure(&call.at, "change attributes");
                }
                _ => {}
            },
            ExprKind::Call(name, _) => {
                self.not_early(&name.at, "calling a procedure");
                if &**name != "emit" && self.setting == Setting::Function {
                    self.impure(&name.at, "call procedures");
                }
            }
            _ => {}
        }
    }

    fn impure(&mut self, at: &Position, what: &str) {
        let message = format!("GrGen does not let functions {what}; it would be a 'procedure'");
        self.differs("impure-function", at, message);
    }

    fn returns(&mut self, name: &Name, body: &[Statement], what: &str) {
        if !always_returns(body) {
            let problem = format!("this {what} can end without returning anything");
            self.warn("missing-return", &name.at, problem);
        }
    }

    // Expressions

    fn expr(&mut self, expr: &Expr) {
        match &expr.kind {
            ExprKind::Literal(_) | ExprKind::Global(_) | ExprKind::EnumItem(..) => {}
            ExprKind::Name(name) => self.mention(name),
            ExprKind::Attribute(of, _) => self.expr(of),
            ExprKind::Unary(_, of) | ExprKind::Cast(_, of) => self.expr(of),
            ExprKind::Index(of, index) => {
                self.expr(of);
                self.expr(index);
            }
            ExprKind::Call(name, arguments) => {
                self.call(name);
                arguments.iter().for_each(|a| self.expr(a));
            }
            ExprKind::Method(of, _, arguments) => {
                self.expr(of);
                arguments.iter().for_each(|a| self.expr(a));
            }
            ExprKind::New(_, values) => values.iter().for_each(|(_, v)| self.expr(v)),
            ExprKind::Array(_, items) => items.iter().for_each(|i| self.expr(i)),
            ExprKind::Choose(condition, yes, no) => {
                self.expr(condition);
                self.expr(yes);
                self.expr(no);
                if is_same(yes, no) {
                    self.warn(
                        "same-thing",
                        &yes.at,
                        "both sides of this choice are the same",
                    );
                }
            }
            ExprKind::Binary(operator, a, b) => {
                self.expr(a);
                self.expr(b);
                self.binary(*operator, a, b);
            }
        }
    }

    fn binary(&mut self, operator: Binary, a: &Expr, b: &Expr) {
        use Binary::*;
        let compares = matches!(
            operator,
            Equal | NotEqual | Less | LessEqual | Greater | GreaterEqual
        );
        let combines = matches!(operator, And | Or | BitAnd | BitOr);
        if (compares || combines) && is_same(a, b) {
            self.warn("same-thing", &a.at, "both sides of this are the same");
        }
        if let (Divide | Remainder, ExprKind::Literal(Literal::Int(divisor))) = (operator, &b.kind)
        {
            match (whole_number(a), i64::from(*divisor)) {
                (_, 0) => self.warn("division", &b.at, "this divides by zero"),
                (Some(a_value), divisor) if operator == Divide && a_value % divisor != 0 => {
                    let result = a_value / divisor;
                    let problem = format!(
                        "whole numbers divide to a whole number, so this is {result}; \
                         write one as a decimal to keep the fraction"
                    );
                    self.warn("division", &a.at, problem);
                }
                _ => {}
            }
        }
    }

    // Sequences

    fn execute(&mut self, sequence: &Sequence, at: Option<&Position>) {
        self.within_setting(Setting::Sequence, |l| {
            l.scoped(|l| l.sequence(sequence, at));
        });
    }

    fn sequence_variable(&mut self, variable: &SequenceVariable) {
        if variable.is_global {
            return;
        }
        if let Some(value_type) = &variable.value_type {
            let kind = self.kind_of(&value_type.name);
            self.declare(&variable.name, kind, false, Some("variable"));
        }
    }

    fn sequence(&mut self, sequence: &Sequence, at: Option<&Position>) {
        match sequence {
            Sequence::Apply {
                outputs,
                rule,
                arguments,
                ..
            } => {
                // It may be a variable: see the syntax tree.
                self.mention(rule);
                arguments.iter().for_each(|a| self.expr(a));
                outputs.iter().for_each(|o| self.sequence_variable(o));
            }
            Sequence::Declare(variable) => {
                let kind = self.kind_of(&variable.value_type.name);
                self.declare(&variable.name, kind, false, Some("variable"));
            }
            Sequence::Assign { target, value } => {
                self.expr(value);
                self.sequence_variable(target);
            }
            Sequence::Store(body, target) => {
                self.sequence(body, at);
                self.sequence_variable(target);
            }
            Sequence::Literal(_) => {}
            Sequence::Not(body) => self.sequence(body, at),
            Sequence::Binary { left, right, .. } => {
                self.sequence(left, at);
                self.sequence(right, at);
            }
            Sequence::Repeat { body, most, .. } => {
                self.sequence(body, at);
                if most.is_none()
                    && let Some(place) = self.never_changes(body)
                    && let Some(at) = place.as_ref().or(at)
                {
                    let problem = "once this succeeds it repeats forever, as nothing in it can \
                                   make it fail";
                    self.warn("endless", at, problem);
                }
            }
            Sequence::If {
                condition,
                then,
                otherwise,
            } => {
                self.sequence(condition, at);
                self.scoped(|l| l.sequence(then, at));
                if let Some(otherwise) = otherwise {
                    self.scoped(|l| l.sequence(otherwise, at));
                }
            }
            Sequence::While { condition, body } => {
                self.sequence(condition, at);
                self.scoped(|l| l.sequence(body, at));
            }
            Sequence::ForMatches {
                variable,
                arguments,
                body,
                ..
            } => {
                arguments.iter().for_each(|a| self.expr(a));
                self.scoped(|l| {
                    l.declare(&variable.name, Kind::Variable, false, None);
                    l.sequence(body, at);
                });
            }
            Sequence::ForEach {
                variable,
                container,
                body,
            } => {
                self.expr(container);
                let kind = self.kind_of(&variable.value_type.name);
                self.scoped(|l| {
                    l.declare(&variable.name, kind, false, None);
                    l.sequence(body, at);
                });
            }
            Sequence::Within { graph, body } => {
                self.expr(graph);
                self.scoped(|l| l.sequence(body, at));
            }
            Sequence::Weighted(choices) => {
                choices.iter().for_each(|(_, s)| self.sequence(s, at));
            }
            Sequence::Compute(body) => self.scoped(|l| l.block(body)),
        }
    }

    /// Whether a sequence that succeeds once will always do so again. Gives where
    /// it is, if that is known.
    fn never_changes(&self, sequence: &Sequence) -> Option<Option<Position>> {
        match sequence {
            Sequence::Literal(true) => Some(None),
            Sequence::Compute(body) => Some(body.first().and_then(place).cloned()),
            Sequence::Apply {
                outputs,
                rule,
                arguments,
                how,
            } => {
                let found = self.rules.rules.iter().find(|r| r.name.text == rule.text)?;
                let only_looks = found.is_test || matches!(how, Apply::TestOnly | Apply::TestAll);
                let is_fixed = outputs.is_empty() && !arguments.iter().any(calls_something);
                (only_looks && is_fixed).then(|| Some(rule.at.clone()))
            }
            _ => None,
        }
    }

    fn deleted_arguments(&mut self, sequence: &Sequence, deleted: &HashMap<Arc<str>, &Name>) {
        match sequence {
            Sequence::Apply { arguments, .. } => {
                for argument in arguments {
                    if let ExprKind::Name(name) = &argument.kind
                        && deleted.contains_key(&name.text)
                    {
                        let problem = format!("'{}' is deleted before this runs", &**name);
                        self.warn("deleted", &name.at, problem);
                    }
                }
            }
            Sequence::Store(body, _)
            | Sequence::Not(body)
            | Sequence::Repeat { body, .. }
            | Sequence::ForMatches { body, .. }
            | Sequence::ForEach { body, .. }
            | Sequence::Within { body, .. } => self.deleted_arguments(body, deleted),
            Sequence::Binary { left, right, .. } => {
                self.deleted_arguments(left, deleted);
                self.deleted_arguments(right, deleted);
            }
            Sequence::While { condition, body } => {
                self.deleted_arguments(condition, deleted);
                self.deleted_arguments(body, deleted);
            }
            Sequence::If {
                condition,
                then,
                otherwise,
            } => {
                self.deleted_arguments(condition, deleted);
                self.deleted_arguments(then, deleted);
                otherwise
                    .iter()
                    .for_each(|o| self.deleted_arguments(o, deleted));
            }
            Sequence::Weighted(choices) => {
                choices
                    .iter()
                    .for_each(|(_, s)| self.deleted_arguments(s, deleted));
            }
            Sequence::Declare(_)
            | Sequence::Assign { .. }
            | Sequence::Literal(_)
            | Sequence::Compute(_) => {}
        }
    }
}

/// The first rule in a sequence, to have somewhere to point at.
fn first_rule(sequence: &Sequence) -> Option<&Position> {
    match sequence {
        Sequence::Apply { rule, .. } => Some(&rule.at),
        Sequence::Store(body, _)
        | Sequence::Not(body)
        | Sequence::Repeat { body, .. }
        | Sequence::ForMatches { body, .. }
        | Sequence::ForEach { body, .. }
        | Sequence::Within { body, .. } => first_rule(body),
        Sequence::Binary { left, right, .. } => first_rule(left).or_else(|| first_rule(right)),
        Sequence::If {
            condition, then, ..
        } => first_rule(condition).or_else(|| first_rule(then)),
        Sequence::While { condition, body } => first_rule(condition).or_else(|| first_rule(body)),
        Sequence::Weighted(choices) => choices.iter().find_map(|(_, s)| first_rule(s)),
        Sequence::Declare(_)
        | Sequence::Assign { .. }
        | Sequence::Literal(_)
        | Sequence::Compute(_) => None,
    }
}

/// Whether each repetition of a pattern takes something new from the graph.
fn finds_anything(pattern: &Pattern) -> bool {
    pattern.items.iter().any(|item| match item {
        PatternItem::Path(path) => {
            let nodes = path
                .first
                .iter()
                .chain(path.steps.iter().filter_map(|s| s.1.as_ref()));
            let is_new = |e: &Element| e.class.as_ref().is_some_and(|c| c.from.is_empty());
            nodes.into_iter().any(is_new)
                || path
                    .steps
                    .iter()
                    .any(|(e, _)| e.element.as_ref().is_none_or(is_new))
        }
        PatternItem::Use { .. } | PatternItem::Alternative(_) => true,
        PatternItem::Nested(_, nesting, _) => {
            !matches!(nesting, Nesting::Negative | Nesting::Independent)
        }
        _ => false,
    })
}

fn overlap(classes: &Classes, a: TypeId, b: TypeId) -> bool {
    let others = classes.subclasses(b);
    classes.subclasses(a).iter().any(|c| others.contains(c))
}

fn always_returns(body: &[Statement]) -> bool {
    body.iter().any(|statement| match statement {
        Statement::Return(..) => true,
        Statement::If {
            then, otherwise, ..
        } => always_returns(then) && always_returns(otherwise),
        _ => false,
    })
}

/// Where a statement is, or somewhere in it. None for an `exec`.
fn place(statement: &Statement) -> Option<&Position> {
    Some(match statement {
        Statement::Define(definition) => &definition.parameter.name().at,
        Statement::Assign { target, .. } => &target.at,
        Statement::Call { call, .. } => &call.at,
        Statement::If { condition, .. } | Statement::While { condition, .. } => &condition.at,
        Statement::ForRange { variable, .. } | Statement::ForEach { variable, .. } => {
            &variable.name.at
        }
        Statement::Break(at) | Statement::Continue(at) | Statement::Return(at, _) => at,
        Statement::Execute(..) => return None,
    })
}

fn whole_number(expr: &Expr) -> Option<i64> {
    match &expr.kind {
        ExprKind::Literal(Literal::Int(i)) => Some((*i).into()),
        ExprKind::Unary(Unary::Negate, of) => whole_number(of).map(|i| -i),
        _ => None,
    }
}

/// Whether two expressions read the same thing. Calls never count, as they may give
/// something else the second time.
fn is_same(a: &Expr, b: &Expr) -> bool {
    match (&a.kind, &b.kind) {
        (ExprKind::Name(a), ExprKind::Name(b)) | (ExprKind::Global(a), ExprKind::Global(b)) => {
            a.text == b.text
        }
        (ExprKind::Attribute(a, x), ExprKind::Attribute(b, y)) => x.text == y.text && is_same(a, b),
        (ExprKind::Index(a, x), ExprKind::Index(b, y)) => {
            is_same(a, b)
                && (is_same(x, y) || whole_number(x).is_some_and(|i| whole_number(y) == Some(i)))
        }
        (ExprKind::Unary(o, a), ExprKind::Unary(p, b)) => o == p && is_same(a, b),
        (ExprKind::Binary(o, a, x), ExprKind::Binary(p, b, y)) => {
            o == p && is_same(a, b) && is_same(x, y)
        }
        _ => false,
    }
}

fn calls_something(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::Call(..) | ExprKind::Method(..) | ExprKind::New(..) => true,
        ExprKind::Literal(_) | ExprKind::Name(_) | ExprKind::Global(_) | ExprKind::EnumItem(..) => {
            false
        }
        ExprKind::Attribute(a, _) | ExprKind::Cast(_, a) | ExprKind::Unary(_, a) => {
            calls_something(a)
        }
        ExprKind::Index(a, b) | ExprKind::Binary(_, a, b) => {
            calls_something(a) || calls_something(b)
        }
        ExprKind::Array(_, items) => items.iter().any(calls_something),
        ExprKind::Choose(a, b, c) => [a, b, c].into_iter().any(|e| calls_something(e)),
    }
}
