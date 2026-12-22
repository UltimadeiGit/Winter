//! The window as a graph, the rules at work on it, and plain ways to read it.

use std::{collections::HashMap, sync::Arc};

use glam::{Vec2, vec2};
use winter::graph::{Engine, Graph, NodeId, Program, TypeId, Value, syntax};

use crate::picture::{Picture, Shape, picture};

const RULES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/rules/leadlight.grg");
pub type Failure = Box<dyn std::error::Error + Send + Sync>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneKind {
    Shut,
    Loose,
    Gap,
    Dark,
    Murk,
    Lit,
}

/// A side, and how far along it is in getting hot, cold or thin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SideKind {
    Weld,
    Lead,
    Hot(i32),
    Bar,
    Drip(i32),
}

/// The classes and attributes that Rust reads.
#[derive(Clone)]
pub struct Names {
    pub side: TypeId,
    pub chip: TypeId,
    pub pane: TypeId,
    pub spot: TypeId,
    pub end: TypeId,
    pub rim: TypeId,
    pub within: TypeId,
    pub on: TypeId,
    of: TypeId,
    by: TypeId,
    at: TypeId,
    spark: TypeId,
    sides: [TypeId; 5],
    panes: [TypeId; 7],
    shape: TypeId,
    slots: HashMap<&'static str, usize>,
}

const SLOTS: [(&str, &[&str]); 9] = [
    ("Spot", &["x", "y"]),
    ("Hot", &["heat"]),
    ("Bar", &["opens"]),
    ("Drip", &["left"]),
    ("Chip", &["sx", "sy", "n", "size"]),
    ("Pane", &["hue", "tint", "jewel"]),
    ("Tier", &["done", "n", "open"]),
    ("Shape", &["number"]),
    ("Spark", &["since"]),
];

impl Names {
    fn new(program: &Program) -> Self {
        let model = program.model();
        let node = |name: &str| model.nodes.find(name).expect("the rules define it");
        let edge = |name: &str| model.edges.find(name).expect("the rules define it");
        let slots = SLOTS.iter().flat_map(|(class, names)| {
            let class = &model.nodes[node(class)];
            names
                .iter()
                .map(|name| (*name, class.slot(name).expect("it has it")))
        });
        Self {
            side: node("Side"),
            chip: node("Chip"),
            pane: node("Pane"),
            spot: node("Spot"),
            end: edge("End"),
            rim: edge("Rim"),
            within: edge("In"),
            on: edge("On"),
            of: edge("Of"),
            by: edge("By"),
            spark: node("Spark"),
            at: edge("At"),
            sides: ["Weld", "Lead", "Hot", "Bar", "Drip"].map(node),
            panes: ["Shut", "Loose", "Gap", "Dark", "Murk", "Lit", "Crowned"].map(node),
            shape: node("Shape"),
            slots: slots
                .chain([(
                    "shape_hue",
                    model.nodes[node("Shape")].slot("hue").expect("it has one"),
                )])
                .collect(),
        }
    }
}

/// Reads a graph by the names of the window's parts.
#[derive(Clone, Copy)]
pub struct Reader<'a> {
    pub graph: &'a Graph,
    pub names: &'a Names,
}

impl<'a> Reader<'a> {
    fn int(self, node: NodeId, name: &str) -> i32 {
        match self.graph.node_value(node, self.names.slots[name]) {
            Value::Int(n) => *n,
            _ => 0,
        }
    }

    fn number(self, node: NodeId, name: &str) -> f32 {
        match self.graph.node_value(node, self.names.slots[name]) {
            Value::Double(n) => *n as f32,
            _ => 0.0,
        }
    }

    fn truth(self, node: NodeId, name: &str) -> bool {
        *self.graph.node_value(node, self.names.slots[name]) == Value::Boolean(true)
    }

    pub fn is(self, node: NodeId, class: TypeId) -> bool {
        let nodes = &self.graph.model().nodes;
        nodes.is_a(self.graph.node_class(node), class)
    }

