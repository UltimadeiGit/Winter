//! The classes a graph's elements belong to.

use std::{collections::HashMap, ops::Index, sync::Arc};

use crate::{
    Value,
    syntax::{
        Error, Name,
        ast::{self, Binary, ClassKind, Expr, ExprKind, Literal, Unary},
    },
};

/// A class, numbered within its own kind: nodes, edges and objects each count
/// from 0, which is the class all others of the kind derive from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TypeId(pub(crate) u16);

impl TypeId {
    #[inline]
    pub(crate) fn index(self) -> usize {
        self.0 as usize
    }

    /// Its number among the classes of its kind, which is its place in the model's
    /// list of them.
    pub fn number(self) -> u16 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Could be either. Only for abstract classes.
    Arbitrary,
    Directed,
    Undirected,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ValueType {
    Boolean,
    Int,
    Double,
    String,
    Enum(u16),
    Node(TypeId),
    Edge(TypeId),
    Object(TypeId),
    Graph,
    Array(Box<ValueType>),
}

#[derive(Clone, Debug)]
pub struct Attribute {
    pub name: String,
    pub value_type: ValueType,
    pub slot: usize,
    /// Which declaration this came from, shared by every class inheriting it.
    declaration: usize,
}

#[derive(Clone, Debug)]
pub struct Class {
    pub name: String,
    pub is_abstract: bool,
    pub is_const: bool,
    /// Only meaningful for edges.
    pub direction: Direction,
    /// Inherited ones included.
    pub attributes: Vec<Attribute>,
    /// By slot.
    pub(crate) defaults: Option<Arc<[Value]>>,
}

impl Class {
    pub fn attribute(&self, name: &str) -> Option<&Attribute> {
        self.attributes.iter().find(|a| a.name == name)
    }

    /// Where an attribute is kept. Derived classes keep it in the same place.
    pub fn slot(&self, name: &str) -> Option<usize> {
        self.attribute(name).map(|a| a.slot)
    }

    pub(crate) fn has(&self, attribute: &Attribute) -> bool {
        self.attributes
            .iter()
            .any(|a| a.declaration == attribute.declaration)
    }
}

/// All classes of one kind.
#[derive(Clone, Debug, Default)]
pub struct Classes {
    classes: Vec<Class>,
    by_name: HashMap<String, TypeId>,
    /// One row of bits per class: the classes it derives from, and itself.
    ancestors: Vec<u64>,
    words: usize,
    subclasses: Vec<Vec<TypeId>>,
}

impl Index<TypeId> for Classes {
    type Output = Class;

    fn index(&self, class: TypeId) -> &Class {
        &self.classes[class.index()]
    }
}

pub(crate) trait ClassTable {
    fn table(&self) -> &Classes;
}

impl ClassTable for Classes {
    fn table(&self) -> &Classes {
        self
    }
}

impl Classes {
    pub fn iter(&self) -> impl Iterator<Item = (TypeId, &Class)> {
        self.classes
            .iter()
            .enumerate()
            .map(|(i, class)| (TypeId(i as u16), class))
    }

    pub fn find(&self, name: &str) -> Option<TypeId> {
        self.by_name.get(name).copied()
    }

    #[allow(clippy::len_without_is_empty)] // There is always a root class.
    pub fn len(&self) -> usize {
        self.classes.len()
    }

    /// Whether a class is, or derives from, another.
    #[inline]
    pub fn is_a(&self, class: TypeId, ancestor: TypeId) -> bool {
        let bits = self.ancestors[class.index() * self.words + ancestor.index() / 64];
        bits >> (ancestor.index() % 64) & 1 == 1
    }

