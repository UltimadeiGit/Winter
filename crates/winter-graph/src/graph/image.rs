//! Graphs written down by name, to be kept and read back, also by a program whose classes are no
//! longer quite the same.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    sync::Arc,
};

use super::{EdgeSlot, Graph, NONE, NodeSlot, ObjectSlot, SOURCE, TARGET, Values};
use crate::{
    EdgeId, GraphId, Model, NodeId, ObjectId, Program, TypeId, Value, ValueType, model::Classes,
};

/// Graphs inside graphs inside graphs, at most.
const DEEPEST: usize = 8;

/// All that a graph is, in plain data. Classes, attributes and enum items are there by name, and
/// everything is in the order in which rules would find it, so that a graph read back from it goes
/// on just as the first would have.
///
/// With the feature `serde` it can be written in any format in which data describes itself, such as JSON.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct Image {
    pub nodes: Elements,
    pub edges: Elements,
    /// The places of all edges, node by node, as each node has those that start there, and those
    /// that end there.
    pub around: [Vec<u32>; 2],
    /// Their places are their numbers.
    pub objects: Vec<Group>,
    pub globals: Vec<(String, Kept)>,
    pub graphs: Vec<Image>,
    pub random: u64,
    pub deletions: u64,
}

#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct Elements {
    /// How often each place has been given up.
    pub generations: Vec<u32>,
    /// The places that nothing is at, the one to be used next at the end.
    pub free: Vec<u32>,
    pub groups: Vec<Group>,
}

/// Everything of exactly one class.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct Group {
    pub class: String,
    pub places: Vec<u32>,
    /// Where the next search begins, if one stopped half way.
    pub start: Option<u32>,
    /// For edges, the places of the nodes at both ends.
    pub ends: Vec<[u32; 2]>,
    pub columns: Vec<Column>,
}

/// One attribute of all that differ from the class's default in it. Whatever isn't here has the
/// default, which may be another by the time that it is read.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct Column {
    pub name: String,
    /// Which of the group's.
    pub of: Vec<u32>,
    pub is: Vec<Kept>,
}

/// A value, written down.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Kept {
    #[cfg_attr(feature = "serde", serde(rename = "0"))]
    Null,
    #[cfg_attr(feature = "serde", serde(rename = "b"))]
    Boolean(bool),
    #[cfg_attr(feature = "serde", serde(rename = "i"))]
    Int(i32),
    #[cfg_attr(feature = "serde", serde(rename = "d", with = "exact"))]
    Double(f64),
    #[cfg_attr(feature = "serde", serde(rename = "s"))]
    String(String),
    /// The enum, the item, and its number, which may be none of the enum's.
    #[cfg_attr(feature = "serde", serde(rename = "e"))]
    Enum(String, Option<String>, i32),
    #[cfg_attr(feature = "serde", serde(rename = "n"))]
    Node(u64),
    #[cfg_attr(feature = "serde", serde(rename = "l"))]
    Edge(u64),
    #[cfg_attr(feature = "serde", serde(rename = "o"))]
    Object(u32),
    #[cfg_attr(feature = "serde", serde(rename = "g"))]
    Graph(u32),
    #[cfg_attr(feature = "serde", serde(rename = "a"))]
    Array(Vec<Kept>),
    #[cfg_attr(feature = "serde", serde(rename = "nt"))]
    NodeType(String),
    #[cfg_attr(feature = "serde", serde(rename = "et"))]
    EdgeType(String),
}

/// JSON has no infinity, and makes nothing of it without a word.
#[cfg(feature = "serde")]
mod exact {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[derive(Serialize, Deserialize)]
    #[serde(untagged)]
    enum Number {
        Plain(f64),
        Bits(String),
    }

