//! Works out what each name in a set of rules refers to. Unlike the checker it never
//! gives up: what it cannot make sense of is left out.

use std::{
    collections::{BTreeMap, HashMap},
    path::PathBuf,
    sync::Arc,
};

use winter_graph::syntax::{
    Name, Position,
    ast::{
        Class, ClassSource, Definition, Element, ElementClass, Expr, ExprKind, Parameter, Path,
        Pattern, PatternItem, Rewrite, RewriteItem, Rules, Sequence, SequenceVariable, Statement,
        Target, TypeName,
    },
};

/// A place, in a form that can be looked up.
pub type Key = (PathBuf, u32, u32);

pub fn key(at: &Position) -> Key {
    (at.file.to_path_buf(), at.line, at.column)
}

pub enum Shown {
    /// The whole declaration, as written.
    Source,
    /// This text, for things declared in the middle of something else.
    Text(String),
}

/// Something with a name.
pub struct Symbol {
    pub at: Position,
    pub kind: String,
    pub shown: Shown,
}

#[derive(Default)]
pub struct Names {
    pub symbols: BTreeMap<Key, Symbol>,
    /// Every mention, declarations included, and where what it means is declared.
    pub mentions: Vec<(Position, Key)>,
}

/// Something in scope. The type is None if it is not known.
#[derive(Clone)]
struct Local {
    at: Position,
    of: Option<TypeName>,
}

type Scope = HashMap<Arc<str>, Local>;

pub fn resolve(rules: &Rules) -> Names {
    let mut resolver = Resolver {
        rules,
        names: Names::default(),
        scopes: Vec::new(),
        matches: HashMap::new(),
    };
    // Matches are read by the names in a rule that may come later.
    resolver.everything();
    resolver.names.mentions.clear();
    resolver.everything();
    resolver.names
}

struct Resolver<'a> {
    rules: &'a Rules,
    names: Names,
    scopes: Vec<Scope>,
    /// The names in each rule.
    matches: HashMap<Arc<str>, Scope>,
}

impl<'a> Resolver<'a> {
    fn symbol(&mut self, name: &Name, kind: impl Into<String>, shown: Shown) {
        let symbol = Symbol {
            at: name.at.clone(),
            kind: kind.into(),
            shown,
        };
        self.names.symbols.insert(key(&name.at), symbol);
        self.mention(name, &name.at);
    }

    fn mention(&mut self, name: &Name, declared: &Position) {
        self.names.mentions.push((name.at.clone(), key(declared)));
    }

    fn everything(&mut self) {
        let rules = self.rules;
        for class in &rules.model.classes {
            self.symbol(&class.name, "class", Shown::Source);
            class.parents.iter().for_each(|p| self.class_name(p));
            for attribute in &class.attributes {
                let kind = format!("attribute of {}", &*class.name);
                self.symbol(&attribute.name, kind, Shown::Source);
                self.type_name(&attribute.value_type);
                attribute.default.iter().for_each(|e| self.visit(e));
            }
            for (name, value) in &class.overrides {
                self.attribute(&class.name, name);
                self.visit(value);
            }
        }
        for item in &rules.model.enums {
            self.symbol(&item.name, "enum", Shown::Source);
            for (name, _) in &item.items {
                let text = format!("{}::{}", &*item.name, &**name);
                self.symbol(name, format!("item of {}", &*item.name), Shown::Text(text));
            }
        }
        for global in &rules.globals {
            self.symbol(&global.name, "global variable", Shown::Source);
            self.type_name(&global.value_type);
        }
        for rule in &rules.rules {
            let kind = if rule.is_test { "test" } else { "rule" };
            self.symbol(&rule.name, kind, Shown::Source);
            rule.returns.iter().for_each(|t| self.type_name(t));
            self.scopes.push(Scope::new());
            self.parameters(&rule.parameters);
            self.pattern(&rule.pattern);
            let scope = self.scopes.pop().expect("it was just added");
            self.matches.insert(rule.name.text.clone(), scope);
        }
        for subpattern in &rules.subpatterns {
            self.symbol(&subpattern.name, "pattern", Shown::Source);
            self.scoped(|r| {
                r.parameters(&subpattern.parameters);
                r.pattern(&subpattern.pattern);
            });
        }
        for function in &rules.functions {
            self.symbol(&function.name, "function", Shown::Source);
            self.type_name(&function.returns);
            self.scoped(|r| {
                r.parameters(&function.parameters);
                r.block(&function.body);
            });
        }
        for procedure in &rules.procedures {
            self.symbol(&procedure.name, "procedure", Shown::Source);
            procedure.returns.iter().for_each(|t| self.type_name(t));
            self.scoped(|r| {
                r.parameters(&procedure.parameters);
                r.block(&procedure.body);
            });
        }
    }

