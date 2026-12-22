//! The world as a graph: reading the island, and letting time pass.

use std::sync::Arc;

use winter::graph::{Engine, Graph, NodeId, Program, RuntimeError, TypeId, Value, syntax};

/// Distance between the middles of neighbouring plots.
pub const SPACING: f64 = 2.0;
/// Distance from a plot's middle to its corners.
pub const RADIUS: f64 = SPACING / 1.732_050_8;
/// Seconds between ticks of the simulation.
pub const TICK: f64 = 0.1;

const RULES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/rules/seasons.grg");
const ISLAND: &str = include_str!("../island.txt");

/// Where the attributes the program itself reads are kept.
#[derive(Debug)]
pub struct Names {
    pub plot: TypeId,
    pub lamp: TypeId,
    pub seed: TypeId,
    pub plant: TypeId,
    pub walker: TypeId,
    pub stem: TypeId,
    pub tip: TypeId,
    pub bulb: TypeId,
    pub joined: TypeId,
    pub rift: TypeId,
    pub fold: TypeId,
    pub on: TypeId,
    pub rooted: TypeId,
    pub tether: TypeId,
    pub bears: TypeId,
    pub of: TypeId,
    pub stands: TypeId,
    pub carries: TypeId,
    program: Arc<Program>,
}

impl Names {
    fn new(program: Arc<Program>) -> Self {
        let model = program.model();
        let node = |name: &str| model.nodes.find(name).expect("the rules define it");
        let edge = |name: &str| model.edges.find(name).expect("the rules define it");
        Self {
            plot: node("Plot"),
            lamp: node("Lamp"),
            seed: node("Seed"),
            plant: node("Plant"),
            walker: node("Walker"),
            stem: node("Stem"),
            tip: node("Tip"),
            bulb: node("Bulb"),
            joined: edge("Joined"),
            rift: edge("Rift"),
            fold: edge("Fold"),
            on: edge("On"),
            rooted: edge("Rooted"),
            tether: edge("Tether"),
            bears: edge("Bears"),
            of: edge("Of"),
            stands: edge("Stands"),
            carries: edge("Carries"),
            program,
        }
    }

    /// Reads a number kept by a node.
    pub fn of(&self, graph: &Graph, node: NodeId, attribute: &str) -> f64 {
        let class = graph.node_class(node);
        let slot = self.program.model().nodes[class].slot(attribute);
        number(graph.node_value(node, slot.expect("the class has it")))
    }

    fn slot(&self, class: TypeId, attribute: &str) -> usize {
        let slot = self.program.model().nodes[class].slot(attribute);
        slot.expect("the class has it")
    }
}

pub fn number(value: &Value) -> f64 {
    match value {
        Value::Double(d) => *d,
        Value::Int(i) => f64::from(*i),
        _ => 0.0,
    }
}

pub struct World {
    pub graph: Graph,
    pub names: Arc<Names>,
    pub walker: NodeId,
    program: Arc<Program>,
    engine: Engine,
}

impl World {
    /// The island as it was made, at a point in the year.
    pub fn new(seconds: f64) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let program = Arc::new(Program::new(&syntax::load(RULES)?)?);
        let names = Arc::new(Names::new(program.clone()));
        let mut graph = program.new_graph();
        graph.seed(7);
        let walker = lay_out(&mut graph, &names);
        let mut engine = Engine::new(program.clone());
        engine.apply(&mut graph, "Begin", &[seconds.into()])?;
        Ok(Self {
            graph,
            names,
            walker,
            program,
            engine,
        })
    }

    /// A copy to look ahead with, for use on another thread.
    pub fn split(&self) -> Self {
        Self {
            graph: self.graph.snapshot(),
            names: self.names.clone(),
            walker: self.walker,
            program: self.program.clone(),
            engine: Engine::new(self.program.clone()),
        }
    }

    pub fn tick(&mut self) -> Result<(), RuntimeError> {
        self.engine.apply(&mut self.graph, "Tick", &[]).map(|_| ())
    }

    /// Applies one of the player's rules. Says whether it did anything.
    pub fn act(&mut self, rule: &str, on: &[Value]) -> Result<bool, RuntimeError> {
        let mut arguments = vec![self.walker.into()];
        arguments.extend_from_slice(on);
        Ok(self.engine.apply(&mut self.graph, rule, &arguments)?.is_some())
    }

    pub fn global(&self, name: &str) -> f64 {
        let number_of = self.program.global(name).expect("the rules define it");
        number(self.graph.global(number_of))
    }

    /// The part of the year at a place that keeps up with it, from 0 to 1.
    pub fn year(&self) -> f64 {
        self.global("year")
    }
}

