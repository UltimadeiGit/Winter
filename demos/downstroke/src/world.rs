//! The scroll as a graph, and a plain copy of it to draw and walk on.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use glam::{Vec2, vec2};
use winter::graph::{Engine, Graph, Job, NodeId, Program, TypeId, Value, syntax};

use crate::gesture::Shape;

const RULES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/rules/downstroke.grg");

pub type Failure = Box<dyn std::error::Error + Send + Sync>;

/// How far the journey goes, and the edges of the paper.
pub const START: f32 = -4.0;
pub const END: f32 = 134.0;
pub const TOP: f32 = 8.0;
pub const BOTTOM: f32 = -7.0;
pub const LAKE: (f32, f32, f32) = (64.0, 77.0, -2.3);
/// Where the sea of mist begins.
pub const GULF: f32 = 90.0;
pub const HOME: f32 = 122.0;

/// Stretches of ground, as points along the way, and whether they begin and end
/// at a drop.
type Stretch = (&'static [(f32, f32)], bool, bool);
const LAND: [Stretch; 6] = [
    (
        &[(-3.0, -1.2), (4.0, -1.6), (9.0, -1.2), (14.0, -1.3)],
        false,
        true,
    ),
    (
        &[(19.5, -1.5), (24.0, -1.8), (28.0, -1.4), (31.0, -1.6)],
        true,
        false,
    ),
    (
        &[(31.7, 2.6), (35.0, 2.9), (39.0, 2.5), (42.0, 2.4)],
        true,
        true,
    ),
    (
        &[(52.0, -0.3), (56.0, 0.0), (60.0, -0.9), (64.0, -1.7)],
        true,
        true,
    ),
    (
        &[(77.0, -1.7), (81.0, -0.9), (86.0, 0.1), (90.0, 0.2)],
        true,
        true,
    ),
    (
        &[(114.0, -0.2), (118.0, 0.2), (124.0, 0.5), (132.0, 0.1)],
        true,
        false,
    ),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Class {
    Ground,
    Brink,
    Bamboo,
    Culm,
    Spray,
    Mountain,
    Ridge,
    Fold,
    Mist,
    Peak,
    Distance,
    Pine,
    Bough,
    Needles,
    River,
    Water,
    Lake,
    Lotus,
    Reed,
    Moon,
    Cloud,
    Stone,
    Top,
    Tuft,
    Dew,
    Bird,
    Span,
}

/// A class of the graph, and which of its attributes are drawn.
struct Read {
    class: Class,
    id: TypeId,
    x: usize,
    born: usize,
    y: usize,
    n: Option<usize>,
    flag: Option<usize>,
    more: Vec<usize>,
}

/// One thing on the scroll.
#[derive(Clone, Copy, Debug)]
pub struct Thing {
    pub id: NodeId,
    pub class: Class,
    pub at: Vec2,
    /// Where it was a tick ago.
    pub was: Vec2,
    /// In seconds.
    pub born: f32,
    pub n: i32,
    pub flag: bool,
    pub more: [f32; 4],
    /// The stroke all of this grew from.
    pub root: Option<NodeId>,
    /// What it grew out of.
    pub after: Option<NodeId>,
}

/// Somewhere to stand.
#[derive(Clone, Debug)]
pub struct Place {
    pub at: Vec2,
    pub was: Vec2,
    pub class: Class,
    pub ahead: f32,
    pub root: Option<NodeId>,
    pub onward: Vec<NodeId>,
    pub back: Vec<NodeId>,
}

/// Everything there is to see and stand on, read from the graph after each tick.
#[derive(Clone, Default)]
pub struct Picture {
    pub things: Vec<Thing>,
    pub places: HashMap<NodeId, Place>,
    pub seconds: f32,
}

struct Edges {
    of: TypeId,
    on: TypeId,
    way: TypeId,
    holds: TypeId,
    follows: Vec<TypeId>,
}

/// The rules, and how to read what they make.
pub struct Laws {
    program: Arc<Program>,
    reads: Vec<Read>,
    edges: Edges,
    ahead: HashMap<TypeId, usize>,
    ink: usize,
}

pub struct World {
    pub graph: Graph,
    pub you: NodeId,
    pub laws: Arc<Laws>,
    pub now: Picture,
    engine: Engine,
}

impl Laws {
    fn new() -> Result<Self, Failure> {
        let program = Arc::new(Program::new(&syntax::load(RULES)?)?);
        let model = program.model();
        let edge = |name: &str| model.edges.find(name).expect("the rules define it");
        let mut ahead = HashMap::new();
        let mut reads = Vec::new();
        use Class::*;
        let all: [(&str, Class, &str, &str, &[&str]); 29] = [
            ("Ground", Ground, "", "", &[]),
            ("Brink", Brink, "", "", &["side"]),
            ("Last", Brink, "", "", &["side"]),
            ("Far", Brink, "", "", &["side"]),
            ("Bamboo", Bamboo, "want", "held", &["bow"]),
            ("Culm", Culm, "n", "", &["a", "long"]),
            ("Spray", Spray, "", "", &["a", "size"]),
            ("Mountain", Mountain, "", "", &[]),
            ("Ridge", Ridge, "", "", &[]),
            ("Fold", Fold, "n", "", &["a", "long"]),
            ("Mist", Mist, "", "", &["wide"]),
            ("Peak", Peak, "k", "", &[]),
            ("Distance", Distance, "", "", &[]),
            ("Pine", Pine, "tall", "", &["size"]),
            ("Bough", Bough, "n", "side", &["a", "long"]),
            ("Needles", Needles, "", "", &["size"]),
            ("River", River, "", "", &[]),
            ("Water", Water, "n", "still", &[]),
            ("Lake", Lake, "n", "still", &[]),
            ("Lotus", Lotus, "", "flower", &["size"]),
            ("Reed", Reed, "", "", &["a"]),
            ("Moon", Moon, "", "", &["size"]),
            ("Cloud", Cloud, "", "", &["wide"]),
            ("Stone", Stone, "", "", &["size"]),
            ("Top", Top, "", "", &[]),
            ("Tuft", Tuft, "", "", &["a"]),
            ("Dew", Dew, "", "", &[]),
            ("Bird", Bird, "kind", "", &["fx", "fy", "since", "lasts"]),
            ("Span", Span, "n", "", &[]),
        ];
        for (name, class, n, flag, more) in all {
            let id = model.nodes.find(name).expect("the rules define it");
            let slot = |a: &str| model.nodes[id].slot(a).expect("the class has it");
            let maybe = |a: &str| (!a.is_empty()).then(|| slot(a));
            if let Some(slot) = model.nodes[id].slot("ahead") {
                ahead.insert(id, slot);
            }
            reads.push(Read {
                class,
                id,
                x: slot("x"),
                y: slot("y"),
                born: slot("born"),
                n: maybe(n),
                flag: maybe(flag),
                more: more.iter().map(|a| slot(a)).collect(),
            });
        }
        let follows = ["Bears", "Slope", "Skyline", "Flow", "On"]
            .map(edge)
            .to_vec();
        let edges = Edges {
            of: edge("Of"),
            on: edge("On"),
            way: edge("Way"),
            holds: edge("Holds"),
            follows,
        };
        let you = model.nodes.find("You").expect("the rules define it");
        let ink = model.nodes[you].slot("ink").expect("you have it");
        Ok(Self {
            edges,
            ink,
            reads,
            ahead,
            program: program.clone(),
        })
    }

    /// Reads a graph. Only what grew from one stroke, if that is given.
    pub fn read(
        &self,
        graph: &Graph,
        before: &Picture,
        seconds: f32,
        only: Option<NodeId>,
    ) -> Picture {
        let number = |node, slot: usize| match graph.node_value(node, slot) {
            Value::Double(v) => *v as f32,
            Value::Int(v) => *v as f32,
            Value::Boolean(v) => f32::from(u8::from(*v)),
            _ => 0.0,
        };
        let root = |mut node: NodeId| {
            let mut found = None;
            while let Some(edge) = graph
                .outgoing(node)
                .find(|&e| graph.edge_class(e) == self.edges.of)
            {
                node = graph.target(edge);
                found = Some(node);
            }
            found
        };
        let old: HashMap<NodeId, Vec2> = before.things.iter().map(|t| (t.id, t.at)).collect();
        let mut picture = Picture {
            seconds,
            ..Picture::default()
        };
        for read in &self.reads {
            for id in graph.nodes_of(read.id) {
                if graph.node_class(id) != read.id {
                    continue;
                }
                let root = root(id);
                if only.is_some() && root != only && only != Some(id) {
                    continue;
                }
                let at = vec2(number(id, read.x), number(id, read.y));
                let was = old.get(&id).copied().unwrap_or(at);
                let mut more = [0.0; 4];
                for (to, slot) in more.iter_mut().zip(&read.more) {
                    *to = number(id, *slot);
                }
                // What it is on, or what comes before it.
                let after = self.edges.follows.iter().find_map(|&class| {
                    if class == self.edges.on {
                        let mut out = graph.outgoing(id);
                        let edge = out.find(|&e| graph.edge_class(e) == class)?;
                        Some(graph.target(edge))
                    } else {
                        let mut into = graph.incoming(id);
                        let edge = into.find(|&e| graph.edge_class(e) == class)?;
                        Some(graph.source(edge))
                    }
                });
                if read.class == Class::Water {
                    let mut out = graph.outgoing(id);
                    let on = out.any(|e| graph.edge_class(e) == self.edges.on);
                    more[0] = f32::from(u8::from(on));
                }
                let mut flag = read.flag.is_some_and(|s| number(id, s) > 0.0);
                if read.class == Class::Bird {
                    // Whether it has taken its place in the bridge.
                    let mut out = graph.outgoing(id);
                    flag = out.any(|e| graph.edge_class(e) == self.edges.holds);
                }
                picture.things.push(Thing {
                    id,
                    class: read.class,
                    at,
                    was,
                    born: number(id, read.born) * 0.1,
                    n: read.n.map_or(0, |s| number(id, s) as i32),
                    flag,
                    more,
                    root,
                    after,
                });
                if let Some(&ahead) = self.ahead.get(&read.id) {
                    let ends = |out: bool| -> Vec<NodeId> {
                        let way = |&e: &_| graph.edge_class(e) == self.edges.way;
                        if out {
                            let edges = graph.outgoing(id).filter(way);
                            edges.map(|e| graph.target(e)).collect()
                        } else {
                            let edges = graph.incoming(id).filter(way);
                            edges.map(|e| graph.source(e)).collect()
                        }
                    };
                    let place = Place {
                        at,
                        was,
                        class: read.class,
                        ahead: number(id, ahead),
                        root,
                        onward: ends(true),
                        back: ends(false),
                    };
                    picture.places.insert(id, place);
                }
            }
        }
        picture
    }
}

/// Applies a rule. Says what it returned, or nothing if it did not match.
fn apply(engine: &mut Engine, graph: &mut Graph, rule: &str, on: &[Value]) -> Option<Vec<Value>> {
    let done = engine.apply(graph, rule, on);
    done.unwrap_or_else(|e| panic!("the rules are wrong: {e}"))
}

fn node(value: Option<Vec<Value>>) -> NodeId {
    match value.as_deref() {
        Some([Value::Node(node)]) => *node,
        other => panic!("the rule returns a node, not {other:?}"),
    }
}

/// Writes the start symbol of a stroke, for the rules to grow.
fn plant(engine: &mut Engine, graph: &mut Graph, you: NodeId, shape: &Shape, cost: f32) -> NodeId {
    let real = |v: f32| Value::Double(f64::from(v));
    let line = |engine: &mut Engine, graph: &mut Graph, stroke: NodeId, points: &[Vec2]| {
        let mut last: Option<NodeId> = None;
        for p in points {
            let dot = node(apply(
                engine,
                graph,
                "Dot",
                &[stroke.into(), real(p.x), real(p.y)],
            ));
            if let Some(last) = last {
                apply(engine, graph, "Join", &[last.into(), dot.into()]);
            }
            last = Some(dot);
        }
    };
    match shape {
        Shape::Bamboo {
            place,
            at,
            want,
            toward,
        } => {
            let on = [
                you.into(),
                (*place).into(),
                real(at.x),
                real(at.y),
                (*want).into(),
                real(*toward),
                real(cost),
            ];
            node(apply(engine, graph, "PlantBamboo", &on))
        }
        Shape::Mountain(points) => {
            let on = [you.into(), real(points[0].x), real(points[0].y), real(cost)];
            let stroke = node(apply(engine, graph, "PlantMountain", &on));
            line(engine, graph, stroke, points);
            stroke
        }
        Shape::River { line: points, way } => {
            let on = [
                you.into(),
                real(points[0].x),
                real(points[0].y),
                real(*way),
                real(cost),
            ];
            let stroke = node(apply(engine, graph, "PlantRiver", &on));
            line(engine, graph, stroke, points);
            stroke
        }
        Shape::Moon { at, size } => {
            let on = [you.into(), real(at.x), real(at.y), real(*size), real(cost)];
            node(apply(engine, graph, "PlantMoon", &on))
        }
        Shape::Stone {
            at,
            size,
            on: ground,
        } => {
            let on = [you.into(), real(at.x), real(at.y), real(*size), real(cost)];
            let stone = node(apply(engine, graph, "PlantStone", &on));
            if let Some(ground) = ground {
                apply(engine, graph, "Set", &[stone.into(), (*ground).into()]);
            }
            stone
        }
    }
}

impl World {
    pub fn new(seed: u64) -> Result<Self, Failure> {
        let laws = Arc::new(Laws::new()?);
        let program = laws.program.clone();
        let model = program.model();
        let class = |name: &str| model.nodes.find(name).expect("the rules define it");
        let edge = |name: &str| model.edges.find(name).expect("the rules define it");
        let mut graph = program.new_graph();
        graph.seed(seed);
        let you = graph.add_node(class("You"));
        let mut add = |name: &str, at: Vec2, side: f32| {
            let id = graph.add_node(class(name));
            for (slot, v) in [("x", at.x), ("y", at.y), ("ahead", at.x), ("side", side)] {
                if let Some(slot) = model.nodes[class(name)].slot(slot) {
                    *graph.node_value_mut(id, slot) = f64::from(v).into();
                }
            }
            id
        };
        let (mut ways, mut brinks) = (Vec::new(), Vec::new());
        let mut first = None;
        for (points, drop_before, drop_after) in LAND {
            let (from, to) = (points[0].0, points[points.len() - 1].0);
            let steps = (to - from).round() as usize;
            let mut last = None;
            for i in 0..=steps {
                let x = from + (to - from) * i as f32 / steps as f32;
                let y = along(points, x) + 0.12 * (x * 1.9).sin();
                let (name, side) = match i {
                    0 if drop_before && from > GULF => ("Far", -1.0),
                    0 if drop_before => ("Brink", -1.0),
                    i if i == steps && to == GULF => ("Last", 1.0),
                    i if i == steps && drop_after => ("Brink", 1.0),
                    _ => ("Ground", 0.0),
                };
                let id = add(name, vec2(x, y), side);
                if side != 0.0 {
                    brinks.push((x, id));
                }
                if i == 4 {
                    first.get_or_insert(id);
                }
                ways.extend(last.map(|last| (last, id)));
                last = Some(id);
            }
        }
        let lake: Vec<NodeId> = (0..10)
            .map(|i| {
                let x = LAKE.0 + 0.8 + i as f32 * (LAKE.1 - LAKE.0 - 1.6) / 9.0;
                add("Lake", vec2(x, LAKE.2), 0.0)
            })
            .collect();
        for (a, b) in ways {
            graph.add_edge(edge("Way"), a, b);
        }
        for pair in lake.windows(2) {
            graph.add_edge(edge("Flow"), pair[0], pair[1]);
        }
        let brink = |x: f32| brinks.iter().find(|b| b.0 == x).expect("it is there").1;
        graph.add_edge(edge("Shore"), brink(LAKE.0), lake[0]);
        graph.add_edge(edge("Shore"), lake[9], brink(LAKE.1));

        let mut engine = Engine::new(program.clone());
        let run = &mut engine;
        apply(run, &mut graph, "Begin", &[]);
        let first = first.expect("there is ground");
        apply(run, &mut graph, "Stand", &[you.into(), first.into()]);
        // What was on the scroll already: faint ranges, and two old pines.
        for points in RANGES {
            let stroke = node(apply(run, &mut graph, "PlantDistance", &[]));
            let mut last: Option<NodeId> = None;
            for &(x, y) in points {
                let on = [stroke.into(), f64::from(x).into(), f64::from(y).into()];
                let dot = node(apply(run, &mut graph, "Dot", &on));
                if let Some(last) = last {
                    apply(run, &mut graph, "Join", &[last.into(), dot.into()]);
                }
                last = Some(dot);
            }
        }
        for rule in ["Fade", "Horizon"] {
            run.apply_all(&mut graph, rule, &[])?;
        }
        for (x, y, tall, size) in [(1.5, -1.5, 5, 1.35), (123.4, 0.45, 6, 1.7)] {
            let on = [x.into(), y.into(), tall.into(), size.into()];
            apply(run, &mut graph, "PlantPine", &on);
        }
        for _ in 0..80 {
            apply(run, &mut graph, "Tick", &[]);
        }
        let now = laws.read(&graph, &Picture::default(), 8.0, None);
        Ok(Self {
            graph,
            you,
            laws,
            now,
            engine,
        })
    }

    pub fn apply(&mut self, rule: &str, on: &[Value]) -> bool {
        apply(&mut self.engine, &mut self.graph, rule, on).is_some()
    }

    /// A tenth of a second goes by.
    pub fn tick(&mut self) {
        self.apply("Tick", &[]);
        self.read(self.now.seconds + 0.1);
    }

    fn read(&mut self, seconds: f32) {
        self.now = self.laws.read(&self.graph, &self.now, seconds, None);
    }

    pub fn ink(&self) -> f32 {
        match self.graph.node_value(self.you, self.laws.ink) {
            Value::Double(ink) => *ink as f32,
            _ => 0.0,
        }
    }

    pub fn plant(&mut self, shape: &Shape, cost: f32) -> NodeId {
        // An engine keeps the plans it has made for searching, and they decide the
        // order of matches. With a new one it goes as it did in `look_ahead`.
        self.engine = Engine::new(self.laws.program.clone());
        let stroke = plant(&mut self.engine, &mut self.graph, self.you, shape, cost);
        self.read(self.now.seconds);
        stroke
    }

    /// Grows a stroke on a copy of the world, to see what might become of it.
    pub fn look_ahead(&self, shape: &Shape, ticks: usize) -> Job<Picture> {
        let (laws, shape, you) = (self.laws.clone(), shape.clone(), self.you);
        let seconds = self.now.seconds + ticks as f32 * 0.1 + 2.0;
        self.graph.in_background(move |graph| {
            let mut engine = Engine::new(laws.program.clone());
            let stroke = plant(&mut engine, graph, you, &shape, 0.0);
            for _ in 0..ticks {
                apply(&mut engine, graph, "Tick", &[]);
            }
            laws.read(graph, &Picture::default(), seconds, Some(stroke))
        })
    }

    /// Takes a stroke back. Not while someone stands on it.
    pub fn wash(&mut self, stroke: NodeId) -> bool {
        let done = self.apply("Wash", &[self.you.into(), stroke.into()]);
        self.read(self.now.seconds);
        done
    }

    pub fn birds(&self) -> usize {
        self.count(Class::Bird)
    }

    pub fn count(&self, class: Class) -> usize {
        self.now.things.iter().filter(|t| t.class == class).count()
    }

    /// The solid ground or rock under or over a point, and how high it is there.
    pub fn floor(&self, at: Vec2) -> Option<(NodeId, f32)> {
        let solid = |p: &Place| matches!(p.class, Class::Ground | Class::Brink | Class::Ridge);
        let places = &self.now.places;
        let near = places.iter().filter(|(_, p)| solid(p) && p.at.x <= at.x);
        let under = near.flat_map(|(id, p)| {
            let next = p.onward.iter().filter_map(|n| Some((n, places.get(n)?)));
            let over = next.filter(|(_, q)| solid(q) && q.at.x >= at.x);
            over.map(move |(n, q)| {
                let t = (at.x - p.at.x) / (q.at.x - p.at.x).max(0.001);
                (if t < 0.5 { *id } else { *n }, p.at.lerp(q.at, t).y)
            })
        });
        under.min_by(|a, b| (a.1 - at.y).abs().total_cmp(&(b.1 - at.y).abs()))
    }

    /// The nearest drop.
    pub fn brink(&self, at: Vec2) -> Option<(NodeId, Vec2)> {
        let all = self.now.places.iter();
        all.filter(|(_, p)| p.class == Class::Brink)
            .map(|(id, p)| (*id, p.at))
            .min_by(|a, b| a.1.distance(at).total_cmp(&b.1.distance(at)))
    }

    /// The nearest stroke that can be washed off, within reach of a point.
    pub fn stroke_near(&self, at: Vec2, reach: f32) -> Option<NodeId> {
        use Class::*;
        let made: HashSet<NodeId> = (self.now.things.iter())
            .filter(|t| {
                matches!(t.class, Bamboo | Mountain | River | Moon | Stone) && t.root.is_none()
            })
            .map(|t| t.id)
            .collect();
        let gap = |t: &Thing| {
            let size = if matches!(t.class, Moon | Stone) {
                t.more[0]
            } else {
                0.0
            };
            (t.at.distance(at) - size).max(0.0)
        };
        self.now
            .things
            .iter()
            .filter(|t| !matches!(t.class, Peak | Mist | Cloud | Dew | Bird))
            .filter_map(|t| {
                let root = t.root.unwrap_or(t.id);
                made.contains(&root).then(|| (root, gap(t)))
            })
            .filter(|(_, gap)| *gap < reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }
}

/// Faint ranges that were there before the first stroke.
const RANGES: [&[(f32, f32)]; 6] = [
    &[
        (-9.0, 0.5),
        (-3.0, 3.2),
        (1.0, 2.0),
        (5.0, 4.9),
        (10.0, 1.6),
        (16.0, 0.0),
    ],
    &[
        (25.0, -1.0),
        (31.0, 2.6),
        (35.0, 4.4),
        (39.0, 6.2),
        (43.0, 3.4),
        (49.0, 0.0),
    ],
    &[
        (50.0, 0.0),
        (56.0, 2.6),
        (60.0, 1.5),
        (65.0, 3.0),
        (72.0, 0.0),
    ],
    &[
        (78.0, 0.0),
        (84.0, 3.4),
        (88.0, 5.6),
        (91.0, 3.2),
        (97.0, -1.0),
    ],
    &[
        (98.0, -2.0),
        (102.0, 0.6),
        (105.0, -0.8),
        (109.0, 1.4),
        (113.0, -2.0),
    ],
    &[
        (112.0, -1.0),
        (119.0, 3.6),
        (124.0, 2.6),
        (130.0, 5.4),
        (138.0, 1.0),
    ],
];

fn along(points: &[(f32, f32)], x: f32) -> f32 {
    let i = (1..points.len() - 1).find(|&i| x < points[i].0);
    let i = i.unwrap_or(points.len() - 1);
    let ((a, h), (b, k)) = (points[i - 1], points[i]);
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    h + (k - h) * t * t * (3.0 - 2.0 * t)
}