    // Names

    fn scoped(&mut self, read: impl FnOnce(&mut Self)) {
        self.scopes.push(Scope::new());
        read(self);
        self.scopes.pop();
    }

    fn declare(&mut self, name: &Name, kind: &str, of: Option<TypeName>, text: String) {
        self.symbol(name, kind, Shown::Text(text));
        let at = name.at.clone();
        let scope = self.scopes.last_mut().expect("there is always a scope");
        scope.insert(name.text.clone(), Local { at, of });
    }

    fn variable(&mut self, name: &Name, kind: &str, of: &TypeName) {
        self.type_name(of);
        let text = format!("{}:{}", &**name, type_text(of));
        self.declare(name, kind, Some(of.clone()), text);
    }

    /// Mentions something in scope, and gives its type.
    fn local(&mut self, name: &Name) -> Option<TypeName> {
        let found = self.scopes.iter().rev().find_map(|s| s.get(&name.text));
        let Local { at, of } = found?.clone();
        self.mention(name, &at);
        of
    }

    fn is_local(&self, name: &Name) -> bool {
        self.scopes.iter().any(|s| s.contains_key(&name.text))
    }

    fn find_class(&self, name: &str) -> Option<&'a Class> {
        self.rules.model.classes.iter().find(|c| &*c.name == name)
    }

    fn class_name(&mut self, name: &Name) {
        let class = self.find_class(name).map(|c| &c.name);
        let item = || self.rules.model.enums.iter().find(|e| *e.name == **name);
        if let Some(found) = class.or_else(|| item().map(|e| &e.name)) {
            self.mention(name, &found.at);
        }
    }

    fn type_name(&mut self, of: &TypeName) {
        if &*of.name == "match" {
            of.arguments.iter().for_each(|rule| self.rule(&rule.name));
        } else {
            self.class_name(&of.name);
            of.arguments.iter().for_each(|t| self.type_name(t));
        }
    }

    fn rule(&mut self, name: &Name) {
        if let Some(found) = self.rules.rules.iter().find(|r| r.name.text == name.text) {
            self.mention(name, &found.name.at);
        }
    }

    /// Mentions an attribute of a class or whatever it derives from.
    fn attribute(&mut self, class: &str, name: &Name) -> Option<TypeName> {
        let mut classes = vec![self.find_class(class)?];
        let mut next = 0;
        while let Some(&class) = classes.get(next) {
            if let Some(found) = class.attributes.iter().find(|a| a.name.text == name.text) {
                self.mention(name, &found.name.at);
                return Some(found.value_type.clone());
            }
            for parent in class.parents.iter().filter_map(|p| self.find_class(p)) {
                // A class that derives from itself is a mistake, but not one for here.
                if !classes.iter().any(|c| c.name == parent.name) {
                    classes.push(parent);
                }
            }
            next += 1;
        }
        None
    }

    fn parameter(&mut self, parameter: &Parameter, kind: &str) {
        match parameter {
            Parameter::Node(name, of) | Parameter::Edge(name, of, _) => {
                self.variable(name, kind, of);
            }
            Parameter::Variable(v) => self.variable(&v.name, kind, &v.value_type),
        }
    }

    fn parameters(&mut self, parameters: &[Parameter]) {
        parameters
            .iter()
            .for_each(|p| self.parameter(p, "parameter"));
    }

    fn define(&mut self, definition: &Definition) {
        definition.value.iter().for_each(|e| self.visit(e));
        self.parameter(&definition.parameter, "variable");
    }

    // Patterns

    fn pattern(&mut self, pattern: &Pattern) {
        let items = || pattern.items.iter().chain(&pattern.late_items);
        for item in items() {
            match item {
                PatternItem::Path(path) => self.new_elements(path),
                PatternItem::Define(definition) => self.define(definition),
                PatternItem::Use {
                    name: Some(name),
                    subpattern,
                    ..
                } => {
                    let text = format!("{}:{}", &**name, &**subpattern);
                    self.declare(name, "use of a pattern", None, text);
                }
                _ => {}
            }
        }
        if let Some(rewrite) = &pattern.rewrite {
            self.parameters(&rewrite.parameters);
            rewrite.yielded.iter().for_each(|d| self.define(d));
            for item in rewrite.items.iter().chain(&rewrite.late_items) {
                if let RewriteItem::Define(definition) = item {
                    self.define(definition);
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
                    let mut all = self.rules.subpatterns.iter();
                    if let Some(found) = all.find(|s| s.name.text == subpattern.text) {
                        self.mention(subpattern, &found.name.at);
                    }
                    arguments.iter().for_each(|a| self.visit(a));
                }
                PatternItem::Conditions(all) => all.iter().for_each(|c| self.visit(c)),
                PatternItem::MayCoincide(names) => self.locals(names),
                PatternItem::Nested(_, _, inner) => self.scoped(|r| r.pattern(inner)),
                PatternItem::Alternative(cases) => {
                    for (_, case) in cases {
                        self.scoped(|r| r.pattern(case));
                    }
                }
                PatternItem::Yield(body) => self.scoped(|r| r.block(body)),
            }
        }
        if let Some(rewrite) = &pattern.rewrite {
            self.scoped(|r| r.rewrite(rewrite));
        }
    }

    fn locals(&mut self, names: &[Name]) {
        for name in names {
            self.local(name);
        }
    }

    fn new_elements(&mut self, path: &Path) {
        for (element, is_edge) in elements(path) {
            if let (Some(name), Some(class)) = (&element.name, &element.class) {
                let of = self.class_of(class);
                let kind = if is_edge { "edge" } else { "node" };
                let text = format!("{}:{}", &**name, class_text(class));
                self.declare(name, kind, of, text);
            }
        }
    }

    /// The class something is sure to have.
    fn class_of(&self, class: &ElementClass) -> Option<TypeName> {
        let like = |name: &Name| {
            let found = self.scopes.iter().rev().find_map(|s| s.get(&name.text));
            found?.of.clone()
        };
        match &class.base {
            ClassSource::Named(name) => Some(plain(name)),
            ClassSource::SameAs(name) => like(name),
            ClassSource::CloneOf => like(class.from.first()?),
        }
    }

    fn mentions(&mut self, path: &Path) {
        for (element, _) in elements(path) {
            let of = match (&element.class, &element.name) {
                (Some(class), _) => {
                    match &class.base {
                        ClassSource::Named(name) => self.class_name(name),
                        ClassSource::SameAs(name) => {
                            self.local(name);
                        }
                        ClassSource::CloneOf => {}
                    }
                    class.except.iter().for_each(|n| self.class_name(n));
                    self.locals(&class.from);
                    self.class_of(class)
                }
                (None, Some(name)) => self.local(name),
                (None, None) => None,
            };
            self.values(&element.values, of.as_ref());
        }
    }

    /// `name = value` for some attributes of a class.
    fn values(&mut self, values: &[(Name, Expr)], of: Option<&TypeName>) {
        for (name, value) in values {
            if let Some(of) = of {
                self.attribute(&of.name, name);
            }
            self.visit(value);
        }
    }

    fn rewrite(&mut self, rewrite: &Rewrite) {
        let items = || rewrite.items.iter().chain(&rewrite.late_items);
        for item in items() {
            if let RewriteItem::Path(path) = item {
                self.new_elements(path);
            }
        }
        for item in items() {
            match item {
                RewriteItem::Path(path) => self.mentions(path),
                RewriteItem::Define(_) => {}
                RewriteItem::Delete(names) => self.locals(names),
                RewriteItem::Evaluate { body, .. } => self.scoped(|r| r.block(body)),
                RewriteItem::Emit { values, .. } | RewriteItem::Return(_, values) => {
                    values.iter().for_each(|v| self.visit(v));
                }
                RewriteItem::Execute(_, sequence) => self.scoped(|r| r.sequence(sequence)),
                RewriteItem::Apply {
                    name,
                    arguments,
                    yields,
                } => {
                    self.local(name);
                    arguments.iter().for_each(|a| self.visit(a));
                    self.locals(yields);
                }
            }
        }
    }

    // Statements

    fn block(&mut self, statements: &[Statement]) {
        statements.iter().for_each(|s| self.statement(s));
    }

    fn statement(&mut self, statement: &Statement) {
        match statement {
            Statement::Define(definition) => self.define(definition),
            Statement::Assign { target, value, .. } => {
                self.visit(target);
                self.visit(value);
            }
            Statement::Call { targets, call } => {
                self.visit(call);
                for target in targets {
                    match target {
                        Target::Define(definition) => self.define(definition),
                        Target::Existing(target) => self.visit(target),
                    }
                }
            }
            Statement::If {
                condition,
                then,
                otherwise,
            } => {
                self.visit(condition);
                self.scoped(|r| r.block(then));
                self.scoped(|r| r.block(otherwise));
            }
            Statement::ForRange {
                variable,
                from,
                to,
                body,
            } => {
                self.visit(from);
                self.visit(to);
                self.scoped(|r| {
                    r.variable(&variable.name, "variable", &variable.value_type);
                    r.block(body);
                });
            }
            Statement::ForEach {
                variable,
                container,
                body,
            } => {
                self.visit(container);
                self.scoped(|r| {
                    r.variable(&variable.name, "variable", &variable.value_type);
                    r.block(body);
                });
            }
            Statement::While { condition, body } => {
                self.visit(condition);
                self.scoped(|r| r.block(body));
            }
            Statement::Break(_) | Statement::Continue(_) => {}
            Statement::Return(_, values) => values.iter().for_each(|v| self.visit(v)),
            Statement::Execute(_, sequence) => self.scoped(|r| r.sequence(sequence)),
        }
    }

    // Expressions

    fn visit(&mut self, expr: &Expr) {
        self.expr(expr);
    }

    /// Mentions everything in an expression, and gives its type if that is known and
    /// could have attributes, or hold something that has.
    fn expr(&mut self, expr: &Expr) -> Option<TypeName> {
        match &expr.kind {
            ExprKind::Literal(_) => None,
            ExprKind::Name(name) if self.is_local(name) => self.local(name),
            ExprKind::Name(name) => {
                self.class_name(name);
                None
            }
            ExprKind::Global(name) => self.global(name),
            ExprKind::EnumItem(name, item) => {
                let found = self.rules.model.enums.iter().find(|e| *e.name == **name)?;
                self.mention(name, &found.name.at);
                let (item_name, _) = found.items.iter().find(|(n, _)| **n == **item)?;
                self.mention(item, &item_name.at);
                None
            }
            ExprKind::Attribute(of, name) => {
                let of = self.expr(of)?;
                if &*of.name != "match" {
                    return self.attribute(&of.name, name);
                }
                let names = self.matches.get(&of.arguments.first()?.name.text)?;
                let Local { at, of } = names.get(&name.text)?.clone();
                self.mention(name, &at);
                of
            }
            ExprKind::Index(of, index) => {
                self.visit(index);
                self.expr(of)?.arguments.into_iter().next()
            }
            ExprKind::Call(name, arguments) => self.call(name, arguments),
            ExprKind::Method(of, name, arguments) => {
                let of = self.expr(of);
                arguments.iter().for_each(|a| self.visit(a));
                match &**name {
                    "peek" => of?.arguments.into_iter().next(),
                    _ => None,
                }
            }
            ExprKind::New(name, values) => {
                self.class_name(name);
                let of = plain(name);
                self.values(values, Some(&of));
                Some(of)
            }
            ExprKind::Array(item, items) => {
                self.type_name(item);
                items.iter().for_each(|i| self.visit(i));
                Some(array(item.clone()))
            }
            ExprKind::Cast(to, of) => {
                self.visit(of);
                Some(to.clone())
            }
            ExprKind::Unary(_, of) => {
                self.visit(of);
                None
            }
            ExprKind::Binary(_, a, b) => {
                self.visit(a);
                self.visit(b);
                None
            }
            ExprKind::Choose(condition, yes, no) => {
                self.visit(condition);
                let (yes, no) = (self.expr(yes), self.expr(no));
                yes.or(no)
            }
        }
    }

    fn global(&mut self, name: &Name) -> Option<TypeName> {
        let mut all = self.rules.globals.iter();
        let found = all.find(|g| g.name.text == name.text)?;
        self.mention(name, &found.name.at);
        Some(found.value_type.clone())
    }

    fn call(&mut self, name: &Name, arguments: &[Expr]) -> Option<TypeName> {
        arguments.iter().for_each(|a| self.visit(a));
        let rules = self.rules;
        if let Some(found) = rules.functions.iter().find(|f| f.name.text == name.text) {
            self.mention(name, &found.name.at);
            return Some(found.returns.clone());
        }
        if let Some(found) = rules.procedures.iter().find(|p| p.name.text == name.text) {
            self.mention(name, &found.name.at);
            return None;
        }
        // Those that look around a node can be told which classes to look for.
        let class = match &**name {
            "nodes" | "edges" => arguments.first(),
            "outgoing" | "incoming" | "incident" => arguments.get(1),
            "adjacent" | "adjacentOutgoing" | "adjacentIncoming" | "adjacentIncident" => {
                arguments.get(2)
            }
            _ => None,
        };
        match &class?.kind {
            ExprKind::Name(class) if self.find_class(class).is_some() => Some(array(plain(class))),
            _ => None,
        }
    }

    // Sequences

    fn sequence_variable(&mut self, variable: &SequenceVariable) {
        match &variable.value_type {
            _ if variable.is_global => {
                self.global(&variable.name);
            }
            Some(of) => self.variable(&variable.name, "variable", of),
            None => {
                self.local(&variable.name);
            }
        }
    }

    fn sequence(&mut self, sequence: &Sequence) {
        match sequence {
            Sequence::Apply {
                outputs,
                rule,
                arguments,
                ..
            } => {
                if self.rules.rules.iter().any(|r| r.name.text == rule.text) {
                    self.rule(rule);
                } else {
                    self.local(rule);
                }
                arguments.iter().for_each(|a| self.visit(a));
                outputs.iter().for_each(|o| self.sequence_variable(o));
            }
            Sequence::Declare(v) => self.variable(&v.name, "variable", &v.value_type),
            Sequence::Assign { target, value } => {
                self.visit(value);
                self.sequence_variable(target);
            }
            Sequence::Store(body, target) => {
                self.sequence(body);
                self.sequence_variable(target);
            }
            Sequence::Literal(_) => {}
            Sequence::Not(body) | Sequence::Repeat { body, .. } => self.sequence(body),
            Sequence::Binary { left, right, .. } => {
                self.sequence(left);
                self.sequence(right);
            }
            Sequence::If {
                condition,
                then,
                otherwise,
            } => {
                self.sequence(condition);
                self.scoped(|r| r.sequence(then));
                if let Some(otherwise) = otherwise {
                    self.scoped(|r| r.sequence(otherwise));
                }
            }
            Sequence::While { condition, body } => {
                self.sequence(condition);
                self.scoped(|r| r.sequence(body));
            }
            Sequence::ForMatches {
                variable,
                rule,
                arguments,
                body,
            } => {
                self.rule(rule);
                arguments.iter().for_each(|a| self.visit(a));
                self.scoped(|r| {
                    r.variable(&variable.name, "variable", &variable.value_type);
                    r.sequence(body);
                });
            }
            Sequence::ForEach {
                variable,
                container,
                body,
            } => {
                self.visit(container);
                self.scoped(|r| {
                    r.variable(&variable.name, "variable", &variable.value_type);
                    r.sequence(body);
                });
            }
            Sequence::Within { graph, body } => {
                self.visit(graph);
                self.scoped(|r| r.sequence(body));
            }
            Sequence::Weighted(choices) => choices.iter().for_each(|(_, s)| self.sequence(s)),
            Sequence::Compute(body) => self.scoped(|r| r.block(body)),
        }
    }
}

