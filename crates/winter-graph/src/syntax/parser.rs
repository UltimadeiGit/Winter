//! Turns tokens into a syntax tree.

use std::sync::Arc;

use super::{Error, Name, Position, ast::*, lexer::Token};
use crate::Direction;

type Parsed<T> = Result<T, Error>;

pub(super) struct Parser {
    tokens: Vec<(Token, Position)>,
    next: usize,
    /// Where the declaration being read began.
    began: usize,
}

impl Parser {
    pub fn new(tokens: Vec<(Token, Position)>) -> Self {
        Self {
            tokens,
            next: 0,
            began: 0,
        }
    }

    /// Reads declarations up to the next file to include, or the end.
    pub fn item(
        &mut self,
        rules: &mut Rules,
        is_model: bool,
    ) -> Parsed<Option<(Arc<str>, Position)>> {
        loop {
            self.began = self.next;
            let at = self.at();
            match self.peek().clone() {
                Token::End => return Ok(None),
                Token::Directive(kind) if matches!(&*kind, "include" | "using") => {
                    self.next += 1;
                    let Token::String(name) = self.peek().clone() else {
                        return Err(self.unexpected("a file name in quotes"));
                    };
                    self.next += 1;
                    self.accept(";");
                    return Ok(Some((name, at)));
                }
                _ if is_model => self.model_item(&mut rules.model)?,
                _ => self.rule_item(rules)?,
            }
        }
    }

    /// After a mistake, goes to where the next declaration seems to begin: at a
    /// word that can start one, indented no further than the broken one was.
    pub fn skip_item(&mut self) {
        const STARTS: [&str; 16] = [
            "rule",
            "test",
            "pattern",
            "function",
            "procedure",
            "var",
            "ref",
            "enum",
            "class",
            "node",
            "edge",
            "abstract",
            "const",
            "directed",
            "undirected",
            "arbitrary",
        ];
        let Position { line, column, .. } = self.tokens[self.began].1;
        self.next = self.began;
        while *self.peek() != Token::End {
            self.next += 1;
            let (token, at) = &self.tokens[self.next];
            let starts = match token {
                Token::Word(w) => STARTS.contains(&&**w),
                Token::Directive(_) => true,
                _ => false,
            };
            if starts && at.line > line && at.column <= column {
                break;
            }
        }
    }

    // Tokens

    fn peek(&self) -> &Token {
        &self.tokens[self.next].0
    }

    fn peek_after(&self, count: usize) -> &Token {
        &self.tokens[(self.next + count).min(self.tokens.len() - 1)].0
    }

    fn at(&self) -> Position {
        self.tokens[self.next].1.clone()
    }

    fn unexpected(&self, wanted: &str) -> Error {
        let found = match self.peek() {
            Token::Word(w) | Token::Quoted(w) => format!("'{w}'"),
            Token::Directive(w) => format!("'#{w}'"),
            Token::Symbol(s) => format!("'{s}'"),
            Token::Int(_) | Token::Double(_) => "a number".into(),
            Token::String(_) => "text".into(),
            Token::End => "the end of the file".into(),
        };
        self.at().error(format!("expected {wanted}, found {found}"))
    }

    fn sees(&self, symbol: &str) -> bool {
        self.sees_after(0, symbol)
    }

    fn sees_after(&self, count: usize, symbol: &str) -> bool {
        matches!(self.peek_after(count), Token::Symbol(s) if *s == symbol)
    }

    fn accept(&mut self, symbol: &str) -> bool {
        let found = self.sees(symbol);
        self.next += usize::from(found);
        found
    }

    fn expect(&mut self, symbol: &str) -> Parsed<()> {
        match self.accept(symbol) {
            true => Ok(()),
            false => Err(self.unexpected(&format!("'{symbol}'"))),
        }
    }

    fn sees_word(&self, word: &str) -> bool {
        matches!(self.peek(), Token::Word(w) if &**w == word)
    }

    /// Whether a keyword comes next, followed by a symbol.
    fn sees_word_then(&self, word: &str, symbol: &str) -> bool {
        self.sees_word(word) && self.sees_after(1, symbol)
    }

    fn accept_word(&mut self, word: &str) -> bool {
        let found = self.sees_word(word);
        self.next += usize::from(found);
        found
    }

    fn sees_name(&self) -> bool {
        matches!(self.peek(), Token::Word(_) | Token::Quoted(_))
    }

    fn name(&mut self) -> Parsed<Name> {
        let at = self.at();
        let (Token::Word(text) | Token::Quoted(text)) = self.peek().clone() else {
            return Err(self.unexpected("a name"));
        };
        self.next += 1;
        Ok(Name { text, at })
    }

    /// Items separated by commas, up to a closing symbol, which is consumed.
    fn list<T>(
        &mut self,
        close: &str,
        mut item: impl FnMut(&mut Self) -> Parsed<T>,
    ) -> Parsed<Vec<T>> {
        let mut items = Vec::new();
        while !self.accept(close) {
            if !items.is_empty() {
                self.expect(",")?;
                if self.accept(close) {
                    break;
                }
            }
            items.push(item(self)?);
        }
        Ok(items)
    }

