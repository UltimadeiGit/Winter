//! A graph written down, to be read back as the very same one.

use std::{
    fmt,
    hash::{Hash, Hasher},
    sync::Arc,
};

use super::*;

/// Why some bytes are not a graph that can be used here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BytesError(String);

impl fmt::Display for BytesError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "not a saved graph: {}", self.0)
    }
}

impl std::error::Error for BytesError {}

type Read<T> = Result<T, BytesError>;

fn wrong<T>(why: impl Into<String>) -> Read<T> {
    Err(BytesError(why.into()))
}

/// Changes with anything about how it is written.
const FORMAT: &[u8; 8] = b"wntgrph1";

impl Graph {
    /// All of it, down to the order in which things are found and the luck that is still to
    /// come, so that whatever is done to [`Self::from_bytes`] of it goes the same way.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = FORMAT.to_vec();
        number(&mut out, model_mark(&self.model));
        write_graph(&mut out, self);
        let mark = mark(&out);
        number(&mut out, mark);
        out
    }

    /// Reads what [`Self::to_bytes`] wrote. The model has to be the one that it had.
    pub fn from_bytes(model: Arc<Model>, bytes: &[u8]) -> Result<Self, BytesError> {
        let Some((body, end)) = bytes.split_last_chunk::<8>() else {
            return wrong("it is too short");
        };
        if !body.starts_with(FORMAT) {
            return wrong("it has another format");
        }
        if mark(body) != u64::from_le_bytes(*end) {
            return wrong("it is damaged");
        }
        let mut from = Bytes(&body[FORMAT.len()..]);
        if from.number()? != model_mark(&model) {
            return wrong("its classes are others");
        }
        let graph = read_graph(&mut from, &model)?;
        match from.0 {
            [] => Ok(graph),
            _ => wrong("something is left over"),
        }
    }
}

/// FNV-1a over words, since nothing in the standard library promises to stay the same.
struct Mark(u64);