    fn out(self, node: NodeId, class: TypeId) -> impl Iterator<Item = NodeId> + 'a {
        let graph = self.graph;
        let edges = graph
            .outgoing(node)
            .filter(move |&e| graph.edge_class(e) == class);
        edges.map(|e| graph.target(e))
    }

    fn back(self, node: NodeId, class: TypeId) -> impl Iterator<Item = NodeId> + 'a {
        let graph = self.graph;
        let edges = graph
            .incoming(node)
            .filter(move |&e| graph.edge_class(e) == class);
        edges.map(|e| graph.source(e))
    }

    pub fn place(self, spot: NodeId) -> Vec2 {
        vec2(self.number(spot, "x"), self.number(spot, "y"))
    }

    /// The two spots a side runs between.
    pub fn ends(self, side: NodeId) -> Option<[NodeId; 2]> {
        let mut ends = self.out(side, self.names.end);
        Some([ends.next()?, ends.next()?])
    }

    pub fn chips(self, side: NodeId) -> impl Iterator<Item = NodeId> + 'a {
        self.out(side, self.names.rim)
    }

    pub fn sides(self, chip: NodeId) -> impl Iterator<Item = NodeId> + 'a {
        self.back(chip, self.names.rim)
    }

    pub fn chips_of(self, pane: NodeId) -> impl Iterator<Item = NodeId> + 'a {
        self.back(pane, self.names.within)
    }

    pub fn middle(self, chip: NodeId) -> Vec2 {
        let n = self.int(chip, "n").max(1) as f32;
        vec2(self.number(chip, "sx"), self.number(chip, "sy")) / n
    }

    /// The area of a chip, more or less.
    pub fn size(self, chip: NodeId) -> f32 {
        self.number(chip, "size")
    }

    pub fn pane(self, chip: NodeId) -> Option<NodeId> {
        self.out(chip, self.names.within).next()
    }

    pub fn side_kind(self, side: NodeId) -> SideKind {
        let class = self.graph.node_class(side);
        match self.names.sides.iter().position(|c| *c == class) {
            Some(0) => SideKind::Weld,
            Some(2) => SideKind::Hot(self.int(side, "heat")),
            Some(3) => SideKind::Bar,
            Some(4) => SideKind::Drip(self.int(side, "left")),
            _ => SideKind::Lead,
        }
    }

    pub fn pane_kind(self, pane: NodeId) -> PaneKind {
        let class = self.graph.node_class(pane);
        let kinds = [
            PaneKind::Shut,
            PaneKind::Loose,
            PaneKind::Gap,
            PaneKind::Dark,
            PaneKind::Murk,
            PaneKind::Lit,
            PaneKind::Lit,
        ];
        let at = self.names.panes.iter().position(|c| *c == class);
        kinds[at.expect("every pane is one of these")]
    }

    pub fn hue(self, pane: NodeId) -> i32 {
        self.int(pane, "hue")
    }

    pub fn tint(self, pane: NodeId) -> i32 {
        self.int(pane, "tint")
    }

    pub fn jewel(self, pane: NodeId) -> bool {
        self.truth(pane, "jewel")
    }

    /// Whether light has just got to a pane.
    pub fn sparks(self, pane: NodeId) -> bool {
        let mut on = self.back(pane, self.names.on);
        on.any(|n| self.graph.node_class(n) == self.names.spark)
    }

    /// The number of the shape a pane is part of, or whose night it is in.
    pub fn shape(self, pane: NodeId) -> Option<usize> {
        let mut parts = self
            .out(pane, self.names.by)
            .chain(self.out(pane, self.names.of));
        let part = parts.next()?;
        (self.graph.node_class(part) == self.names.shape).then(|| self.int(part, "number") as usize)
    }
}

pub struct World {
    pub graph: Graph,
    pub names: Names,
    pub you: NodeId,
    pub shapes: Vec<Shape>,
    shape_nodes: Vec<NodeId>,
    tiers: Vec<NodeId>,
    engine: Engine,
    counts: [usize; 3],
}