    /// The class itself and everything derived from it, except abstract ones,
    /// which have no elements.
    pub fn subclasses(&self, class: TypeId) -> &[TypeId] {
        &self.subclasses[class.index()]
    }
}

#[derive(Clone, Debug)]
pub struct Enum {
    pub name: String,
    pub items: Vec<(String, i32)>,
}

#[derive(Clone, Debug)]
pub struct Model {
    pub nodes: Classes,
    pub edges: Classes,
    pub objects: Classes,
    pub enums: Vec<Enum>,
}

impl Model {
    /// Checks and lays out the classes of a parsed model.
    pub fn new(source: &ast::Model) -> Result<Self, Error> {
        let mut model = Self {
            nodes: Classes::default(),
            edges: Classes::default(),
            objects: Classes::default(),
            enums: Vec::new(),
        };
        for item in &source.enums {
            if model.find_enum(&item.name).is_some() {
                return Err(item.name.error("this enum is declared twice"));
            }
            let mut next = 0;
            let mut items: Vec<(String, i32)> = Vec::new();
            for (name, number) in &item.items {
                if items.iter().any(|(n, _)| **n == *name.text) {
                    return Err(name.error("this item is declared twice"));
                }
                let number = number.unwrap_or(next);
                items.push((name.to_string(), number));
                next = number.wrapping_add(1);
            }
            model.enums.push(Enum {
                name: item.name.to_string(),
                items,
            });
        }
        // Classes can mention each other in any order, so name them all first.
        for (kind, roots) in [
            (
                ClassKind::Node,
                &[("Node", Direction::Arbitrary, false)][..],
            ),
            (
                ClassKind::Edge,
                &[
                    ("AEdge", Direction::Arbitrary, true),
                    ("Edge", Direction::Directed, false),
                    ("UEdge", Direction::Undirected, false),
                ],
            ),
            (
                ClassKind::Object,
                &[("Object", Direction::Arbitrary, false)],
            ),
        ] {
            let classes = model.kind_mut(kind);
            for &(name, direction, is_abstract) in roots {
                classes.declare(name, direction, is_abstract, false);
            }
            for class in source.classes.iter().filter(|c| c.kind == kind) {
                if classes.find(&class.name).is_some() {
                    return Err(class.name.error("this class is declared twice"));
                }
                if classes.len() == usize::from(u16::MAX) {
                    return Err(class.name.error("there are too many classes"));
                }
                classes.declare(
                    &class.name,
                    class.direction,
                    class.is_abstract,
                    class.is_const,
                );
            }
        }
        for kind in [ClassKind::Node, ClassKind::Edge, ClassKind::Object] {
            let declared: Vec<_> = source.classes.iter().filter(|c| c.kind == kind).collect();
            model.lay_out(kind, &declared)?;
        }
        Ok(model)
    }

    pub fn find_enum(&self, name: &str) -> Option<u16> {
        self.enums
            .iter()
            .position(|e| e.name == name)
            .map(|i| i as u16)
    }

    /// The value of an enum item.
    pub fn enum_item(&self, name: &str, item: &str) -> Option<Value> {
        let id = self.find_enum(name)?;
        let (_, number) = self.enums[usize::from(id)]
            .items
            .iter()
            .find(|(n, _)| n == item)?;
        Some(Value::Enum(id, *number))
    }

    fn kind(&self, kind: ClassKind) -> &Classes {
        match kind {
            ClassKind::Node => &self.nodes,
            ClassKind::Edge => &self.edges,
            ClassKind::Object => &self.objects,
        }
    }

    fn kind_mut(&mut self, kind: ClassKind) -> &mut Classes {
        match kind {
            ClassKind::Node => &mut self.nodes,
            ClassKind::Edge => &mut self.edges,
            ClassKind::Object => &mut self.objects,
        }
    }