    pub fn serialize<S: Serializer>(value: &f64, to: S) -> Result<S::Ok, S::Error> {
        match value.is_finite() {
            true => value.serialize(to),
            false => format!("{:x}", value.to_bits()).serialize(to),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<f64, D::Error> {
        match Number::deserialize(from)? {
            Number::Plain(value) => Ok(value),
            Number::Bits(text) => u64::from_str_radix(&text, 16)
                .map(f64::from_bits)
                .map_err(serde::de::Error::custom),
        }
    }
}

/// What the program that reads an image has no place for, which was left out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Losses {
    /// Classes of nodes, of edges and of objects that are gone, and of how many of each.
    pub classes: BTreeMap<String, usize>,
    /// Attributes that are gone, as class and name.
    pub attributes: BTreeSet<(String, String)>,
    /// Items that an enum no longer has, as enum and item. Their attributes have the default.
    pub items: BTreeSet<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImageError {
    /// It contradicts itself, so it is not what was written.
    Damaged(&'static str),
    /// An attribute has another type now, and this value means nothing in it.
    Unsuitable { class: String, attribute: String },
}

impl fmt::Display for ImageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Damaged(why) => write!(f, "it is damaged: {why}"),
            Self::Unsuitable { class, attribute } => {
                write!(f, "'{attribute}' of {class} has another type now")
            }
        }
    }
}

impl std::error::Error for ImageError {}

use ImageError::Damaged;

impl super::ClassList {
    /// Where the next search begins, if that isn't the end. At or past the end means the end.
    fn begins(&self) -> Option<u32> {
        (self.start < self.len()).then_some(self.start)
    }
}

impl Image {
    /// Whether anything in it, or in a graph inside it, is of a class.
    pub fn has(&self, class: &str) -> bool {
        let mut groups = self.nodes.groups.iter().chain(&self.edges.groups);
        groups.any(|g| g.class == class && !g.places.is_empty())
            || self.graphs.iter().any(|g| g.has(class))
    }
}

impl Program {
    /// Writes down a graph and all graphs inside it.
    ///
    /// # Panics
    /// If rules are at work inside one of them.
    pub fn image(&self, graph: &Graph) -> Image {
        let model = &*graph.model;
        let names = self.globals.iter().map(|(name, _)| name.to_string());
        let around = [SOURCE, TARGET].map(|end| {
            let nodes = (0..graph.nodes.len()).filter_map(|n| graph.node_at(n));
            nodes
                .flat_map(|n| graph.around(n, end).map(EdgeId::place))
                .collect()
        });
        let mut objects: Vec<Group> = Vec::new();
        for (class, kind) in model.objects.iter() {
            let of: Vec<u32> = (0..graph.objects.len())
                .filter(|&o| graph.objects.get(o).class == class)
                .collect();
            let values = |o| &graph.objects.get(o).values;
            objects.extend((!of.is_empty()).then(|| Group {
                class: kind.name.clone(),
                columns: columns(model, &model.objects, class, &of, values),
                places: of,
                ..Group::default()
            }));
        }
        let mut nodes = Elements {
            generations: graph.nodes.iter().map(|n| n.generation).collect(),
            free: graph.free_nodes.iter().copied().collect(),
            groups: Vec::new(),
        };
        for (class, kind) in model.nodes.iter() {
            let list = &graph.nodes_by_class[class.index()];
            if list.len() == 0 {
                continue;
            }
            let places: Vec<u32> = list.iter().copied().collect();
            nodes.groups.push(Group {
                class: kind.name.clone(),
                start: list.begins(),
                columns: columns(model, &model.nodes, class, &places, |n| {
                    graph.node_values.get(n)
                }),
                places,
                ends: Vec::new(),
            });
        }
        let mut edges = Elements {
            generations: graph.edges.iter().map(|e| e.generation).collect(),
            free: graph.free_edges.iter().copied().collect(),
            groups: Vec::new(),
        };
        for (class, kind) in model.edges.iter() {
            let list = &graph.edges_by_class[class.index()];
            if list.len() == 0 {
                continue;
            }
            let places: Vec<u32> = list.iter().copied().collect();
            edges.groups.push(Group {
                class: kind.name.clone(),
                start: list.begins(),
                ends: places.iter().map(|&e| graph.edges.get(e).ends).collect(),
                columns: columns(model, &model.edges, class, &places, |e| {
                    graph.edge_values.get(e)
                }),
                places,
            });
        }
        Image {
            nodes,
            edges,
            around,
            objects,
            globals: names
                .zip(graph.globals.iter().map(|v| kept(model, v)))
                .collect(),
            graphs: (0..graph.graphs.len())
                .map(|g| self.image(graph.graph(GraphId(g))))
                .collect(),
            random: graph.random,
            deletions: graph.deletions,
        }
    }

