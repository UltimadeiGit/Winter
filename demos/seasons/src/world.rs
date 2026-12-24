//! The world as a graph: reading the island, and letting time pass.

use std::sync::Arc;

use winter::graph::{Engine, Graph, NodeId, Program, RuntimeError, TypeId, Value, syntax};

/// Distance between the middles of neighbouring plots.
pub const SPACING: f64 = 2.0;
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
    /// Where seams keep how far they have opened, and folds how large they are.
    pub gap: usize,
    pub strain: usize,
    pub grain: usize,
    pub size: usize,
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
            strain: model.edges[edge("Joined")]
                .slot("strain")
                .expect("seams have it"),
            grain: model.edges[edge("Joined")]
                .slot("grain")
                .expect("seams have it"),
            gap: model.edges[edge("Rift")]
                .slot("gap")
                .expect("seams have it"),
            size: model.edges[edge("Fold")]
                .slot("size")
                .expect("folds have it"),
            program,
        }
    }

    /// Every class of edge there can be.
    pub fn edges(&self) -> [TypeId; 10] {
        [
            self.joined,
            self.rift,
            self.fold,
            self.on,
            self.rooted,
            self.tether,
            self.bears,
            self.of,
            self.stands,
            self.carries,
        ]
    }

    /// Reads a number kept by a node.
    pub fn of(&self, graph: &Graph, node: NodeId, attribute: &str) -> f64 {
        let class = graph.node_class(node);
        let slot = self.program.model().nodes[class].slot(attribute);
        number(graph.node_value(node, slot.expect("the class has it")))
    }

    pub fn slot(&self, class: TypeId, attribute: &str) -> usize {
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
    pub sundial: Option<NodeId>,
    program: Arc<Program>,
    engine: Engine,
}