    fn lay_out(&mut self, kind: ClassKind, declared: &[&ast::Class]) -> Result<(), Error> {
        let count = self.kind(kind).len();
        let built_in = count - declared.len();
        let parents = self.parents(kind, declared)?;
        let order = parents_first(&parents, built_in, declared)?;

        let words = count.div_ceil(64);
        let mut ancestors = vec![0u64; count * words];
        for &c in &order {
            for parent in &parents[c] {
                for w in 0..words {
                    ancestors[c * words + w] |= ancestors[parent.index() * words + w];
                }
            }
            ancestors[c * words + c / 64] |= 1 << (c % 64);
        }

        // Gather each class's attributes from its parents, then its own.
        let mut attributes: Vec<Vec<Attribute>> = vec![Vec::new(); count];
        let mut declarations = 0;
        for &c in &order {
            let mut all: Vec<Attribute> = Vec::new();
            for parent in &parents[c] {
                for attribute in &attributes[parent.index()] {
                    match all.iter().find(|a| a.name == attribute.name) {
                        None => all.push(attribute.clone()),
                        Some(same) if same.declaration == attribute.declaration => {}
                        Some(_) => {
                            let name = &declared[c - built_in].name;
                            let problem = format!(
                                "inherits two different attributes called '{}'",
                                attribute.name
                            );
                            return Err(name.error(problem));
                        }
                    }
                }
            }
            if c >= built_in {
                for attribute in &declared[c - built_in].attributes {
                    if all.iter().any(|a| a.name == *attribute.name.text) {
                        return Err(attribute.name.error("this attribute already exists"));
                    }
                    all.push(Attribute {
                        name: attribute.name.to_string(),
                        value_type: self.value_type(&attribute.value_type)?,
                        slot: 0,
                        declaration: declarations,
                    });
                    declarations += 1;
                }
            }
            attributes[c] = all;
        }

        // An attribute sits in the same slot in every class that has it, so
        // reading one never needs to look the class up. Attributes that never
        // meet in one class can share a slot.
        let mut meets = vec![Vec::new(); declarations];
        for class in &attributes {
            for a in class {
                meets[a.declaration].extend(
                    class
                        .iter()
                        .map(|b| b.declaration)
                        .filter(|&b| b < a.declaration),
                );
            }
        }
        let mut slots: Vec<usize> = Vec::with_capacity(declarations);
        for others in &meets {
            let free = (0..).find(|slot| others.iter().all(|&b| slots[b] != *slot));
            slots.push(free.expect("some slot is free"));
        }

        let mut defaults: Vec<Vec<Value>> = vec![Vec::new(); count];
        for &c in &order {
            for a in &mut attributes[c] {
                a.slot = slots[a.declaration];
            }
            let size = attributes[c].iter().map(|a| a.slot + 1).max().unwrap_or(0);
            let mut values = vec![Value::Null; size];
            for a in &attributes[c] {
                // The first parent to have the attribute decides.
                let inherited = parents[c].iter().find_map(|p| {
                    let has = attributes[p.index()]
                        .iter()
                        .any(|b| b.declaration == a.declaration);
                    has.then(|| defaults[p.index()][a.slot].clone())
                });
                values[a.slot] = inherited.unwrap_or_else(|| self.initial(&a.value_type));
            }
            if c >= built_in {
                let class = declared[c - built_in];
                let own = class
                    .attributes
                    .iter()
                    .filter_map(|a| Some((&a.name, a.default.as_ref()?)));
                for (name, value) in own.chain(class.overrides.iter().map(|(n, v)| (n, v))) {
                    let a = attributes[c]
                        .iter()
                        .find(|a| a.name == *name.text)
                        .ok_or_else(|| {
                            name.error("there is no attribute with this name to give a value")
                        })?;
                    values[a.slot] = self.constant(value, &a.value_type)?;
                }
            }
            defaults[c] = values;
        }

        let classes = self.kind_mut(kind);
        classes.ancestors = ancestors;
        classes.words = words;
        for (class, (attributes, defaults)) in classes
            .classes
            .iter_mut()
            .zip(attributes.into_iter().zip(defaults))
        {
            class.attributes = attributes;
            class.defaults = (!defaults.is_empty()).then(|| defaults.into());
        }
        let ids = || (0..count as u16).map(TypeId);
        classes.subclasses = ids()
            .map(|class| {
                ids()
                    .filter(|&c| classes.is_a(c, class) && !classes[c].is_abstract)
                    .collect()
            })
            .collect();
        Ok(())
    }