    /// Makes a graph from an image, and says what of it had no place in this program's model. What the
    /// image lacks has its default. Nothing in an image makes this panic, or take up more memory than
    /// some multiple of the image's own.
    ///
    /// # Errors
    /// If the image contradicts itself, or has a value that can't be made to suit its attribute.
    pub fn restore(&self, image: &Image) -> Result<(Graph, Losses), ImageError> {
        let mut losses = Losses::default();
        let graph = self.restore_in(image, &mut losses, 0)?;
        Ok((graph, losses))
    }

    fn restore_in(
        &self,
        image: &Image,
        losses: &mut Losses,
        depth: usize,
    ) -> Result<Graph, ImageError> {
        if depth > DEEPEST {
            return Err(Damaged("graphs lie too deep in each other"));
        }
        let mut graph = self.new_graph();
        let model = self.model.clone();
        for inside in &image.graphs {
            let inside = self.restore_in(inside, losses, depth + 1)?;
            graph.add_graph(inside);
        }
        graph.random = image.random;
        graph.deletions = image.deletions;

        let nodes = put_nodes(&mut graph, &image.nodes, losses)?;
        let edges = put_edges(&mut graph, image, losses)?;
        let objects = put_objects(&mut graph, &image.objects, losses)?;

        // References can only be told from strays once everything is there.
        let mut reader = Reader {
            graph: &graph,
            losses,
        };
        let node_values = reader.read(&model.nodes, &nodes)?;
        let edge_values = reader.read(&model.edges, &edges)?;
        let object_values = reader.read(&model.objects, &objects)?;
        let mut globals = graph.globals.clone();
        for ((name, wanted), global) in self.globals.iter().zip(&mut globals) {
            let found = image.globals.iter().find(|(n, _)| **n == **name);
            if let Some((_, value)) = found
                && let Some(value) = reader.value(value, wanted, ("a global variable", name))?
            {
                *global = value;
            }
        }
        graph.globals = globals;
        for (place, slot, value) in node_values {
            write(graph.node_values.get_mut(place), slot, value);
        }
        for (place, slot, value) in edge_values {
            write(graph.edge_values.get_mut(place), slot, value);
        }
        for (place, slot, value) in object_values {
            write(&mut graph.objects.get_mut(place).values, slot, value);
        }
        Ok(graph)
    }
}

fn write(values: &mut Values, slot: usize, value: Value) {
    if let Some(values) = values {
        Arc::make_mut(values)[slot] = value;
    }
}

/// Groups of an image with what their classes are now.
type Placed<'a> = Vec<(TypeId, &'a Group)>;

/// The class with a name, if there can be anything of it.
fn class_of(
    classes: &Classes,
    group: &Group,
    losses: &mut Losses,
    known: &mut BTreeSet<TypeId>,
) -> Result<Option<TypeId>, ImageError> {
    let class = classes.find(&group.class);
    let Some(class) = class.filter(|c| !classes[*c].is_abstract) else {
        *losses.classes.entry(group.class.clone()).or_default() += group.places.len();
        return Ok(None);
    };
    match known.insert(class) {
        true => Ok(Some(class)),
        false => Err(Damaged("a class is there twice")),
    }
}

/// Sees that every place is taken once or free, and returns whether each is taken.
fn check_places(elements: &Elements) -> Result<(), ImageError> {
    let mut seen = vec![false; elements.generations.len()];
    let taken = elements.groups.iter().flat_map(|g| &g.places);
    for &place in taken.chain(&elements.free) {
        match seen.get_mut(place as usize) {
            Some(seen) if !*seen => *seen = true,
            _ => return Err(Damaged("a place is taken twice, or there is none")),
        }
    }
    match seen.iter().all(|s| *s) {
        true => Ok(()),
        false => Err(Damaged("a place is neither taken nor free")),
    }
}