    fn names(&mut self) -> Parsed<Vec<Name>> {
        self.expect("(")?;
        self.list(")", Self::name)
    }

    fn arguments(&mut self) -> Parsed<Vec<Expr>> {
        self.expect("(")?;
        self.list(")", Self::expr)
    }

    /// Tries to read something, going back to where it began if it is not there.
    fn attempt<T>(&mut self, read: impl FnOnce(&mut Self) -> Parsed<T>) -> Option<T> {
        let start = self.next;
        let result = read(self).ok();
        if result.is_none() {
            self.next = start;
        }
        result
    }

    // Models

    fn model_item(&mut self, model: &mut Model) -> Parsed<()> {
        if self.accept_word("enum") {
            let name = self.name()?;
            self.expect("{")?;
            let items = self.list("}", |p| {
                let name = p.name()?;
                let number = p.accept("=").then(|| p.whole_number()).transpose()?;
                Ok((name, number))
            })?;
            model.enums.push(Enum { name, items });
            return Ok(());
        }
        let (mut is_abstract, mut is_const, mut direction) = (false, false, None);
        loop {
            match self.peek() {
                Token::Word(w) if &**w == "abstract" => is_abstract = true,
                Token::Word(w) if &**w == "const" => is_const = true,
                Token::Word(w) if &**w == "directed" => direction = Some(Direction::Directed),
                Token::Word(w) if &**w == "undirected" => direction = Some(Direction::Undirected),
                Token::Word(w) if &**w == "arbitrary" => direction = Some(Direction::Arbitrary),
                _ => break,
            }
            self.next += 1;
        }
        let kind = if self.accept_word("node") {
            ClassKind::Node
        } else if self.accept_word("edge") {
            ClassKind::Edge
        } else {
            ClassKind::Object
        };
        if !self.accept_word("class") {
            return Err(self.unexpected("a class or enum"));
        }
        let name = self.name()?;
        let mut class = Class {
            kind,
            direction: match kind {
                ClassKind::Edge => direction.unwrap_or(Direction::Directed),
                _ => Direction::Arbitrary,
            },
            is_abstract,
            is_const,
            parents: Vec::new(),
            attributes: Vec::new(),
            overrides: Vec::new(),
            name,
        };
        if class.direction == Direction::Arbitrary && kind == ClassKind::Edge && !is_abstract {
            return Err(class.name.error("an arbitrary edge class must be abstract"));
        }
        if self.accept_word("extends") {
            class.parents.push(self.name()?);
            while self.accept(",") {
                class.parents.push(self.name()?);
            }
        }
        if !self.accept(";") {
            self.expect("{")?;
            while !self.accept("}") {
                let name = self.name()?;
                if self.accept(":") {
                    let value_type = self.type_name()?;
                    let default = self.accept("=").then(|| self.expr()).transpose()?;
                    class.attributes.push(AttributeDeclaration {
                        name,
                        value_type,
                        default,
                    });
                } else {
                    self.expect("=")?;
                    let value = self.expr()?;
                    class.overrides.push((name, value));
                }
                self.expect(";")?;
            }
        }
        model.classes.push(class);
        Ok(())
    }

    fn whole_number(&mut self) -> Parsed<i32> {
        let negative = self.accept("-");
        let &Token::Int(number) = self.peek() else {
            return Err(self.unexpected("a whole number"));
        };
        self.next += 1;
        Ok(if negative { -number } else { number })
    }

    fn type_name(&mut self) -> Parsed<TypeName> {
        let name = self.name()?;
        let arguments = if self.accept("<") {
            self.list(">", Self::type_name)?
        } else {
            Vec::new()
        };
        Ok(TypeName { name, arguments })
    }

    // Rules

    fn rule_item(&mut self, rules: &mut Rules) -> Parsed<()> {
        let word = match self.peek() {
            Token::Word(w) => w.clone(),
            _ => {
                return Err(
                    self.unexpected("a rule, test, pattern, function, procedure or variable")
                );
            }
        };
        match &*word {
            "var" | "ref" => {
                self.next += 1;
                self.expect("::")?;
                let variable = self.typed_variable(&*word == "ref")?;
                self.expect(";")?;
                rules.globals.push(variable);
            }
            "rule" | "test" => {
                self.next += 1;
                let name = self.name()?;
                let parameters = self.parameters()?;
                let returns = self.returns()?;
                let pattern = self.pattern()?;
                let is_test = &*word == "test";
                if is_test && !only_looks(&pattern) {
                    return Err(name.error("a test cannot change the graph"));
                }
                rules.rules.push(Rule {
                    name,
                    is_test,
                    parameters,
                    returns,
                    pattern,
                });
            }
            "pattern" => {
                self.next += 1;
                let name = self.name()?;
                let parameters = self.parameters()?;
                let header = if self.sees_word("modify") || self.sees_word("replace") {
                    self.next += 1;
                    Some(self.rewrite_parameters()?)
                } else {
                    None
                };
                let mut pattern = self.pattern()?;
                if let Some((parameters, yielded)) = header {
                    let rewrite = pattern.rewrite.as_mut();
                    let rewrite = rewrite.ok_or_else(|| {
                        name.error("this pattern has rewrite parameters but no rewrite")
                    })?;
                    rewrite.parameters = parameters;
                    rewrite.yielded = yielded;
                }
                rules.subpatterns.push(Subpattern {
                    name,
                    parameters,
                    pattern,
                });
            }
            "function" => {
                self.next += 1;
                let name = self.name()?;
                let parameters = self.parameters()?;
                self.expect(":")?;
                let returns = self.type_name()?;
                let body = self.block()?;
                rules.functions.push(Function {
                    name,
                    parameters,
                    returns,
                    body,
                });
            }
            "procedure" => {
                self.next += 1;
                let name = self.name()?;
                let parameters = self.parameters()?;
                let returns = self.returns()?;
                let body = self.block()?;
                rules.procedures.push(Procedure {
                    name,
                    parameters,
                    returns,
                    body,
                });
            }
            _ => {
                return Err(
                    self.unexpected("a rule, test, pattern, function, procedure or variable")
                );
            }
        }
        Ok(())
    }