impl Hasher for Mark {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        let mut words = bytes.chunks_exact(8);
        for word in &mut words {
            let word = u64::from_le_bytes(word.try_into().expect("eight of them"));
            self.0 = (self.0 ^ word)
                .wrapping_mul(0x0100_0000_01b3)
                .rotate_left(29);
        }
        for byte in words.remainder() {
            self.0 = (self.0 ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }
}

fn mark(bytes: &[u8]) -> u64 {
    let mut mark = Mark(0xcbf2_9ce4_8422_2325);
    mark.write(bytes);
    mark.finish()
}

/// Classes and enums are written as numbers, which mean something only in the same model.
fn model_mark(model: &Model) -> u64 {
    let mut mark = Mark(0xcbf2_9ce4_8422_2325);
    for classes in [&model.nodes, &model.edges, &model.objects] {
        for i in 0..classes.len() {
            let class = &classes[TypeId(i as u16)];
            class.name.hash(&mut mark);
            for attribute in &class.attributes {
                attribute.name.hash(&mut mark);
                attribute.slot.hash(&mut mark);
            }
            format!("{:?}", class.defaults).hash(&mut mark);
        }
    }
    format!("{:?}", model.enums).hash(&mut mark);
    mark.finish()
}

// ---- Writing

fn number(out: &mut Vec<u8>, n: u64) {
    out.extend(n.to_le_bytes());
}

fn small(out: &mut Vec<u8>, n: u32) {
    out.extend(n.to_le_bytes());
}

fn write_graph(out: &mut Vec<u8>, graph: &Graph) {
    let model = &graph.model;
    small(out, graph.nodes.len());
    for (slot, values) in graph.nodes.iter().zip(graph.node_values.iter()) {
        small(out, slot.generation);
        small(out, u32::from(slot.class.0) << 1 | u32::from(slot.alive));
        for n in [
            slot.place,
            slot.first[0],
            slot.first[1],
            slot.last[0],
            slot.last[1],
        ] {
            small(out, n);
        }
        write_values(out, values, &model.nodes, slot.class);
    }
    small(out, graph.edges.len());
    for (slot, values) in graph.edges.iter().zip(graph.edge_values.iter()) {
        small(out, slot.generation);
        small(out, u32::from(slot.class.0) << 1 | u32::from(slot.alive));
        small(out, slot.place);
        for pair in [slot.ends, slot.next, slot.previous] {
            small(out, pair[0]);
            small(out, pair[1]);
        }
        write_values(out, values, &model.edges, slot.class);
    }
    small(out, graph.objects.len());
    for object in graph.objects.iter() {
        small(out, u32::from(object.class.0));
        write_values(out, &object.values, &model.objects, object.class);
    }
    small(out, graph.graphs.len());
    for inner in graph.graphs.iter() {
        write_graph(out, inner.as_ref().expect(BUSY));
    }
    for lists in [&graph.nodes_by_class, &graph.edges_by_class] {
        for list in lists {
            write_numbers(out, &list.items);
            small(out, list.start);
        }
    }
    write_numbers(out, &graph.free_nodes);
    write_numbers(out, &graph.free_edges);
    small(out, graph.globals.len() as u32);
    graph.globals.iter().for_each(|v| write_value(out, v));
    small(out, graph.alive[0]);
    small(out, graph.alive[1]);
    number(out, graph.deletions);
    number(out, graph.random);
}

fn write_numbers(out: &mut Vec<u8>, numbers: &Paged<u32>) {
    small(out, numbers.len());
    numbers.iter().for_each(|n| small(out, *n));
}

fn write_values(out: &mut Vec<u8>, values: &Values, classes: &Classes, class: TypeId) {
    let usual = classes[class].defaults.as_ref();
    match values {
        None => out.push(0),
        // Most elements never change what their class gives them.
        Some(values) if usual.is_some_and(|usual| Arc::ptr_eq(usual, values)) => out.push(1),
        Some(values) => {
            out.push(2);
            small(out, values.len() as u32);
            values.iter().for_each(|v| write_value(out, v));
        }
    }
}

fn write_value(out: &mut Vec<u8>, value: &Value) {
    match value {
        Value::Null => out.push(0),
        Value::Boolean(v) => out.extend([1, u8::from(*v)]),
        Value::Int(v) => {
            out.push(2);
            small(out, *v as u32);
        }
        Value::Double(v) => {
            out.push(3);
            number(out, v.to_bits());
        }
        Value::String(v) => {
            out.push(4);
            small(out, v.len() as u32);
            out.extend(v.as_bytes());
        }
        Value::Enum(which, item) => {
            out.push(5);
            small(out, u32::from(*which));
            small(out, *item as u32);
        }
        Value::Node(v) => {
            out.push(6);
            number(out, v.to_bits());
        }
        Value::Edge(v) => {
            out.push(7);
            number(out, v.to_bits());
        }
        Value::Object(v) => {
            out.push(8);
            small(out, v.0);
        }
        Value::Graph(v) => {
            out.push(9);
            small(out, v.0);
        }
        Value::Array(all) => {
            out.push(10);
            small(out, all.len() as u32);
            all.iter().for_each(|v| write_value(out, v));
        }
        Value::NodeType(v) => {
            out.push(11);
            small(out, u32::from(v.0));
        }
        Value::EdgeType(v) => {
            out.push(12);
            small(out, u32::from(v.0));
        }
    }
}

// ---- Reading

struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    fn take(&mut self, many: usize) -> Read<&'a [u8]> {
        let Some((taken, rest)) = self.0.split_at_checked(many) else {
            return wrong("it ends too soon");
        };
        self.0 = rest;
        Ok(taken)
    }
    fn byte(&mut self) -> Read<u8> {
        Ok(self.take(1)?[0])
    }
    fn small(&mut self) -> Read<u32> {
        let four = self.take(4)?.try_into().expect("four of them");
        Ok(u32::from_le_bytes(four))
    }
    fn number(&mut self) -> Read<u64> {
        let eight = self.take(8)?.try_into().expect("eight of them");
        Ok(u64::from_le_bytes(eight))
    }
    fn pair(&mut self) -> Read<[u32; 2]> {
        Ok([self.small()?, self.small()?])
    }
    fn class(&mut self, classes: &Classes) -> Read<(TypeId, bool)> {
        let n = self.small()?;
        Ok((class(n >> 1, classes)?, n & 1 == 1))
    }
}