fn put_nodes<'a>(
    graph: &mut Graph,
    from: &'a Elements,
    losses: &mut Losses,
) -> Result<Placed<'a>, ImageError> {
    check_places(from)?;
    let model = graph.model.clone();
    for &generation in &from.generations {
        graph.nodes.push(NodeSlot {
            generation,
            ..NodeSlot::default()
        });
        graph.node_values.push(None);
    }
    let (mut placed, mut known, mut lost) = (Vec::new(), BTreeSet::new(), Vec::new());
    for group in &from.groups {
        let Some(class) = class_of(&model.nodes, group, losses, &mut known)? else {
            lost.extend(&group.places);
            continue;
        };
        for &index in &group.places {
            let (place, _) = graph.nodes_by_class[class.index()].add(index);
            let slot = graph.nodes.get_mut(index);
            (slot.class, slot.alive, slot.place) = (class, true, place);
            *graph.node_values.get_mut(index) = model.nodes[class].defaults.clone();
            graph.alive[0] += 1;
        }
        let list = &mut graph.nodes_by_class[class.index()];
        list.start = group.start.unwrap_or(NONE);
        placed.push((class, group));
    }
    for index in lost {
        let slot = graph.nodes.get_mut(index);
        slot.generation = slot.generation.wrapping_add(1);
        graph.free_nodes.push(index);
    }
    for &index in &from.free {
        graph.free_nodes.push(index);
    }
    Ok(placed)
}

fn put_edges<'a>(
    graph: &mut Graph,
    image: &'a Image,
    losses: &mut Losses,
) -> Result<Placed<'a>, ImageError> {
    let from = &image.edges;
    check_places(from)?;
    let model = graph.model.clone();
    for &generation in &from.generations {
        graph.edges.push(EdgeSlot {
            generation,
            ..EdgeSlot::default()
        });
        graph.edge_values.push(None);
    }
    let (mut placed, mut known, mut lost) = (Vec::new(), BTreeSet::new(), Vec::new());
    // Where each goes from and to, for those that stay.
    let mut ends: Vec<Option<[u32; 2]>> = vec![None; from.generations.len()];
    for group in &from.groups {
        if group.ends.len() != group.places.len() {
            return Err(Damaged("an edge has no ends"));
        }
        let class = class_of(&model.edges, group, losses, &mut known)?;
        for (&index, &[a, b]) in group.places.iter().zip(&group.ends) {
            if a.max(b) >= graph.nodes.len() {
                return Err(Damaged("an edge ends nowhere"));
            }
            // A node of a class that is gone took its edges along.
            let stays = graph.nodes.get(a).alive && graph.nodes.get(b).alive;
            let Some(class) = class.filter(|_| stays) else {
                lost.push(index);
                continue;
            };
            let (place, _) = graph.edges_by_class[class.index()].add(index);
            let slot = graph.edges.get_mut(index);
            (slot.class, slot.alive, slot.place) = (class, true, place);
            *graph.edge_values.get_mut(index) = model.edges[class].defaults.clone();
            graph.alive[1] += 1;
            ends[index as usize] = Some([a, b]);
        }
        if let Some(class) = class {
            let list = &mut graph.edges_by_class[class.index()];
            list.start = group.start.unwrap_or(NONE);
            placed.push((class, group));
        }
    }
    for end in [SOURCE, TARGET] {
        let mut linked = vec![false; ends.len()];
        for &index in &image.around[end] {
            match linked.get_mut(index as usize) {
                Some(linked) if !*linked => *linked = true,
                _ => return Err(Damaged("an edge is at a node twice")),
            }
            if let Some(ends) = ends[index as usize] {
                graph.link(index, end, ends[end]);
            }
        }
        if (linked.iter().zip(&ends)).any(|(linked, ends)| !linked && ends.is_some()) {
            return Err(Damaged("an edge is at no node"));
        }
    }
    for index in lost {
        let slot = graph.edges.get_mut(index);
        slot.generation = slot.generation.wrapping_add(1);
        graph.free_edges.push(index);
    }
    for &index in &from.free {
        graph.free_edges.push(index);
    }
    Ok(placed)
}