    fn parents(
        &self,
        kind: ClassKind,
        declared: &[&ast::Class],
    ) -> Result<Vec<Vec<TypeId>>, Error> {
        let classes = self.kind(kind);
        let mut parents = match kind {
            ClassKind::Edge => vec![vec![], vec![TypeId(0)], vec![TypeId(0)]],
            _ => vec![vec![]],
        };
        for class in declared {
            let mut own = Vec::new();
            for name in &class.parents {
                let parent = classes
                    .find(name)
                    .ok_or_else(|| name.error("there is no class with this name"))?;
                if classes[parent].is_const {
                    return Err(name.error("nothing can derive from a const class"));
                }
                let direction = classes[parent].direction;
                if kind == ClassKind::Edge
                    && direction != Direction::Arbitrary
                    && direction != class.direction
                {
                    return Err(name.error("a directed edge class cannot derive from an undirected one, or the reverse"));
                }
                own.push(parent);
            }
            if own.is_empty() {
                own.push(TypeId(match (kind, class.direction) {
                    (ClassKind::Edge, Direction::Directed) => 1,
                    (ClassKind::Edge, Direction::Undirected) => 2,
                    _ => 0,
                }));
            }
            parents.push(own);
        }
        Ok(parents)
    }

    /// What a type name in a model or rule stands for.
    pub(crate) fn value_type(&self, source: &ast::TypeName) -> Result<ValueType, Error> {
        let name = &source.name;
        if &*name.text == "array" {
            return match &source.arguments[..] {
                [item] => Ok(ValueType::Array(Box::new(self.value_type(item)?))),
                _ => Err(name.error("an array has one item type")),
            };
        }
        if !source.arguments.is_empty() {
            return Err(name.error("Winter does not support this container type yet"));
        }
        Ok(match &*name.text {
            "boolean" => ValueType::Boolean,
            "int" => ValueType::Int,
            "double" => ValueType::Double,
            "string" => ValueType::String,
            "graph" => ValueType::Graph,
            text => {
                let found = self
                    .find_enum(text)
                    .map(ValueType::Enum)
                    .or_else(|| self.nodes.find(text).map(ValueType::Node))
                    .or_else(|| self.edges.find(text).map(ValueType::Edge))
                    .or_else(|| self.objects.find(text).map(ValueType::Object));
                found.ok_or_else(|| name.error("there is no type with this name"))?
            }
        })
    }

    /// The value something has before it is given one. As in GrGen, text starts
    /// as null, and an enum at 0 even if that is none of its items.
    pub(crate) fn initial(&self, value_type: &ValueType) -> Value {
        match value_type {
            ValueType::Boolean => Value::Boolean(false),
            ValueType::Int => Value::Int(0),
            ValueType::Double => Value::Double(0.0),
            ValueType::Enum(id) => Value::Enum(*id, 0),
            ValueType::Array(_) => Value::Array(Arc::default()),
            ValueType::String
            | ValueType::Node(_)
            | ValueType::Edge(_)
            | ValueType::Object(_)
            | ValueType::Graph => Value::Null,
        }
    }

    fn constant(&self, source: &Expr, expected: &ValueType) -> Result<Value, Error> {
        use ValueType as T;
        let value = self.evaluate(source)?;
        let suits = match (&value, expected) {
            (Value::Int(i), T::Double) => return Ok(Value::Double((*i).into())),
            (Value::Enum(id, _), T::Enum(wanted)) => id == wanted,
            (
                Value::Null,
                T::String | T::Array(_) | T::Node(_) | T::Edge(_) | T::Object(_) | T::Graph,
            )
            | (Value::Boolean(_), T::Boolean)
            | (Value::Int(_), T::Int)
            | (Value::Double(_), T::Double)
            | (Value::String(_), T::String)
            | (Value::Array(_), T::Array(_)) => true,
            _ => false,
        };
        suits.then_some(value).ok_or_else(|| {
            source
                .at
                .error("this value does not suit the attribute's type")
        })
    }