fn class(n: u32, classes: &Classes) -> Read<TypeId> {
    if n as usize >= classes.len() {
        return wrong("there is no such class");
    }
    Ok(TypeId(n as u16))
}

fn read_graph(from: &mut Bytes, model: &Arc<Model>) -> Read<Graph> {
    let mut graph = Graph::new(model.clone());
    for _ in 0..from.small()? {
        let generation = from.small()?;
        let (class, alive) = from.class(&model.nodes)?;
        let place = from.small()?;
        graph.nodes.push(NodeSlot {
            generation,
            class,
            alive,
            place,
            first: from.pair()?,
            last: from.pair()?,
        });
        let values = read_values(from, &model.nodes, class)?;
        graph.node_values.push(values);
    }
    for _ in 0..from.small()? {
        let generation = from.small()?;
        let (class, alive) = from.class(&model.edges)?;
        let place = from.small()?;
        graph.edges.push(EdgeSlot {
            generation,
            class,
            alive,
            place,
            ends: from.pair()?,
            next: from.pair()?,
            previous: from.pair()?,
        });
        let values = read_values(from, &model.edges, class)?;
        graph.edge_values.push(values);
    }
    for _ in 0..from.small()? {
        let class = class(from.small()?, &model.objects)?;
        let values = read_values(from, &model.objects, class)?;
        graph.objects.push(ObjectSlot { class, values });
    }
    for _ in 0..from.small()? {
        let inner = read_graph(from, model)?;
        graph.graphs.push(Some(Arc::new(inner)));
    }
    for lists in [&mut graph.nodes_by_class, &mut graph.edges_by_class] {
        for list in lists {
            list.items = read_numbers(from)?;
            list.start = from.small()?;
        }
    }
    graph.free_nodes = read_numbers(from)?;
    graph.free_edges = read_numbers(from)?;
    graph.globals = read_all(from)?;
    graph.alive = from.pair()?;
    graph.deletions = from.number()?;
    graph.random = from.number()?;
    Ok(graph)
}

fn read_numbers(from: &mut Bytes) -> Read<Paged<u32>> {
    let mut all = Paged::default();
    for _ in 0..from.small()? {
        all.push(from.small()?);
    }
    Ok(all)
}

fn read_values(from: &mut Bytes, classes: &Classes, class: TypeId) -> Read<Values> {
    Ok(match from.byte()? {
        0 => None,
        1 => classes[class].defaults.clone(),
        _ => Some(read_all(from)?.into()),
    })
}

fn read_all(from: &mut Bytes) -> Read<Vec<Value>> {
    (0..from.small()?).map(|_| read_value(from)).collect()
}

fn read_value(from: &mut Bytes) -> Read<Value> {
    let kind = |n: u32| TypeId(n as u16);
    Ok(match from.byte()? {
        0 => Value::Null,
        1 => Value::Boolean(from.byte()? == 1),
        2 => Value::Int(from.small()? as i32),
        3 => Value::Double(f64::from_bits(from.number()?)),
        4 => {
            let long = from.small()? as usize;
            match std::str::from_utf8(from.take(long)?) {
                Ok(text) => Value::String(Arc::new(text.into())),
                Err(_) => return wrong("a text is damaged"),
            }
        }
        5 => Value::Enum(from.small()? as u16, from.small()? as i32),
        6 => Value::Node(NodeId::from_bits(from.number()?)),
        7 => Value::Edge(EdgeId::from_bits(from.number()?)),
        8 => Value::Object(ObjectId(from.small()?)),
        9 => Value::Graph(GraphId(from.small()?)),
        10 => Value::Array(Arc::new(read_all(from)?)),
        11 => Value::NodeType(kind(from.small()?)),
        12 => Value::EdgeType(kind(from.small()?)),
        _ => return wrong("there is no such kind of value"),
    })
}
