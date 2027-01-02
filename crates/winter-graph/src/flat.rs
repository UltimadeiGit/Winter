//! Conditions as flat code over plain numbers, which runs several times faster than
//! walking a tree of values.

use crate::{
    Graph, Value,
    code::{Arithmetic, Builtin, Compare, Op, Routine, Slot},
    value::{least, most},
};

/// How many numbers there is room for while working. A power of two.
const ROOM: usize = 32;

/// What a number stands for where it is used. Truth is 1 or 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum As {
    Truth,
    Int,
    Double,
    /// Either of the last two.
    Number,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Do {
    Const(f64),
    Slot(As, Slot),
    Node(As, Slot, u32),
    Edge(As, Slot, u32),
    Global(As, u32),
    Arithmetic(Arithmetic, u8, u8),
    Compare(Compare, u8, u8),
    Equal(u8, u8),
    Not(u8),
    Negate(u8),
    Min(u8, u8),
    Max(u8, u8),
    Sqrt(u8),
    Abs(u8),
    Copy(u8),
    /// Goes on at another place, if a truth is this one.
    Skip(u8, bool, u8),
}

/// A condition that needs nothing but numbers, truths and attributes.
#[derive(Clone, Debug)]
pub(crate) struct Flat {
    /// What to do, and where to keep what comes of it.
    code: Vec<(u8, Do)>,
    result: u8,
}

impl Flat {
    /// None if something in it cannot be done here.
    pub fn new(condition: &Op, functions: &[Routine], quiet: &[bool]) -> Option<Self> {
        let mut maker = Maker {
            functions,
            quiet,
            code: Vec::new(),
            known: Vec::new(),
            next: 0,
            patience: 500,
        };
        let result = maker.add(condition, As::Truth, None)?;
        Some(Self {
            code: maker.code,
            result,
        })
    }

    /// None if anything is not as expected, such as an attribute of null. Working it
    /// out the long way then tells what is wrong, if something is.
    #[inline]
    pub fn truth(&self, graph: &Graph, frame: &[Value]) -> Option<bool> {
        let mut kept = [0.0f64; ROOM];
        let mut at = 0;
        while let Some(&(to, what)) = self.code.get(at) {
            at += 1;
            let get = |from: u8| kept[from as usize % ROOM];
            let truth = |is: bool| f64::from(u8::from(is));
            kept[to as usize % ROOM] = match what {
                Do::Const(number) => number,
                Do::Slot(kind, slot) => plain(kind, &frame[slot as usize])?,
                Do::Node(kind, slot, attribute) => match &frame[slot as usize] {
                    Value::Node(node) => plain(
                        kind,
                        graph.last_node_values(*node)?.get(attribute as usize)?,
                    )?,
                    _ => return None,
                },
                Do::Edge(kind, slot, attribute) => match &frame[slot as usize] {
                    Value::Edge(edge) => plain(
                        kind,
                        graph.last_edge_values(*edge)?.get(attribute as usize)?,
                    )?,
                    _ => return None,
                },
                Do::Global(kind, number) => plain(kind, graph.global(number as usize))?,
                Do::Arithmetic(arithmetic, a, b) => arithmetic.of(get(a), get(b)),
                Do::Compare(compare, a, b) => truth(compare.holds(get(a), get(b))),
                Do::Equal(a, b) => truth(get(a) == get(b)),
                Do::Not(a) => 1.0 - get(a),
                Do::Negate(a) => -get(a),
                Do::Min(a, b) => least(get(a), get(b)),
                Do::Max(a, b) => most(get(a), get(b)),
                Do::Sqrt(a) => get(a).sqrt(),
                Do::Abs(a) => get(a).abs(),
                Do::Copy(a) => get(a),
                Do::Skip(a, when, place) => {
                    if (get(a) != 0.0) == when {
                        at = place as usize;
                    }
                    continue;
                }
            };
        }
        Some(kept[self.result as usize % ROOM] != 0.0)
    }
}

#[inline]
fn plain(kind: As, value: &Value) -> Option<f64> {
    match (kind, value) {
        (As::Double | As::Number, Value::Double(d)) => Some(*d),
        (As::Int | As::Number, Value::Int(i)) => Some((*i).into()),
        (As::Truth, Value::Boolean(b)) => Some(u8::from(*b).into()),
        _ => None,
    }
}

/// The arguments of the function that is being worked in, and where those come from.
#[derive(Clone, Copy)]
struct Within<'a> {
    arguments: &'a [Op],
    outer: Option<&'a Within<'a>>,
}

struct Maker<'a> {
    functions: &'a [Routine],
    /// Which of them change nothing.
    quiet: &'a [bool],
    code: Vec<(u8, Do)>,
    /// What has been worked out for certain by now, and where it is.
    known: Vec<(Do, u8)>,
    next: u8,
    /// Functions in functions can make a short condition very long.
    patience: u32,
}