/// The nodes of a path and then its edges, and whether each is an edge.
fn elements(path: &Path) -> impl Iterator<Item = (&Element, bool)> {
    let others = path.steps.iter().filter_map(|(_, node)| node.as_ref());
    let edges = path
        .steps
        .iter()
        .filter_map(|(edge, _)| edge.element.as_ref());
    let nodes = path.first.iter().chain(others);
    nodes.map(|n| (n, false)).chain(edges.map(|e| (e, true)))
}

fn plain(name: &Name) -> TypeName {
    TypeName {
        name: name.clone(),
        arguments: Vec::new(),
    }
}

fn array(item: TypeName) -> TypeName {
    let name = Name {
        text: "array".into(),
        at: item.name.at.clone(),
    };
    TypeName {
        name,
        arguments: vec![item],
    }
}

fn type_text(of: &TypeName) -> String {
    if of.arguments.is_empty() {
        return of.name.to_string();
    }
    let arguments: Vec<String> = of.arguments.iter().map(type_text).collect();
    format!("{}<{}>", &*of.name, arguments.join(", "))
}

fn class_text(class: &ElementClass) -> String {
    let list = |names: &[Name], between: &str| {
        let names: Vec<&str> = names.iter().map(|n| &**n).collect();
        names.join(between)
    };
    let mut text = match &class.base {
        ClassSource::Named(name) => name.to_string(),
        ClassSource::SameAs(name) => format!("typeof({})", &**name),
        ClassSource::CloneOf => "clone".into(),
    };
    match &class.except[..] {
        [] => {}
        [one] => text += &format!("\\{}", &**one),
        several => text += &format!("\\({})", list(several, " + ")),
    }
    if !class.from.is_empty() {
        text += &format!("<{}>", list(&class.from, ", "));
    }
    text
}