fn put_objects<'a>(
    graph: &mut Graph,
    from: &'a [Group],
    losses: &mut Losses,
) -> Result<Placed<'a>, ImageError> {
    let count: usize = from.iter().map(|g| g.places.len()).sum();
    let model = graph.model.clone();
    let mut slots: Vec<Option<ObjectSlot>> = vec![None; count];
    let (mut placed, mut known) = (Vec::new(), BTreeSet::new());
    for group in from {
        let class = class_of(&model.objects, group, losses, &mut known)?;
        for &number in &group.places {
            // They keep their numbers, so something has to stand where one is lost.
            let class = class.unwrap_or_default();
            let slot = slots.get_mut(number as usize).filter(|s| s.is_none());
            *slot.ok_or(Damaged("an object is there twice"))? = Some(ObjectSlot {
                class,
                values: model.objects[class].defaults.clone(),
            });
        }
        placed.extend(class.map(|class| (class, group)));
    }
    for slot in slots.into_iter().flatten() {
        graph.objects.push(slot);
    }
    Ok(placed)
}

/// Turns what was written down into values again.
struct Reader<'a> {
    graph: &'a Graph,
    losses: &'a mut Losses,
}

impl Reader<'_> {
    /// What to write where: the place, the slot and the value.
    fn read(
        &mut self,
        classes: &Classes,
        placed: &Placed,
    ) -> Result<Vec<(u32, usize, Value)>, ImageError> {
        let mut all = Vec::new();
        for (class, group) in placed {
            for column in &group.columns {
                if column.of.len() != column.is.len() {
                    return Err(Damaged("an attribute has no value"));
                }
                let Some(attribute) = classes[*class].attribute(&column.name) else {
                    let lost = (group.class.clone(), column.name.clone());
                    self.losses.attributes.insert(lost);
                    continue;
                };
                for (&of, value) in column.of.iter().zip(&column.is) {
                    let place = *(group.places.get(of as usize))
                        .ok_or(Damaged("an attribute is of nothing"))?;
                    let at = (&*group.class, &*column.name);
                    let value = self.value(value, &attribute.value_type, at)?;
                    all.extend(value.map(|v| (place, attribute.slot, v)));
                }
            }
        }
        Ok(all)
    }

    /// None if there is no such thing any more, and the default has to do.
    fn value(
        &mut self,
        from: &Kept,
        wanted: &ValueType,
        at: (&str, &str),
    ) -> Result<Option<Value>, ImageError> {
        use ValueType as T;
        let model = self.graph.model.clone();
        Ok(Some(match (from, wanted) {
            (
                Kept::Null,
                T::String | T::Array(_) | T::Node(_) | T::Edge(_) | T::Object(_) | T::Graph,
            ) => Value::Null,
            (Kept::Boolean(b), T::Boolean) => Value::Boolean(*b),
            (Kept::Boolean(b), T::Int) => Value::Int((*b).into()),
            (Kept::Int(i), T::Boolean) => Value::Boolean(*i != 0),
            (Kept::Int(i), T::Int) => Value::Int(*i),
            (Kept::Int(i), T::Double) => Value::Double((*i).into()),
            (Kept::Double(d), T::Double) => Value::Double(*d),
            // Beyond what fits it is the last number that does, and 0 if it is none at all.
            (Kept::Double(d), T::Int) => Value::Int(d.round() as i32),
            (Kept::String(s), T::String) => Value::from(&**s),
            (Kept::Enum(_, _, number), T::Int) => Value::Int(*number),
            (Kept::Int(i), T::Enum(id)) => {
                let items = &model.enums[usize::from(*id)].items;
                match items.iter().any(|(_, number)| number == i) {
                    true => Value::Enum(*id, *i),
                    false => return Ok(None),
                }
            }
            (Kept::Enum(of, item, number), T::Enum(id)) => {
                let items = &model.enums[usize::from(*id)].items;
                match item {
                    // It was none of them before either.
                    None => Value::Enum(*id, *number),
                    Some(item) => match items.iter().find(|(name, _)| name == item) {
                        Some((_, number)) => Value::Enum(*id, *number),
                        None => {
                            self.losses.items.insert((of.clone(), item.clone()));
                            return Ok(None);
                        }
                    },
                }
            }
            (Kept::Node(bits), T::Node(class)) => {
                let id = NodeId::from_bits(*bits);
                let slot = self.graph.nodes.get_checked(id.index);
                match slot {
                    // One that was deleted stays gone, and never means what takes its place.
                    Some(s) if s.generation > id.generation => Value::Node(id),
                    Some(s) if self.graph.has_node(id) && model.nodes.is_a(s.class, *class) => {
                        Value::Node(id)
                    }
                    _ => Value::Null,
                }
            }
            (Kept::Edge(bits), T::Edge(class)) => {
                let id = EdgeId::from_bits(*bits);
                let slot = self.graph.edges.get_checked(id.index);
                match slot {
                    Some(s) if s.generation > id.generation => Value::Edge(id),
                    Some(s) if self.graph.has_edge(id) && model.edges.is_a(s.class, *class) => {
                        Value::Edge(id)
                    }
                    _ => Value::Null,
                }
            }
            (Kept::Object(number), T::Object(class)) => {
                match self.graph.objects.get_checked(*number) {
                    Some(o) if model.objects.is_a(o.class, *class) => {
                        Value::Object(ObjectId(*number))
                    }
                    _ => Value::Null,
                }
            }
            (Kept::Graph(number), T::Graph) => match *number < self.graph.graphs.len() {
                true => Value::Graph(GraphId(*number)),
                false => return Err(Damaged("a graph is missing")),
            },
            (Kept::Array(items), T::Array(of)) => {
                let mut all = Vec::with_capacity(items.len());
                for item in items {
                    // What is no more has no default in here.
                    all.extend(self.value(item, of, at)?);
                }
                Value::Array(Arc::new(all))
            }
            _ => {
                return Err(ImageError::Unsuitable {
                    class: at.0.into(),
                    attribute: at.1.into(),
                });
            }
        }))
    }
}