    fn typed_variable(&mut self, by_reference: bool) -> Parsed<Variable> {
        let name = self.name()?;
        self.expect(":")?;
        Ok(Variable {
            name,
            value_type: self.type_name()?,
            by_reference,
        })
    }

    fn parameters(&mut self) -> Parsed<Vec<Parameter>> {
        match self.accept("(") {
            true => self.list(")", Self::parameter),
            false => Ok(Vec::new()),
        }
    }

    fn parameter(&mut self) -> Parsed<Parameter> {
        if self.sees("-") || self.sees("<") || self.sees("?") {
            let at = self.at();
            let edge = self.edge()?;
            return match edge.element {
                Some(Element {
                    name: Some(name),
                    class: Some(class),
                    ..
                }) if !edge.moves_left && !edge.moves_right => {
                    match (class.base, &class.except[..], &class.from[..]) {
                        (ClassSource::Named(class), [], []) => {
                            let class = TypeName {
                                name: class,
                                arguments: Vec::new(),
                            };
                            Ok(Parameter::Edge(name, class, edge.shape))
                        }
                        _ => Err(at.error("a parameter needs a plain edge class")),
                    }
                }
                _ => Err(at.error("a parameter needs a name and a class")),
            };
        }
        let by_reference = self.sees_word("ref");
        if by_reference || self.sees_word("var") {
            self.next += 1;
            return self.typed_variable(by_reference).map(Parameter::Variable);
        }
        let node = self.typed_variable(false)?;
        Ok(Parameter::Node(node.name, node.value_type))
    }

    fn returns(&mut self) -> Parsed<Vec<TypeName>> {
        if !self.accept(":") {
            return Ok(Vec::new());
        }
        self.expect("(")?;
        self.list(")", Self::type_name)
    }

    /// `(parameters --- def results)`
    fn rewrite_parameters(&mut self) -> Parsed<(Vec<Parameter>, Vec<Definition>)> {
        self.expect("(")?;
        let mut parameters = Vec::new();
        while !self.sees("---") && !self.sees(")") {
            parameters.push(self.parameter()?);
            if !self.accept(",") {
                break;
            }
        }
        let mut yielded = Vec::new();
        if self.accept("---") {
            while !self.sees(")") {
                yielded.push(self.definition()?);
                if !self.accept(",") {
                    break;
                }
            }
        }
        self.expect(")")?;
        Ok((parameters, yielded))
    }

    /// `def x:T = value`, with or without `var` or `ref`.
    fn definition(&mut self) -> Parsed<Definition> {
        if !self.accept_word("def") {
            return Err(self.unexpected("'def'"));
        }
        let parameter = self.parameter()?;
        let value = self.accept("=").then(|| self.expr()).transpose()?;
        Ok(Definition { parameter, value })
    }

    // Patterns

    fn pattern(&mut self) -> Parsed<Pattern> {
        self.expect("{")?;
        let mut pattern = Pattern::default();
        let mut late = false;
        loop {
            if self.accept("}") {
                return Ok(pattern);
            }
            if !late && self.accept("---") {
                late = true;
                continue;
            }
            if self.sees_word_then("modify", "{") || self.sees_word_then("replace", "{") {
                let rewrite = self.rewrite()?;
                pattern.rewrite = Some(rewrite);
                self.expect("}")?;
                return Ok(pattern);
            }
            let item = self.pattern_item()?;
            if late && !matches!(item, PatternItem::Define(_) | PatternItem::Yield(_)) {
                return Err(self
                    .at()
                    .error("only 'def' variables and 'yield' can come after the '---'"));
            }
            let items = if late {
                &mut pattern.late_items
            } else {
                &mut pattern.items
            };
            items.push(item);
        }
    }

