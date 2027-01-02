//! The values attributes and variables hold.

use std::sync::Arc;

use crate::{EdgeId, GraphId, NodeId, ObjectId, TypeId};

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Value {
    #[default]
    Null,
    Boolean(bool),
    Int(i32),
    Double(f64),
    String(Arc<String>),
    /// Which enum, and the item's number.
    Enum(u16, i32),
    Node(NodeId),
    Edge(EdgeId),
    Object(ObjectId),
    Graph(GraphId),
    Array(Arc<Vec<Value>>),
    NodeType(TypeId),
    EdgeType(TypeId),
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Self::String(Arc::new(text.into()))
    }
}

/// The smaller of two numbers. The first if they are equal, so that it is the same for 0.0 and -0.0
/// on every computer, and the other one if one is no number.
#[inline(always)]
pub fn least(a: f64, b: f64) -> f64 {
    if b < a || a.is_nan() { b } else { a }
}

/// As [`least`], the larger.
#[inline(always)]
pub fn most(a: f64, b: f64) -> f64 {
    if b > a || a.is_nan() { b } else { a }
}

macro_rules! from {
    ($($from:ty => $variant:ident),*) => {
        $(impl From<$from> for Value {
            fn from(value: $from) -> Self {
                Self::$variant(value)
            }
        })*
    };
}
from!(bool => Boolean, i32 => Int, f64 => Double, NodeId => Node, EdgeId => Edge, ObjectId => Object, GraphId => Graph);