impl World {
    /// Builds the window, with you in the chip nearest to a place.
    pub fn new(start: Vec2) -> Result<Self, Failure> {
        let program = Arc::new(Program::new(&syntax::load(RULES)?)?);
        let names = Names::new(&program);
        let counts =
            ["melts", "cracks", "falls"].map(|g| program.global(g).expect("the rules define it"));
        let mut graph = program.new_graph();
        graph.seed(11);
        *graph.global_mut(program.global("tick").expect("it is there")) = 0.into();
        *graph.global_mut(program.global("whole").expect("it is there")) = false.into();
        for count in counts {
            *graph.global_mut(count) = 0.into();
        }
        let model = program.model().clone();
        let node = |name: &str| model.nodes.find(name).expect("the rules define it");
        let edge = |name: &str| model.edges.find(name).expect("the rules define it");
        let set = |graph: &mut Graph, on: NodeId, name: &str, value: Value| {
            let slot = model.nodes[graph.node_class(on)].slot(name);
            *graph.node_value_mut(on, slot.expect("it has it")) = value;
        };
        let double = |x: f32| Value::from(f64::from(x));

        let Picture {
            shapes,
            corners,
            cuts,
        } = picture();
        let tiers: Vec<NodeId> = (1..=5)
            .map(|n| {
                let tier = graph.add_node(node("Tier"));
                set(&mut graph, tier, "n", n.into());
                set(&mut graph, tier, "open", (n == 1).into());
                tier
            })
            .collect();
        let shape_nodes: Vec<NodeId> = shapes
            .iter()
            .enumerate()
            .map(|(k, s)| {
                let shape = graph.add_node(node("Shape"));
                set(&mut graph, shape, "number", (k as i32).into());
                set(&mut graph, shape, "wants", s.wants.into());
                let numbers = [
                    ("x", s.middle.x),
                    ("y", s.middle.y),
                    ("gx", s.grain.x),
                    ("gy", s.grain.y),
                ];
                for (name, value) in numbers {
                    set(&mut graph, shape, name, double(value));
                }
                graph.add_edge(edge("Within"), shape, tiers[s.tier as usize - 1]);
                shape
            })
            .collect();
        for k in 0..8 {
            let petal = |k: usize| shape_nodes[shapes.len() - 8 + k % 8];
            graph.add_edge(edge("Beside"), petal(k), petal(k + 1));
            graph.add_edge(edge("Beside"), petal(k + 1), petal(k));
        }
        let spots: Vec<NodeId> = corners
            .iter()
            .map(|p| {
                let spot = graph.add_node(names.spot);
                set(&mut graph, spot, "x", double(p.x));
                set(&mut graph, spot, "y", double(p.y));
                spot
            })
            .collect();
        let mut chips = Vec::new();
        let mut sides: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
        let mut order = Vec::new();
        for (i, cut) in cuts.iter().enumerate() {
            let chip = graph.add_node(names.chip);
            let sum: Vec2 = cut.corners.iter().map(|k| corners[*k]).sum();
            // Rules count each corner once for each side it ends.
            set(&mut graph, chip, "sx", double(sum.x * 2.0));
            set(&mut graph, chip, "sy", double(sum.y * 2.0));
            set(&mut graph, chip, "n", (cut.corners.len() as i32 * 2).into());
            set(&mut graph, chip, "size", double(cut.area));
            let class = match (cut.shape, cut.tier) {
                (Some(_), _) => "Dark",
                (None, 1) => "Loose",
                _ => "Shut",
            };
            let pane = graph.add_node(node(class));
            set(&mut graph, pane, "hue", cut.hue.into());
            set(&mut graph, pane, "tint", (i as i32 * 7 % 32).into());
            set(&mut graph, pane, "jewel", cut.jewel.into());
            graph.add_edge(names.within, chip, pane);
            let part = cut
                .shape
                .map_or(tiers[cut.tier as usize - 1], |s| shape_nodes[s]);
            graph.add_edge(names.of, pane, part);
            chips.push(chip);
            for (k, &a) in cut.corners.iter().enumerate() {
                let b = cut.corners[(k + 1) % cut.corners.len()];
                let key = (a.min(b), a.max(b));
                let on = sides.entry(key).or_default();
                if on.is_empty() {
                    order.push(key);
                }
                on.push(i);
            }
        }
        for key in order {
            let on = &sides[&key];
            // Iron runs between the tiers, except around what is in the rose.
            let level = |i: usize| cuts[i].tier.min(4);
            let bar = on.len() == 2 && level(on[0]) != level(on[1]);
            let side = graph.add_node(names.sides[if bar { 3 } else { 1 }]);
            if bar {
                let opens = level(on[0]).max(level(on[1]));
                set(&mut graph, side, "opens", opens.into());
            }
            graph.add_edge(names.end, side, spots[key.0]);
            graph.add_edge(names.end, side, spots[key.1]);
            for &i in on.iter().take(2) {
                graph.add_edge(names.rim, side, chips[i]);
            }
        }
        let you = graph.add_node(node("You"));
        let near = (0..cuts.len())
            .filter(|i| cuts[*i].shape.is_none())
            .min_by(|a, b| {
                let far = |i: &usize| cuts[*i].middle.distance(start);
                far(a).total_cmp(&far(b))
            });
        let home = chips[near.expect("there is glass")];
        graph.add_edge(names.at, you, home);
        let mut world = Self {
            graph,
            names,
            you,
            shapes,
            shape_nodes,
            tiers,
            engine: Engine::new(program),
            counts,
        };
        world.apply("Dye", &[you.into()]);
        Ok(world)
    }