    fn pattern_item(&mut self) -> Parsed<PatternItem> {
        if self.sees_word_then("if", "{") {
            self.next += 2;
            let mut conditions = Vec::new();
            while !self.accept("}") {
                conditions.push(self.expr()?);
                self.expect(";")?;
            }
            return Ok(PatternItem::Conditions(conditions));
        }
        if self.sees_word_then("hom", "(") {
            self.next += 1;
            let names = self.names()?;
            self.expect(";")?;
            return Ok(PatternItem::MayCoincide(names));
        }
        if self.sees_word_then("yield", "{") {
            self.next += 1;
            return self.block().map(PatternItem::Yield);
        }
        if self.sees_word("def") {
            let definition = self.definition()?;
            self.expect(";")?;
            return Ok(PatternItem::Define(definition));
        }
        for (word, nesting) in [
            ("negative", Nesting::Negative),
            ("independent", Nesting::Independent),
            ("iterated", Nesting::Iterated),
            ("multiple", Nesting::Multiple),
            ("optional", Nesting::Optional),
        ] {
            if self.sees_word_then(word, "{") {
                let at = self.at();
                self.next += 1;
                let pattern = self.pattern()?;
                return Ok(PatternItem::Nested(at, nesting, pattern));
            }
        }
        if self.sees_word_then("alternative", "{") {
            self.next += 2;
            let mut cases = Vec::new();
            while !self.accept("}") {
                cases.push((self.name()?, self.pattern()?));
            }
            return Ok(PatternItem::Alternative(cases));
        }
        // `name:Subpattern(...)` and `:Subpattern(...)`
        let unnamed = usize::from(self.sees_name());
        if self.sees_after(unnamed, ":")
            && matches!(self.peek_after(unnamed + 1), Token::Word(w) if &**w != "typeof")
            && self.sees_after(unnamed + 2, "(")
        {
            let name = (unnamed == 1).then(|| self.name()).transpose()?;
            self.expect(":")?;
            let subpattern = self.name()?;
            let arguments = self.arguments()?;
            self.expect(";")?;
            return Ok(PatternItem::Use {
                name,
                subpattern,
                arguments,
            });
        }
        let path = self.path()?;
        self.expect(";")?;
        Ok(PatternItem::Path(path))
    }

    fn path(&mut self) -> Parsed<Path> {
        let first = self.node()?;
        let mut path = Path {
            first,
            steps: Vec::new(),
        };
        while self.sees("-")
            || self.sees("<")
            || self.sees("?")
            || self.sees("!")
            || self.sees("---")
        {
            let edge = self.edge()?;
            let node = self.node()?;
            path.steps.push((edge, node));
        }
        if path.first.is_none() && path.steps.is_empty() {
            return Err(self.unexpected("part of a pattern"));
        }
        Ok(path)
    }

    /// Nothing, if the edge before or after is left hanging.
    fn node(&mut self) -> Parsed<Option<Element>> {
        if self.accept(".") {
            return Ok(None);
        }
        match self.sees_name() || self.sees(":") {
            true => self.element().map(Some),
            false => Ok(None),
        }
    }

    fn edge(&mut self) -> Parsed<EdgeElement> {
        let at = self.at();
        let moves_left = self.accept("!");
        let backward = self.accept("<");
        let any = !backward && self.accept("?");
        self.expect("-")?;
        let element = match self.sees("-") {
            true => None,
            false => Some(self.element()?),
        };
        self.expect("-")?;
        let forward = self.accept(">");
        if any && !self.accept("?") {
            return Err(self.unexpected("'?' to end the edge"));
        }
        let moves_right = self.accept("!");
        let shape = match (any, backward, forward) {
            (true, _, false) => Shape::Any,
            (true, _, true) => return Err(at.error("an edge cannot mix '?' and '>'")),
            (_, true, true) => Shape::EitherWay,
            (_, true, false) => Shape::Backward,
            (_, false, true) => Shape::Forward,
            (_, false, false) => Shape::Undirected,
        };
        Ok(EdgeElement {
            element,
            shape,
            moves_left,
            moves_right,
            at,
        })
    }

    fn element(&mut self) -> Parsed<Element> {
        let at = self.at();
        let name = self.sees_name().then(|| self.name()).transpose()?;
        let class = self.accept(":").then(|| self.element_class()).transpose()?;
        if name.is_none() && class.is_none() {
            return Err(self.unexpected("a name or ':'"));
        }
        let values = if self.sees("@") {
            self.initial_values()?
        } else {
            Vec::new()
        };
        Ok(Element {
            name,
            class,
            values,
            at,
        })
    }

    fn element_class(&mut self) -> Parsed<ElementClass> {
        let base = if self.sees_word_then("typeof", "(") {
            self.next += 2;
            let of = self.name()?;
            self.expect(")")?;
            ClassSource::SameAs(of)
        } else if self.sees_word_then("clone", "<") {
            self.next += 1;
            ClassSource::CloneOf
        } else {
            ClassSource::Named(self.name()?)
        };
        let mut except = Vec::new();
        if self.accept("\\") {
            if self.accept("(") {
                except.push(self.name()?);
                while self.accept("+") {
                    except.push(self.name()?);
                }
                self.expect(")")?;
            } else {
                except.push(self.name()?);
            }
        }
        // A `<` before a dash begins the next edge instead.
        let from = match self.sees("<") && !self.sees_after(1, "-") {
            true => {
                self.next += 1;
                self.list(">", Self::name)?
            }
            false => Vec::new(),
        };
        Ok(ElementClass { base, except, from })
    }