impl World {
    /// The island as it was made, early in spring, with a year that lasts this long.
    pub fn new(seconds: f64) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let program = Arc::new(Program::new(&syntax::load(RULES)?)?);
        let names = Arc::new(Names::new(program.clone()));
        let mut graph = program.new_graph();
        graph.seed(7);
        let (walker, sundial) = lay_out(&mut graph, &names);
        let mut engine = Engine::new(program.clone());
        engine.apply(&mut graph, "Begin", &[seconds.into()])?;
        Ok(Self {
            graph,
            names,
            walker,
            sundial,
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
            sundial: self.sundial,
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
        Ok(self
            .engine
            .apply(&mut self.graph, rule, &arguments)?
            .is_some())
    }

    pub fn global(&self, name: &str) -> f64 {
        let number_of = self.program.global(name).expect("the rules define it");
        number(self.graph.global(number_of))
    }

    /// How high the mirror stands. It comes up from far below, and goes back.
    pub fn sea(&self) -> f64 {
        let missing = 1.0 - (self.global("mirror") / 45.0).clamp(0.0, 1.0);
        self.global("level") - missing * missing * 9.0
    }

    pub fn standing(&self) -> Option<NodeId> {
        let mut mine = self.graph.outgoing(self.walker);
        let stands = mine.find(|&e| self.graph.edge_class(e) == self.names.stands);
        stands.map(|e| self.graph.target(e))
    }

    /// Forgets the player, to see what happens with nobody there.
    pub fn leave(&mut self) {
        let mine: Vec<_> = self.graph.outgoing(self.walker).collect();
        for edge in mine {
            if self.graph.edge_class(edge) == self.names.stands {
                self.graph.delete_edge(edge);
            }
        }
    }

    /// The time in years, at a place that keeps up with it. It goes on past 1.
    pub fn year(&self) -> f64 {
        self.global("year")
    }
}

/// Builds the island from its drawing.
fn lay_out(graph: &mut Graph, names: &Names) -> (NodeId, Option<NodeId>) {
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
    let mut sundial = None;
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
            for (slot, value) in [(x_slot, x), (z_slot, z), (base_slot, base), (lag_slot, lag)] {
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
                Some(b'D') => sundial = Some(plot),
                Some(b'P') => {
                    graph.add_edge(names.stands, walker, plot);
                }
                _ => {}
            }
        }
    }

    let grain = model.edges[names.joined]
        .slot("grain")
        .expect("seams have it");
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
    (walker, sundial)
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

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    fn until(world: &mut World, year: f64) {
        while world.year() < year {
            world.tick().unwrap();
        }
    }

    /// The plot that holds a plant.
    fn plot_of(world: &World, plant: NodeId) -> NodeId {
        let graph = &world.graph;
        let holds = [world.names.rooted, world.names.tether];
        let mut edges = graph.outgoing(plant);
        let edge = edges.find(|&e| holds.contains(&graph.edge_class(e)));
        graph.target(edge.expect("something holds it"))
    }

    #[test]
    fn a_lamp_decides_whether_a_plant_lives() {
        let mut alone = World::new(240.0).unwrap();
        alone.leave();
        until(&mut alone, 0.62);
        // The same world, but for one lamp carried to each of some plants.
        let mut lit = alone.split();
        let names = alone.names.clone();
        let lamps: Vec<_> = lit.graph.nodes_of(names.lamp).collect();
        let young = |p: &NodeId| names.of(&alone.graph, *p, "sap") > 1.0;
        let plants: Vec<_> = alone
            .graph
            .nodes_of(names.plant)
            .filter(young)
            .take(4)
            .collect();
        assert_eq!(plants.len(), 4);
        for (lamp, plant) in lamps.into_iter().zip(&plants) {
            let plot = plot_of(&lit, *plant);
            assert!(lit.act("TakeLamp", &[lamp.into()]).unwrap());
            assert!(lit.act("PutLamp", &[plot.into()]).unwrap());
        }
        until(&mut alone, 1.1);
        until(&mut lit, 1.1);
        let living = |world: &World| plants.iter().filter(|&&p| world.graph.has_node(p)).count();
        println!("{} live alone, {} by a lamp", living(&alone), living(&lit));
        assert_eq!(living(&alone), 0);
        assert!(living(&lit) >= 3);
    }

    #[test]
    fn two_years_go_as_they_do_in_grgen() {
        let rules = concat!(env!("CARGO_MANIFEST_DIR"), "/rules/check.grg");
        let program = Arc::new(Program::new(&syntax::load(rules).unwrap()).unwrap());
        let mut graph = program.new_graph();
        let mut engine = Engine::new(program);
        engine.apply(&mut graph, "Go", &[]).unwrap();
        assert_eq!(
            engine.output,
            include_str!("../rules/check.txt").replace('\r', "")
        );
    }

    #[test]
    fn water_is_neither_made_nor_lost() {
        let mut world = World::new(60.0).unwrap();
        let all = |world: &World| {
            let plots = world.graph.nodes_of(world.names.plot);
            let ground: f64 = plots
                .map(|p| world.names.of(&world.graph, p, "water"))
                .sum();
            ground + world.global("sky") + world.global("mirror")
        };
        let before = all(&world);
        until(&mut world, 1.0);
        assert!((all(&world) - before).abs() < 1e-6);
    }

    #[test]
    fn plants_keep_their_distance() {
        let mut world = World::new(240.0).unwrap();
        world.leave();
        let names = world.names.clone();
        while world.year() < 0.6 {
            world.tick().unwrap();
            let graph = &world.graph;
            let plants = graph.nodes_of(names.plant);
            let held: HashSet<_> = plants.map(|p| plot_of(&world, p)).collect();
            for seam in [names.joined, names.rift] {
                for edge in graph.edges_of(seam) {
                    let ends = [graph.source(edge), graph.target(edge)];
                    let both = ends.iter().all(|plot| held.contains(plot));
                    assert!(!both, "neighbours in year {}", world.year());
                }
            }
        }
    }

    #[test]
    fn two_plants_that_wither_together_leave_no_two_seeds_on_a_plot() {
        let mut world = World::new(240.0).unwrap();
        world.leave();
        let names = world.names.clone();
        let graph = &mut world.graph;
        let seeds: Vec<_> = graph.nodes_of(names.seed).collect();
        seeds.into_iter().for_each(|seed| graph.delete_node(seed));
        // Two plants without sap, and one empty plot between them. All others have a seed.
        let plots: Vec<_> = graph.nodes_of(names.plot).collect();
        let empty = plots[plots.len() / 2];
        let seams: Vec<_> = graph.incident(empty).collect();
        let near = seams.iter().map(|&e| {
            let (a, b) = (graph.source(e), graph.target(e));
            if a == empty { b } else { a }
        });
        let dying: Vec<_> = near.take(2).collect();
        for &plot in &dying {
            let plant = graph.add_node(names.plant);
            *graph.node_value_mut(plant, names.slot(names.plant, "sap")) = (-1.0).into();
            graph.add_edge(names.rooted, plant, plot);
        }
        for &plot in &plots {
            if plot != empty && !dying.contains(&plot) {
                let seed = graph.add_node(names.seed);
                graph.add_edge(names.on, seed, plot);
            }
        }
        world.tick().unwrap();
        assert_eq!(world.graph.nodes_of(names.plant).count(), 0);
        assert_eq!(world.graph.nodes_of(names.seed).count(), plots.len());
    }
}