/// Builds the island from its drawing.
fn lay_out(graph: &mut Graph, names: &Names) -> NodeId {
    let rows: Vec<&[u8]> = ISLAND
        .lines()
        .skip_while(|line| line.starts_with('#') || line.is_empty())
        .map(str::as_bytes)
        .collect();
    let widest = rows.iter().map(|row| row.len() / 2).max().unwrap_or(0);
    let middle = [widest as f64 / 2.0, rows.len() as f64 / 2.0];
    let model = names.program.model();
    let slot = |name: &str| names.slot(names.plot, name);
    let (x_slot, z_slot, base_slot, lag_slot) = (slot("x"), slot("z"), slot("base"), slot("lag"));

    let mut plots = vec![vec![None; widest + 1]; rows.len()];
    let walker = graph.add_node(names.walker);
    for (r, row) in rows.iter().enumerate() {
        for (c, place) in row.chunks(2).enumerate() {
            let height = place[0];
            if !height.is_ascii_digit() {
                continue;
            }
            let plot = graph.add_node(names.plot);
            plots[r][c] = Some(plot);
            let x = (c as f64 + (r % 2) as f64 * 0.5 - middle[0]) * SPACING;
            let z = (r as f64 - middle[1]) * SPACING * 0.866_025_4;
            let base = f64::from(height - b'0') * 0.42 + noise(x * 0.45, z * 0.45) * 0.35;
            // The year comes in from the south-west, bending as it goes.
            let across = (x - z * 0.5) / (widest as f64 * SPACING) + 0.5;
            let lag = across * 0.2 + noise(x * 0.07 + 40.0, z * 0.07) * 0.07;
            for (slot, value) in [
                (x_slot, x),
                (z_slot, z),
                (base_slot, base),
                (lag_slot, lag),
            ] {
                *graph.node_value_mut(plot, slot) = value.into();
            }
            match place.get(1) {
                Some(b'L') => {
                    let lamp = graph.add_node(names.lamp);
                    graph.add_edge(names.on, lamp, plot);
                }
                Some(b's') => {
                    let seed = graph.add_node(names.seed);
                    graph.add_edge(names.on, seed, plot);
                }
                Some(b'P') => {
                    graph.add_edge(names.stands, walker, plot);
                }
                _ => {}
            }
        }
    }

    let grain = model.edges[names.joined].slot("grain").expect("seams have it");
    for r in 0..rows.len() {
        for c in 0..=widest {
            let Some(a) = plots[r][c] else { continue };
            // East, south-west and south-east. The others are seen from there.
            let below = c + r % 2;
            let near = [(r, c + 1), (r + 1, below.wrapping_sub(1)), (r + 1, below)];
            for (r, c) in near {
                let Some(&Some(b)) = plots.get(r).and_then(|row| row.get(c)) else {
                    continue;
                };
                let edge = graph.add_edge(names.joined, a, b);
                let at = |slot| {
                    let ends = [a, b].map(|plot| number(graph.node_value(plot, slot)));
                    (ends[0] + ends[1]) * 0.5
                };
                let (x, z) = (at(x_slot), at(z_slot));
                // Veins of weak ground, for cracks to follow.
                let vein = (noise(x * 0.12, z * 0.12 + 90.0) - 0.5).abs() * 2.0;
                let strength = 0.55 + vein * 1.1 + noise(x * 1.7, z * 1.7) * 0.5;
                *graph.edge_value_mut(edge, grain) = strength.into();
            }
        }
    }
    walker
}

/// Smooth noise between 0 and 1.
pub fn noise(x: f64, y: f64) -> f64 {
    let hash = |x: f64, y: f64| {
        let n = (x * 127.1 + y * 311.7).sin() * 43_758.545_3;
        n - n.floor()
    };
    let (i, j) = (x.floor(), y.floor());
    let ease = |t: f64| t * t * (3.0 - 2.0 * t);
    let (u, v) = (ease(x - i), ease(y - j));
    let mix = |a: f64, b: f64, t: f64| a + (b - a) * t;
    let top = mix(hash(i, j), hash(i + 1.0, j), u);
    let bottom = mix(hash(i, j + 1.0), hash(i + 1.0, j + 1.0), u);
    mix(top, bottom, v)
}