    /// `@(name = value, $ = "Label")`
    fn initial_values(&mut self) -> Parsed<Vec<(Name, Expr)>> {
        self.expect("@")?;
        self.expect("(")?;
        self.list(")", |p| {
            let at = p.at();
            let name = match p.accept("$") {
                true => Name {
                    text: "$".into(),
                    at,
                },
                false => p.name()?,
            };
            p.expect("=")?;
            Ok((name, p.expr()?))
        })
    }

    // Rewrites

    fn rewrite(&mut self) -> Parsed<Rewrite> {
        let replaces = self.sees_word("replace");
        self.next += 1;
        self.expect("{")?;
        let mut rewrite = Rewrite {
            replaces,
            parameters: Vec::new(),
            yielded: Vec::new(),
            items: Vec::new(),
            late_items: Vec::new(),
        };
        let mut late = false;
        while !self.accept("}") {
            if !late && self.accept("---") {
                late = true;
                continue;
            }
            let item = self.rewrite_item()?;
            let items = if late {
                &mut rewrite.late_items
            } else {
                &mut rewrite.items
            };
            items.push(item);
        }
        Ok(rewrite)
    }

    fn rewrite_item(&mut self) -> Parsed<RewriteItem> {
        let at = self.at();
        for (word, here) in [("eval", false), ("evalhere", true)] {
            if self.sees_word_then(word, "{") {
                self.next += 1;
                let body = self.block()?;
                return Ok(RewriteItem::Evaluate { at, here, body });
            }
        }
        let item = if self.sees_word("def") {
            RewriteItem::Define(self.definition()?)
        } else if self.sees_word_then("delete", "(") {
            self.next += 1;
            RewriteItem::Delete(self.names()?)
        } else if self.sees_word_then("emit", "(") || self.sees_word_then("emithere", "(") {
            let here = self.sees_word("emithere");
            self.next += 1;
            RewriteItem::Emit {
                at,
                here,
                values: self.arguments()?,
            }
        } else if self.sees_word_then("exec", "(") {
            self.next += 1;
            RewriteItem::Execute(at, self.bracketed_sequence()?)
        } else if self.sees_word_then("return", "(") {
            self.next += 1;
            RewriteItem::Return(at, self.arguments()?)
        } else if self.sees_name() && self.sees_after(1, "(") {
            let name = self.name()?;
            self.expect("(")?;
            let mut arguments = Vec::new();
            while !self.sees("---") && !self.sees(")") {
                arguments.push(self.expr()?);
                if !self.accept(",") {
                    break;
                }
            }
            let mut yields = Vec::new();
            if self.accept("---") {
                while !self.sees(")") {
                    if !self.accept_word("yield") {
                        return Err(self.unexpected("'yield'"));
                    }
                    yields.push(self.name()?);
                    if !self.accept(",") {
                        break;
                    }
                }
            }
            self.expect(")")?;
            RewriteItem::Apply {
                name,
                arguments,
                yields,
            }
        } else {
            RewriteItem::Path(self.path()?)
        };
        self.expect(";")?;
        Ok(item)
    }

    // Statements

    fn block(&mut self) -> Parsed<Vec<Statement>> {
        self.expect("{")?;
        let mut body = Vec::new();
        while !self.accept("}") {
            body.push(self.statement(true)?);
        }
        Ok(body)
    }

    /// In a sequence's `{ ... }`, the last statement needs no semicolon.
    fn statement(&mut self, needs_end: bool) -> Parsed<Statement> {
        let at = self.at();
        if self.sees_word_then("if", "(") {
            return self.if_statement();
        }
        if self.sees_word_then("while", "(") {
            self.next += 2;
            let condition = self.expr()?;
            self.expect(")")?;
            return Ok(Statement::While {
                condition,
                body: self.block()?,
            });
        }
        if self.sees_word_then("for", "(") {
            self.next += 2;
            let variable = self.typed_variable(false)?;
            if !self.accept_word("in") {
                return Err(self.unexpected("'in'"));
            }
            if self.accept("[") {
                let from = self.expr()?;
                self.expect(":")?;
                let to = self.expr()?;
                self.expect("]")?;
                self.expect(")")?;
                return Ok(Statement::ForRange {
                    variable,
                    from,
                    to,
                    body: self.block()?,
                });
            }
            let container = self.expr()?;
            self.expect(")")?;
            return Ok(Statement::ForEach {
                variable,
                container,
                body: self.block()?,
            });
        }
        let statement = if self.sees_word("def") {
            Statement::Define(self.definition()?)
        } else if self.sees_word_then("exec", "(") {
            self.next += 1;
            Statement::Execute(at, self.bracketed_sequence()?)
        } else if self.accept_word("break") {
            Statement::Break(at)
        } else if self.accept_word("continue") {
            Statement::Continue(at)
        } else if self.accept_word("return") {
            let values = if self.sees("(") {
                self.arguments()?
            } else {
                Vec::new()
            };
            Statement::Return(at, values)
        } else if let Some(targets) = self.attempt(Self::call_targets) {
            Statement::Call {
                targets,
                call: self.call()?,
            }
        } else {
            let yields = self.accept_word("yield");
            let target = self.expr()?;
            if self.accept("=") {
                Statement::Assign {
                    target,
                    value: self.expr()?,
                    yields,
                }
            } else if !yields && matches!(target.kind, ExprKind::Call(..) | ExprKind::Method(..)) {
                Statement::Call {
                    targets: Vec::new(),
                    call: target,
                }
            } else {
                return Err(self.unexpected("'='"));
            }
        };
        if needs_end || !self.sees("}") {
            self.expect(";")?;
        }
        Ok(statement)
    }