    /// Works out a default, which can only use constants.
    fn evaluate(&self, source: &Expr) -> Result<Value, Error> {
        let unsuitable = || source.at.error("a default can only use constants");
        Ok(match &source.kind {
            ExprKind::Literal(literal) => match literal {
                Literal::Null => Value::Null,
                Literal::Boolean(b) => Value::Boolean(*b),
                Literal::Int(i) => Value::Int(*i),
                Literal::Double(d) => Value::Double(*d),
                Literal::String(s) => Value::from(&**s),
            },
            ExprKind::EnumItem(name, item) => self
                .enum_item(name, item)
                .ok_or_else(|| item.error("there is no such enum item"))?,
            ExprKind::Unary(Unary::Negate, value) => match self.evaluate(value)? {
                Value::Int(i) => Value::Int(i.wrapping_neg()),
                Value::Double(d) => Value::Double(-d),
                _ => return Err(unsuitable()),
            },
            ExprKind::Binary(operator, a, b) => {
                match (operator, self.evaluate(a)?, self.evaluate(b)?) {
                    (Binary::Add, Value::Int(a), Value::Int(b)) => Value::Int(a.wrapping_add(b)),
                    (Binary::Subtract, Value::Int(a), Value::Int(b)) => {
                        Value::Int(a.wrapping_sub(b))
                    }
                    (Binary::Multiply, Value::Int(a), Value::Int(b)) => {
                        Value::Int(a.wrapping_mul(b))
                    }
                    (Binary::Add, Value::Double(a), Value::Double(b)) => Value::Double(a + b),
                    (Binary::Subtract, Value::Double(a), Value::Double(b)) => Value::Double(a - b),
                    (Binary::Multiply, Value::Double(a), Value::Double(b)) => Value::Double(a * b),
                    (Binary::Divide, Value::Double(a), Value::Double(b)) => Value::Double(a / b),
                    _ => return Err(unsuitable()),
                }
            }
            ExprKind::Array(item, items) => {
                let item = self.value_type(item)?;
                let items: Result<Vec<_>, _> =
                    items.iter().map(|i| self.constant(i, &item)).collect();
                Value::Array(Arc::new(items?))
            }
            _ => return Err(unsuitable()),
        })
    }
}

impl Classes {
    fn declare(&mut self, name: &str, direction: Direction, is_abstract: bool, is_const: bool) {
        self.by_name
            .insert(name.into(), TypeId(self.classes.len() as u16));
        self.classes.push(Class {
            name: name.into(),
            is_abstract,
            is_const,
            direction,
            attributes: Vec::new(),
            defaults: None,
        });
    }
}

/// Puts classes in an order where each comes after everything it derives from.
fn parents_first(
    parents: &[Vec<TypeId>],
    built_in: usize,
    declared: &[&ast::Class],
) -> Result<Vec<usize>, Error> {
    let mut order: Vec<usize> = Vec::new();
    let mut placed = vec![false; parents.len()];
    while order.len() < parents.len() {
        let before = order.len();
        for c in 0..parents.len() {
            if !placed[c] && parents[c].iter().all(|p| placed[p.index()]) {
                placed[c] = true;
                order.push(c);
            }
        }
        if order.len() == before {
            let stuck = placed.iter().position(|p| !p).expect("some are not placed");
            let name: &Name = &declared[stuck - built_in].name;
            return Err(name.error("this class derives from itself"));
        }
    }
    Ok(order)
}