/// Each attribute of a class, of those of its elements that differ from the default.
fn columns<'a>(
    model: &Model,
    classes: &Classes,
    class: TypeId,
    places: &[u32],
    values: impl Fn(u32) -> &'a Values,
) -> Vec<Column> {
    let class = &classes[class];
    let Some(defaults) = &class.defaults else {
        return Vec::new();
    };
    let mut columns: Vec<Column> = (class.attributes.iter())
        .map(|a| Column {
            name: a.name.clone(),
            ..Column::default()
        })
        .collect();
    for (of, &place) in places.iter().enumerate() {
        let Some(values) = values(place).as_ref().filter(|v| !Arc::ptr_eq(v, defaults)) else {
            continue;
        };
        for (attribute, column) in class.attributes.iter().zip(&mut columns) {
            let value = &values[attribute.slot];
            if !same(value, &defaults[attribute.slot]) {
                column.of.push(of as u32);
                column.is.push(kept(model, value));
            }
        }
    }
    columns.retain(|c| !c.of.is_empty());
    columns
}

/// Zero has a sign, which a comparison of numbers doesn't see but rules may.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Double(a), Value::Double(b)) => a.to_bits() == b.to_bits(),
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(&**b).all(|(a, b)| same(a, b))
        }
        _ => a == b,
    }
}

fn kept(model: &Model, value: &Value) -> Kept {
    match value {
        Value::Null => Kept::Null,
        Value::Boolean(b) => Kept::Boolean(*b),
        Value::Int(i) => Kept::Int(*i),
        Value::Double(d) => Kept::Double(*d),
        Value::String(s) => Kept::String(s.to_string()),
        Value::Enum(id, number) => {
            let found = &model.enums[usize::from(*id)];
            let item = found.items.iter().find(|(_, n)| n == number);
            Kept::Enum(found.name.clone(), item.map(|(n, _)| n.clone()), *number)
        }
        Value::Node(id) => Kept::Node(id.to_bits()),
        Value::Edge(id) => Kept::Edge(id.to_bits()),
        Value::Object(id) => Kept::Object(id.0),
        Value::Graph(id) => Kept::Graph(id.0),
        Value::Array(items) => Kept::Array(items.iter().map(|v| kept(model, v)).collect()),
        Value::NodeType(id) => Kept::NodeType(model.nodes[*id].name.clone()),
        Value::EdgeType(id) => Kept::EdgeType(model.edges[*id].name.clone()),
    }
}