    fn if_statement(&mut self) -> Parsed<Statement> {
        self.next += 2;
        let condition = self.expr()?;
        self.expect(")")?;
        let then = self.block()?;
        let otherwise = if !self.accept_word("else") {
            Vec::new()
        } else if self.sees_word_then("if", "(") {
            vec![self.if_statement()?]
        } else {
            self.block()?
        };
        Ok(Statement::If {
            condition,
            then,
            otherwise,
        })
    }

    /// `(a, def b:T) =`
    fn call_targets(&mut self) -> Parsed<Vec<Target>> {
        self.expect("(")?;
        let targets = self.list(")", |p| match p.sees_word("def") {
            true => p.definition().map(Target::Define),
            false => p.expr().map(Target::Existing),
        })?;
        self.expect("=").map(|()| targets)
    }

    fn call(&mut self) -> Parsed<Expr> {
        let call = self.expr()?;
        match call.kind {
            ExprKind::Call(..) | ExprKind::Method(..) => Ok(call),
            _ => Err(call.at.error("expected a procedure call")),
        }
    }

    // Expressions

    fn expr(&mut self) -> Parsed<Expr> {
        let condition = self.binary(0)?;
        if !self.accept("?") {
            return Ok(condition);
        }
        let at = condition.at.clone();
        let yes = self.expr()?;
        self.expect(":")?;
        let no = self.expr()?;
        Ok(Expr {
            kind: ExprKind::Choose(condition.into(), yes.into(), no.into()),
            at,
        })
    }

    /// Operators from loosest to tightest.
    fn binary(&mut self, level: usize) -> Parsed<Expr> {
        const LEVELS: [&[(&str, Binary)]; 10] = [
            &[("||", Binary::Or)],
            &[("&&", Binary::And)],
            &[("|", Binary::BitOr)],
            &[("^", Binary::BitXor)],
            &[("&", Binary::BitAnd)],
            &[("\\", Binary::Except)],
            &[("==", Binary::Equal), ("!=", Binary::NotEqual)],
            &[
                ("<", Binary::Less),
                ("<=", Binary::LessEqual),
                (">", Binary::Greater),
                (">=", Binary::GreaterEqual),
            ],
            &[("+", Binary::Add), ("-", Binary::Subtract)],
            &[
                ("*", Binary::Multiply),
                ("/", Binary::Divide),
                ("%", Binary::Remainder),
            ],
        ];
        const COMPARISON: usize = 7;
        let Some(operators) = LEVELS.get(level) else {
            return self.unary();
        };
        let mut left = self.binary(level + 1)?;
        loop {
            let found = operators
                .iter()
                .find(|(symbol, _)| self.accept(symbol))
                .map(|(_, operator)| *operator);
            let found = found
                .or_else(|| (level == COMPARISON && self.accept_word("in")).then_some(Binary::In));
            let Some(operator) = found else {
                return Ok(left);
            };
            let right = self.binary(level + 1)?;
            let at = left.at.clone();
            left = Expr {
                kind: ExprKind::Binary(operator, left.into(), right.into()),
                at,
            };
        }
    }

    fn unary(&mut self) -> Parsed<Expr> {
        let at = self.at();
        for (symbol, operator) in [
            ("!", Unary::Not),
            ("~", Unary::Complement),
            ("-", Unary::Negate),
        ] {
            if self.accept(symbol) {
                let value = self.unary()?;
                return Ok(Expr {
                    kind: ExprKind::Unary(operator, value.into()),
                    at,
                });
            }
        }
        // `(string)x`
        let is_cast = self.sees("(")
            && self.sees_after(2, ")")
            && matches!(self.peek_after(1), Token::Word(w) if matches!(&**w, "string" | "int" | "double" | "boolean"));
        if is_cast {
            self.next += 1;
            let to = self.type_name()?;
            self.expect(")")?;
            let value = self.unary()?;
            return Ok(Expr {
                kind: ExprKind::Cast(to, value.into()),
                at,
            });
        }
        let mut value = self.primary()?;
        loop {
            let kind = if self.accept(".") {
                let name = self.name()?;
                match self.sees("(") {
                    true => ExprKind::Method(value.into(), name, self.arguments()?),
                    false => ExprKind::Attribute(value.into(), name),
                }
            } else if self.accept("[") {
                let index = self.expr()?;
                self.expect("]")?;
                ExprKind::Index(value.into(), index.into())
            } else {
                return Ok(value);
            };
            value = Expr {
                kind,
                at: at.clone(),
            };
        }
    }