impl Maker<'_> {
    fn room(&mut self) -> Option<u8> {
        self.next += 1;
        (usize::from(self.next) <= ROOM).then_some(self.next - 1)
    }

    /// Adds something to do, unless it has been done.
    fn put(&mut self, what: Do) -> Option<u8> {
        // Equal is not enough for these: 0.0 and -0.0 are.
        let same = |known: &Do| match (known, &what) {
            (Do::Const(a), Do::Const(b)) => a.to_bits() == b.to_bits(),
            (known, what) => known == what,
        };
        if let Some((_, at)) = self.known.iter().find(|(known, _)| same(known)) {
            return Some(*at);
        }
        let to = self.room()?;
        self.code.push((to, what));
        self.known.push((what, to));
        Some(to)
    }

    /// Works something out only if a truth is this one, and puts it in a place.
    fn put_if(
        &mut self,
        (truth, is): (u8, bool),
        op: &Op,
        kind: As,
        within: Option<&Within>,
        to: u8,
    ) -> Option<()> {
        let skip = self.code.len();
        self.code.push((to, Do::Skip(truth, !is, 0)));
        let known = self.known.len();
        let from = self.add(op, kind, within)?;
        self.code.push((to, Do::Copy(from)));
        // Whoever comes later may have skipped it.
        self.known.truncate(known);
        let end = u8::try_from(self.code.len()).ok()?;
        self.code[skip].1 = Do::Skip(truth, !is, end);
        Some(())
    }

    fn add(&mut self, op: &Op, kind: As, within: Option<&Within>) -> Option<u8> {
        self.patience = self.patience.checked_sub(1)?;
        let is_number = matches!(kind, As::Double | As::Number);
        let is_truth = kind == As::Truth;
        match op {
            Op::Const(value) => {
                let number = plain(kind, value)?;
                self.put(Do::Const(number))
            }
            Op::Slot(slot) => match within {
                None => self.put(Do::Slot(kind, *slot)),
                Some(within) => self.add(within.arguments.get(*slot as usize)?, kind, within.outer),
            },
            Op::NodeAttribute(of, attribute) => {
                let slot = element(of, within)?;
                self.put(Do::Node(kind, slot, *attribute))
            }
            Op::EdgeAttribute(of, attribute) => {
                let slot = element(of, within)?;
                self.put(Do::Edge(kind, slot, *attribute))
            }
            Op::Global(number) => self.put(Do::Global(kind, *number)),
            Op::Call(function, arguments) => {
                // The function may never look at one of them.
                if !arguments.iter().all(|a| a.is_quiet(self.quiet)) {
                    return None;
                }
                let within = Within {
                    arguments,
                    outer: within,
                };
                let functions = self.functions;
                self.add(functions[*function].value()?, kind, Some(&within))
            }
            Op::ToDouble(of) if is_number => self.add(of, As::Int, within),
            Op::DoubleArithmetic(arithmetic, a, b) if is_number => {
                let a = self.add(a, As::Double, within)?;
                let b = self.add(b, As::Double, within)?;
                self.put(Do::Arithmetic(*arithmetic, a, b))
            }
            Op::Negate(of) if kind == As::Double => {
                let of = self.add(of, kind, within)?;
                self.put(Do::Negate(of))
            }
            Op::Builtin(builtin, of) if kind == As::Double => {
                let [a, b] = match (builtin, &of[..]) {
                    (Builtin::Sqrt, [a]) => {
                        let a = self.add(a, As::Number, within)?;
                        return self.put(Do::Sqrt(a));
                    }
                    (Builtin::Abs, [a]) => {
                        let a = self.add(a, kind, within)?;
                        return self.put(Do::Abs(a));
                    }
                    (Builtin::Min | Builtin::Max, [a, b]) => [a, b],
                    _ => return None,
                };
                let a = self.add(a, kind, within)?;
                let b = self.add(b, kind, within)?;
                self.put(match builtin {
                    Builtin::Min => Do::Min(a, b),
                    _ => Do::Max(a, b),
                })
            }
            Op::CompareDoubles(compare, a, b) if is_truth => {
                let a = self.add(a, As::Double, within)?;
                let b = self.add(b, As::Double, within)?;
                self.put(Do::Compare(*compare, a, b))
            }
            Op::Compare(compare, a, b) if is_truth => {
                let a = self.add(a, As::Int, within)?;
                let b = self.add(b, As::Int, within)?;
                self.put(Do::Compare(*compare, a, b))
            }
            Op::Equal(a, b) | Op::NotEqual(a, b) if is_truth => {
                // Any two things can be compared, so one has to say what they are.
                let kind = says(a).or_else(|| says(b))?;
                let a = self.add(a, kind, within)?;
                let b = self.add(b, kind, within)?;
                let equal = self.put(Do::Equal(a, b))?;
                match op {
                    Op::Equal(..) => Some(equal),
                    _ => self.put(Do::Not(equal)),
                }
            }
            Op::Not(of) if is_truth => {
                let of = self.add(of, kind, within)?;
                self.put(Do::Not(of))
            }
            Op::And(a, b) | Op::Or(a, b) if is_truth => {
                let a = self.add(a, kind, within)?;
                let to = self.room()?;
                self.code.push((to, Do::Copy(a)));
                self.put_if((to, matches!(op, Op::And(..))), b, kind, within, to)?;
                Some(to)
            }
            Op::Choose(condition, yes, no) => {
                let condition = self.add(condition, As::Truth, within)?;
                let to = self.room()?;
                self.put_if((condition, true), yes, kind, within, to)?;
                self.put_if((condition, false), no, kind, within, to)?;
                Some(to)
            }
            _ => None,
        }
    }
}

/// The slot of an element whose attribute is read, in the frame of the rule itself.
fn element(op: &Op, within: Option<&Within>) -> Option<Slot> {
    match (op, within) {
        (Op::Slot(slot), None) => Some(*slot),
        (Op::Slot(slot), Some(within)) => {
            element(within.arguments.get(*slot as usize)?, within.outer)
        }
        _ => None,
    }
}

/// What something must be, going by its looks.
fn says(op: &Op) -> Option<As> {
    match op {
        Op::Const(Value::Boolean(_)) | Op::Not(_) | Op::CompareDoubles(..) => Some(As::Truth),
        Op::Const(Value::Int(_)) => Some(As::Int),
        Op::Const(Value::Double(_)) | Op::DoubleArithmetic(..) | Op::ToDouble(_) => {
            Some(As::Double)
        }
        _ => None,
    }
}