    pub fn read(&self) -> Reader<'_> {
        Reader {
            graph: &self.graph,
            names: &self.names,
        }
    }

    /// Applies a rule. Says whether it did anything.
    pub fn apply(&mut self, rule: &str, on: &[Value]) -> bool {
        let done = self.engine.apply(&mut self.graph, rule, on);
        done.unwrap_or_else(|e| panic!("{rule}: {e}")).is_some()
    }

    /// The colour you are.
    pub fn hue(&self) -> i32 {
        let model = self.graph.model();
        let slot = model.nodes[self.graph.node_class(self.you)].slot("hue");
        match self.graph.node_value(self.you, slot.expect("you have one")) {
            Value::Int(hue) => *hue,
            _ => 0,
        }
    }

    /// The chip you are in.
    pub fn chip(&self) -> NodeId {
        let read = self.read();
        let mut at = read.out(self.you, self.names.at);
        at.next().expect("you are always somewhere")
    }

    pub fn is_open(&self, tier: i32) -> bool {
        self.read().truth(self.tiers[tier as usize - 1], "open")
    }

    pub fn is_done(&self, shape: usize) -> bool {
        self.read().truth(self.shape_nodes[shape], "done")
    }

    /// Tries to give a shape your colour, from a pane where its night is.
    pub fn bring(&mut self, pane: NodeId, shape: usize) -> bool {
        let shape = self.shape_nodes[shape];
        self.apply("Bring", &[self.you.into(), pane.into(), shape.into()])
    }

    /// Whether a petal next to this one has a colour already.
    pub fn is_beside(&self, shape: usize, hue: i32) -> bool {
        let read = self.read();
        let beside = self.graph.model().edges.find("Beside");
        let mut near = self.graph.outgoing(self.shape_nodes[shape]);
        near.any(|e| {
            let other = self.graph.target(e);
            Some(self.graph.edge_class(e)) == beside
                && read.truth(other, "done")
                && read.int(other, "shape_hue") == hue
        })
    }

    /// What you have melted, cracked and let fall.
    pub fn counts(&self) -> [i32; 3] {
        self.counts.map(|g| match self.graph.global(g) {
            Value::Int(n) => *n,
            _ => 0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::picture::{BLUE, RED, VIOLET};

    /// Every chip is closed, in one pane, and lead is wherever panes meet.
    fn check(world: &World) {
        let read = world.read();
        for chip in world.graph.nodes_of(world.names.chip) {
            let pane = read.pane(chip).expect("every chip is in a pane");
            let mut spots: HashMap<NodeId, i32> = HashMap::new();
            for side in read.sides(chip) {
                for end in read.ends(side).expect("sides have two ends") {
                    *spots.entry(end).or_default() += 1;
                }
                for other in read.chips(side) {
                    let apart = read.pane(other) != Some(pane);
                    let open = matches!(read.side_kind(side), SideKind::Weld);
                    assert!(!(apart && open), "glass runs on into another pane");
                }
            }
            assert!(spots.len() > 2 && spots.values().all(|n| *n == 2));
        }
        for pane in world.graph.nodes_of(world.names.pane) {
            assert!(read.chips_of(pane).next().is_some(), "a pane of nothing");
        }
    }

    #[test]
    fn the_window_is_whole_to_begin_with() {
        let world = World::new(vec2(0.0, 6.0)).unwrap();
        check(&world);
        let read = world.read();
        let edge = world
            .graph
            .nodes_of(world.names.side)
            .filter(|s| read.chips(*s).count() < 2);
        // Only around the outside is there a side with one chip.
        for side in edge {
            let [a, b] = read.ends(side).unwrap().map(|s| read.place(s));
            let off = |p: Vec2| {
                let arch = crate::picture::arch();
                let next = arch.iter().cycle().skip(1);
                let gaps = arch.iter().zip(next).map(|(u, v)| {
                    let way = *v - *u;
                    let t = ((p - *u).dot(way) / way.length_squared()).clamp(0.0, 1.0);
                    p.distance(*u + way * t)
                });
                gaps.fold(f32::MAX, f32::min)
            };
            assert!(off(a) < 0.15 && off(b) < 0.15, "a hole at {a}");
        }
    }

    #[test]
    fn cracks_run_on_and_undo_mixtures() {
        let mut world = World::new(vec2(0.0, 6.0)).unwrap();
        let read = world.read();
        let violet = world
            .graph
            .nodes_of(world.names.pane)
            .find(|p| read.pane_kind(*p) == PaneKind::Loose && read.hue(*p) == VIOLET);
        let violet = violet.unwrap();
        let at = read.middle(read.chips_of(violet).next().unwrap());
        let before = world.graph.exactly_nodes(world.names.chip);
        let line = [at.x, at.y, 0.6, 0.8].map(|n| Value::from(f64::from(n)));
        let mut on = vec![Value::from(violet)];
        on.extend(line);
        assert!(world.apply("Strike", &on));
        assert_eq!(world.read().hue(violet), RED);
        let hues = |w: &World| {
            let read = w.read();
            let all = w.graph.nodes_of(w.names.pane);
            all.filter(|p| read.hue(*p) == BLUE).count()
        };
        assert!(hues(&world) > 0);
        for _ in 0..12 {
            world.apply("Tick", &[]);
            check(&world);
        }
        let now = world.graph.exactly_nodes(world.names.chip);
        assert!(now > before + 2, "from {before} to {now}");
    }
}