    fn primary(&mut self) -> Parsed<Expr> {
        let at = self.at();
        let literal = match self.peek() {
            Token::Int(i) => Some(Literal::Int(*i)),
            Token::Double(d) => Some(Literal::Double(*d)),
            Token::String(s) => Some(Literal::String(s.to_string())),
            Token::Word(w) => match &**w {
                "null" => Some(Literal::Null),
                "true" => Some(Literal::Boolean(true)),
                "false" => Some(Literal::Boolean(false)),
                _ => None,
            },
            _ => None,
        };
        if let Some(literal) = literal {
            self.next += 1;
            return Ok(Expr {
                kind: ExprKind::Literal(literal),
                at,
            });
        }
        if self.accept("(") {
            let inner = self.expr()?;
            self.expect(")")?;
            return Ok(inner);
        }
        if self.accept("::") {
            return Ok(Expr {
                kind: ExprKind::Global(self.name()?),
                at,
            });
        }
        if self.accept_word("new") {
            let class = self.name()?;
            let values = match self.sees("@") {
                true => self.initial_values()?,
                false => {
                    self.expect("(")?;
                    self.expect(")")?;
                    Vec::new()
                }
            };
            return Ok(Expr {
                kind: ExprKind::New(class, values),
                at,
            });
        }
        if self.sees_word_then("array", "<") {
            let array = self.type_name()?;
            self.expect("[")?;
            let items = self.list("]", Self::expr)?;
            let item = array.arguments.into_iter().next();
            let item = item.ok_or_else(|| at.error("an array has one item type"))?;
            return Ok(Expr {
                kind: ExprKind::Array(item, items),
                at,
            });
        }
        if !self.sees_name() {
            return Err(self.unexpected("a value"));
        }
        let name = self.name()?;
        let kind = if self.accept("::") {
            let item = self.name()?;
            match self.sees("(") {
                // `Math::sin(x)`
                true => {
                    let text =
                        format!("{name}::{item}", name = &*name.text, item = &*item.text).into();
                    ExprKind::Call(Name { text, at: name.at }, self.arguments()?)
                }
                false => ExprKind::EnumItem(name, item),
            }
        } else if self.sees("(") {
            ExprKind::Call(name, self.arguments()?)
        } else {
            ExprKind::Name(name)
        };
        Ok(Expr { kind, at })
    }

    // Sequences

    fn bracketed_sequence(&mut self) -> Parsed<Sequence> {
        self.expect("(")?;
        let sequence = self.sequence()?;
        self.expect(")").map(|()| sequence)
    }

    fn sequence(&mut self) -> Parsed<Sequence> {
        self.joined(0)
    }

    /// Operators from loosest to tightest.
    fn joined(&mut self, level: usize) -> Parsed<Sequence> {
        const LEVELS: [&[(&str, Join)]; 6] = [
            &[(";>", Join::ThenRight), ("<;", Join::ThenLeft)],
            &[("||", Join::LazyOr)],
            &[("&&", Join::LazyAnd)],
            &[("|", Join::Or)],
            &[("^", Join::Xor)],
            &[("&", Join::And)],
        ];
        let Some(operators) = LEVELS.get(level) else {
            return self.negated();
        };
        let mut left = self.joined(level + 1)?;
        loop {
            let random = self.sees("$");
            let found = operators
                .iter()
                .find(|(symbol, _)| self.sees_after(usize::from(random), symbol));
            let Some((_, operator)) = found else {
                return Ok(left);
            };
            self.next += 1 + usize::from(random);
            let right = self.joined(level + 1)?;
            left = Sequence::Binary {
                operator: *operator,
                random,
                left: left.into(),
                right: right.into(),
            };
        }
    }

    fn negated(&mut self) -> Parsed<Sequence> {
        if self.accept("!") {
            return self.negated().map(|s| Sequence::Not(s.into()));
        }
        let mut sequence = self.single_sequence()?;
        loop {
            let (least, most) = if self.accept("*") {
                (0, None)
            } else if self.accept("+") {
                (1, None)
            } else if self.accept("[") {
                let at = self.at();
                let least = self.whole_number()?;
                let most = match self.accept(":") {
                    false => Some(least),
                    true if self.accept("*") => None,
                    true => Some(self.whole_number()?),
                };
                self.expect("]")?;
                let count =
                    |n: i32| u32::try_from(n).map_err(|_| at.error("this cannot be negative"));
                (count(least)?, most.map(count).transpose()?)
            } else {
                break;
            };
            sequence = Sequence::Repeat {
                body: sequence.into(),
                least,
                most,
            };
        }
        while self.accept("=>") {
            sequence = Sequence::Store(sequence.into(), self.sequence_variable()?);
        }
        Ok(sequence)
    }

    fn sequence_variable(&mut self) -> Parsed<SequenceVariable> {
        let is_global = self.accept("::");
        let name = self.name()?;
        let value_type = self.accept(":").then(|| self.type_name()).transpose()?;
        Ok(SequenceVariable {
            name,
            value_type,
            is_global,
        })
    }

    fn single_sequence(&mut self) -> Parsed<Sequence> {
        let outputs = self.attempt(|p| {
            p.expect("(")?;
            let outputs = p.list(")", Self::sequence_variable)?;
            p.expect("=").map(|()| outputs)
        });
        if let Some(outputs) = outputs {
            return self.application(outputs);
        }
        if self.sees("(") {
            return self.bracketed_sequence();
        }
        if self.accept("{") {
            let mut body = Vec::new();
            while !self.accept("}") {
                body.push(self.statement(false)?);
            }
            return Ok(Sequence::Compute(body));
        }
        if self.sees("$") && self.sees_after(1, ".") {
            self.next += 2;
            self.expect("(")?;
            let choices = self.list(")", |p| {
                let weight = match *p.peek() {
                    Token::Double(weight) => weight,
                    Token::Int(weight) => weight.into(),
                    _ => return Err(p.unexpected("a weight")),
                };
                p.next += 1;
                Ok((weight, p.sequence()?))
            })?;
            return Ok(Sequence::Weighted(choices));
        }
        for (word, value) in [("true", true), ("false", false)] {
            if self.accept_word(word) {
                return Ok(Sequence::Literal(value));
            }
        }
        if self.sees_word_then("if", "{") {
            self.next += 2;
            let condition = self.sequence()?.into();
            self.expect(";")?;
            let then = self.sequence()?.into();
            let otherwise = self
                .accept(";")
                .then(|| self.sequence())
                .transpose()?
                .map(Box::new);
            self.expect("}")?;
            return Ok(Sequence::If {
                condition,
                then,
                otherwise,
            });
        }
        if self.sees_word_then("while", "{") {
            self.next += 2;
            let condition = self.sequence()?.into();
            self.expect(";")?;
            let body = self.sequence()?.into();
            self.expect("}")?;
            return Ok(Sequence::While { condition, body });
        }
        if self.sees_word_then("for", "{") {
            self.next += 2;
            let variable = self.typed_variable(false)?;
            if !self.accept_word("in") {
                return Err(self.unexpected("'in'"));
            }
            if self.accept("[") {
                self.expect("?")?;
                let rule = self.name()?;
                let arguments = if self.sees("(") {
                    self.arguments()?
                } else {
                    Vec::new()
                };
                self.expect("]")?;
                self.expect(";")?;
                let body = self.sequence()?.into();
                self.expect("}")?;
                return Ok(Sequence::ForMatches {
                    variable,
                    rule,
                    arguments,
                    body,
                });
            }
            let container = self.expr()?;
            self.expect(";")?;
            let body = self.sequence()?.into();
            self.expect("}")?;
            return Ok(Sequence::ForEach {
                variable,
                container,
                body,
            });
        }
        if self.accept_word("in") {
            let graph = self.expr()?;
            self.expect("{")?;
            let body = self.sequence()?.into();
            self.expect("}")?;
            return Ok(Sequence::Within { graph, body });
        }
        // `x:T`, `x = value` and `x:T = value`
        let is_variable = self.sees("::")
            || self.sees_name() && (self.sees_after(1, ":") || self.sees_after(1, "="));
        if is_variable {
            let target = self.sequence_variable()?;
            if self.accept("=") {
                return Ok(Sequence::Assign {
                    target,
                    value: self.expr()?,
                });
            }
            return match target {
                SequenceVariable {
                    name,
                    value_type: Some(value_type),
                    is_global: false,
                } => Ok(Sequence::Declare(Variable {
                    name,
                    value_type,
                    by_reference: false,
                })),
                _ => Err(self.unexpected("'='")),
            };
        }
        self.application(Vec::new())
    }

    fn application(&mut self, outputs: Vec<SequenceVariable>) -> Parsed<Sequence> {
        let how = if self.accept("$") {
            let at = self.at();
            let count = if self.sees("[") {
                1
            } else {
                self.whole_number()?
            };
            self.expect("[")?;
            Apply::Random(u32::try_from(count).map_err(|_| at.error("this cannot be negative"))?)
        } else if self.accept("[") {
            if self.accept("?") {
                Apply::TestAll
            } else {
                Apply::All
            }
        } else if self.accept("?") {
            Apply::TestOnly
        } else {
            Apply::First
        };
        let rule = self.name()?;
        let arguments = if self.sees("(") {
            self.arguments()?
        } else {
            Vec::new()
        };
        if matches!(how, Apply::All | Apply::TestAll | Apply::Random(_)) {
            self.expect("]")?;
        }
        Ok(Sequence::Apply {
            outputs,
            rule,
            arguments,
            how,
        })
    }
}

/// Whether matching is all that comes of a pattern, but for what it returns.
fn only_looks(pattern: &Pattern) -> bool {
    let is_return = |item: &RewriteItem| matches!(item, RewriteItem::Return(..));
    let changes_nothing = pattern.rewrite.as_ref().is_none_or(|rewrite| {
        !rewrite.replaces
            && rewrite
                .items
                .iter()
                .chain(&rewrite.late_items)
                .all(is_return)
    });
    let mut items = pattern.items.iter().chain(&pattern.late_items);
    changes_nothing
        && items.all(|item| match item {
            PatternItem::Nested(_, _, inner) => only_looks(inner),
            PatternItem::Alternative(cases) => cases.iter().all(|(_, case)| only_looks(case)),
            _ => true,
        })
}
