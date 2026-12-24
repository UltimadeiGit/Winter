//! The shelf of worlds as graphs, and a plain copy of each to draw and walk in.

use std::{collections::BTreeMap, sync::Arc};

use glam::{Vec2, Vec3, vec2, vec3};
use winter::graph::{Engine, Graph, GraphId, NodeId, Program, Value, syntax};

const RULES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/rules/keepsake.grg");

pub type Failure = Box<dyn std::error::Error + Send + Sync>;

/// How many times larger a world is than the globe that shows it.
pub const K: f32 = 9.0;
/// How far the ground reaches.
pub const LAND: f32 = 14.0;
/// The most worlds there can be.
const MOST: usize = 5;

/// Places in every world, as it is printed.
pub const TABLE: Vec2 = vec2(-2.9, 6.9);
pub const BED: Vec2 = vec2(-5.4, -7.2);
pub const TRAY: Vec2 = vec2(-9.2, -4.0);
pub const LEVER: Vec2 = vec2(-6.9, -5.0);
pub const EXIT: Vec2 = vec2(9.4, -7.0);
pub const EXIT_REACH: f32 = 1.7;
pub const CANAL: f32 = 1.6;
/// Position, reach and size of whom it waits for, and its gate.
pub const PLATES: [(Vec2, f32, i32, usize); 3] = [
    (vec2(-2.6, -3.9), 0.85, 0, 0),
    (vec2(-2.6, -9.0), 0.85, 0, 0),
    (vec2(3.2, -8.9), 2.5, 1, 1),
];
pub const GATES: [Vec2; 2] = [vec2(-0.5, -6.4), vec2(7.0, -3.8)];
pub const GATE_WIDE: f32 = 2.4;
/// Hedges, by their least and greatest corners.
pub const HEDGES: [(Vec2, Vec2); 6] = [
    (vec2(-14.0, 3.9), vec2(1.8, 4.7)),
    (vec2(4.2, 3.9), vec2(14.0, 4.7)),
    (vec2(-0.9, -14.0), vec2(-0.1, -7.6)),
    (vec2(-0.9, -5.2), vec2(-0.1, -1.7)),
    (vec2(6.6, -14.0), vec2(7.4, -5.0)),
    (vec2(6.6, -2.6), vec2(7.4, -1.7)),
];
const PRESS: (Vec2, Vec2) = (vec2(-11.2, -8.5), vec2(-7.2, -5.9));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Tree,
    Rock,
    House,
    Pencil,
    Sheep,
    Twin,
    Globe,
    Bush,
}

impl Kind {
    const ALL: [Self; 8] = [
        Self::Tree,
        Self::Rock,
        Self::House,
        Self::Pencil,
        Self::Sheep,
        Self::Twin,
        Self::Globe,
        Self::Bush,
    ];

    pub fn name(self) -> &'static str {
        [
            "TREE", "ROCK", "HOUSE", "PENCIL", "SHEEP", "TWIN", "GLOBE", "BUSH",
        ][self as usize]
    }

    /// How far it is from its middle to its edge, at its usual size.
    pub fn radius(self) -> f32 {
        [0.5, 1.3, 2.0, 0.3, 0.5, 0.3, 1.5, 0.6][self as usize]
    }

    pub fn height(self) -> f32 {
        [3.3, 2.0, 3.4, 0.12, 1.0, 1.75, 2.5, 0.9][self as usize]
    }

    /// Whether you can lift one that is not small.
    fn is_light(self) -> bool {
        matches!(self, Self::Pencil | Self::Sheep | Self::Twin | Self::Globe)
    }
}

pub fn grown(level: i32) -> f32 {
    K.powi(level)
}

#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub node: NodeId,
    pub at: Vec3,
    pub yaw: f32,
    pub level: i32,
    pub run: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct Thing {
    pub body: Body,
    pub kind: Kind,
    pub glass: i32,
    pub held: bool,
}

impl Thing {
    pub fn radius(&self) -> f32 {
        self.kind.radius() * grown(self.body.level)
    }

    pub fn height(&self) -> f32 {
        self.kind.height() * grown(self.body.level)
    }

    pub fn can_be_lifted(&self) -> bool {
        self.body.level < 0 || (self.body.level == 0 && self.kind.is_light())
    }

    pub fn flat(&self) -> Vec2 {
        vec2(self.body.at.x, self.body.at.z)
    }
}

/// One world, as it is now.
#[derive(Clone, Debug, Default)]
pub struct Place {
    pub run: i32,
    pub you: Option<Body>,
    /// Whether you are held by yourself.
    pub lifted: bool,
    pub things: Vec<Thing>,
    pub down: [bool; 3],
    pub open: [bool; 2],
}

impl Place {
    pub fn held(&self) -> Option<&Thing> {
        self.things.iter().find(|t| t.held)
    }

    pub fn globe(&self, glass: i32) -> Option<&Thing> {
        let mut globes = self.things.iter();
        globes.find(|t| t.kind == Kind::Globe && t.glass == glass)
    }

    /// Whether a big enough pencil lies across the canal here.
    fn bridged(&self, p: Vec2) -> bool {
        let across = |t: &&Thing| t.kind == Kind::Pencil && t.body.level == 1 && !t.held;
        let mut pencils = self.things.iter().filter(across);
        pencils.any(|t| (p.x - t.body.at.x).abs() < 0.75 && t.body.at.z.abs() < 1.0)
    }

    /// How deep something round is inside what stands here, or 0 if it is not.
    /// Going the way that makes this less is always allowed.
    pub fn blocked(&self, p: Vec2, r: f32) -> f32 {
        let mut most = (p.length() + r - (LAND - 0.4)).max(0.0);
        let boxed = |lo: Vec2, hi: Vec2| {
            let gap = (lo - p).max(p - hi);
            let far = gap.max(Vec2::ZERO).length() + gap.max_element().min(0.0);
            (r - far).max(0.0)
        };
        for (lo, hi) in HEDGES.into_iter().chain([PRESS]) {
            most = most.max(boxed(lo, hi));
        }
        for (gate, open) in GATES.iter().zip(self.open) {
            // They let you out again, whichever side you came to be on.
            if !open && p.x < gate.x + 0.2 {
                let half = vec2(0.3, GATE_WIDE * 0.5);
                most = most.max(boxed(*gate - half, *gate + half));
            }
        }
        if !self.bridged(p) {
            most = most.max(boxed(vec2(-20.0, -CANAL), vec2(20.0, CANAL)));
        }
        let solid = |t: &&Thing| !t.held && t.body.level >= 0 && t.kind != Kind::Pencil;
        for thing in self.things.iter().filter(solid) {
            let far = thing.flat().distance(p);
            most = most.max(thing.radius() + r - far);
        }
        most
    }

    pub fn floor(&self, p: Vec2) -> f32 {
        if self.bridged(p) && p.y.abs() < 3.2 {
            return 0.75;
        }
        [0.0, 0.25, 0.5]
            .into_iter()
            .zip([9.0, EXIT_REACH, EXIT_REACH - 0.45])
            .filter(|(_, reach)| p.distance(EXIT) < *reach)
            .map(|(high, _)| high)
            .fold(0.0, f32::max)
    }
}

pub struct World {
    graph: Graph,
    engine: Engine,
    program: Arc<Program>,
    here: NodeId,
    pub glasses: Vec<(NodeId, GraphId)>,
    pub places: BTreeMap<GraphId, Place>,
}

impl World {
    pub fn new() -> Result<Self, Failure> {
        let program = Arc::new(Program::new(&syntax::load(RULES)?)?);
        let model = program.model().clone();
        let node = |name: &str| model.nodes.find(name).expect("the rules define it");
        let set = |graph: &mut Graph, class: &str, values: &[(&str, Value)]| {
            let id = graph.add_node(node(class));
            for (name, value) in values {
                let slot = model.nodes[node(class)].slot(name).expect("it has it");
                *graph.node_value_mut(id, slot) = value.clone();
            }
            id
        };
        let n = |x: f32| Value::Double(x.into());
        let mut world = program.new_graph();
        set(&mut world, "Sheet", &[("run", 0.into())]);
        set(&mut world, "You", &[("x", n(1.2)), ("z", n(9.4))]);
        let mut put = |kind: Kind, x: f32, z: f32, level: i32, yaw: f32, y: f32| {
            let which = model.enum_item("Kind", kind.name()).expect("it is one");
            let mut all = vec![("kind", which), ("level", level.into())];
            all.extend(
                [
                    ("x", x),
                    ("y", y),
                    ("z", z),
                    ("hx", x),
                    ("hz", z),
                    ("yaw", yaw),
                ]
                .map(|(a, v)| (a, n(v))),
            );
            if kind == Kind::Globe {
                all.push(("glass", 0.into()));
            }
            set(&mut world, "Thing", &all);
        };
        put(Kind::Globe, TABLE.x, TABLE.y, 0, 0.0, 0.45);
        put(Kind::Rock, 3.0, 4.3, 0, 0.4, 0.0);
        put(Kind::House, 7.4, 8.6, 0, -0.5, 0.0);
        put(Kind::Pencil, -1.4, 2.75, 0, 1.2, 0.0);
        for (x, z) in [
            (-8.4, 7.2),
            (-6.2, 10.6),
            (4.2, 11.8),
            (-11.0, 5.9),
            (-3.6, -11.8),
            (-11.9, 2.7),
            (10.8, 5.9),
            (5.2, -12.1),
            (11.6, 2.8),
            (-1.9, 12.3),
        ] {
            put(Kind::Tree, x, z, 0, x, 0.0);
        }
        for (x, z) in [
            (-9.6, 9.4),
            (4.2, 7.3),
            (12.0, -2.9),
            (7.8, 2.8),
            (-12.6, -2.6),
        ] {
            put(Kind::Bush, x, z, 0, z, 0.0);
        }
        put(Kind::Sheep, -6.2, 7.6, 0, 1.0, 0.0);
        put(Kind::Sheep, 9.6, 6.3, 0, 2.0, 0.0);
        for (at, reach, level, _) in PLATES {
            set(
                &mut world,
                "Plate",
                &[
                    ("x", n(at.x)),
                    ("z", n(at.y)),
                    ("reach", n(reach)),
                    ("level", level.into()),
                ],
            );
        }
        for _ in GATES {
            set(&mut world, "Gate", &[]);
        }
        set(
            &mut world,
            "Exit",
            &[("x", n(EXIT.x)), ("z", n(EXIT.y)), ("reach", n(EXIT_REACH))],
        );
        let opens = model.edges.find("Opens").expect("the rules define it");
        let gates: Vec<_> = world.nodes_of(node("Gate")).collect();
        let plates: Vec<_> = world.nodes_of(node("Plate")).collect();
        for (plate, about) in plates.into_iter().zip(PLATES) {
            world.add_edge(opens, plate, gates[about.3]);
        }

        // The world goes on the shelf once, and is referred to twice.
        let mut graph = program.new_graph();
        graph.seed(11);
        let count = program.global("glasses").expect("the rules define it");
        *graph.global_mut(count) = 1.into();
        let place = graph.add_graph(world);
        set(&mut graph, "Glass", &[("inside", place.into())]);
        let here = set(&mut graph, "Here", &[("place", place.into())]);
        let mut world = Self {
            engine: Engine::new(program.clone()),
            graph,
            program,
            here,
            glasses: Vec::new(),
            places: BTreeMap::new(),
        };
        world.read();
        Ok(world)
    }

    fn slot(&self, class: &str, name: &str) -> usize {
        let nodes = &self.program.model().nodes;
        let class = nodes.find(class).expect("the rules define it");
        nodes[class].slot(name).expect("it has it")
    }

    /// The world you are in.
    pub fn here(&self) -> GraphId {
        match self.graph.node_value(self.here, self.slot("Here", "place")) {
            Value::Graph(id) => *id,
            _ => unreachable!("you are always somewhere"),
        }
    }

    pub fn place(&self) -> &Place {
        &self.places[&self.here()]
    }

    pub fn you(&self) -> Body {
        self.place().you.expect("you are where you are")
    }

    pub fn inside(&self, glass: i32) -> GraphId {
        self.glasses[glass as usize].1
    }

    /// Applies a rule to the shelf. Says whether it did anything.
    pub fn apply(&mut self, rule: &str, on: &[Value]) -> bool {
        let done = self.engine.apply(&mut self.graph, rule, on);
        self.read();
        done.expect("the rules are right").is_some()
    }

    /// Applies a rule to one of the worlds.
    pub fn apply_in(&mut self, place: GraphId, rule: &str, on: &[Value]) -> bool {
        let engine = &mut self.engine;
        let done = self.graph.within(place, |g| engine.apply(g, rule, on));
        self.read();
        let done = done
            .expect("no rule is at work")
            .expect("the rules are right");
        done.is_some()
    }

    /// As a rule about a glass and a point inside it.
    pub fn apply_at(&mut self, rule: &str, glass: i32, at: Vec3) -> bool {
        let node = self.glasses[glass as usize].0;
        let [x, y, z] = at.to_array().map(|v| Value::Double(v.into()));
        self.apply(rule, &[self.here.into(), node.into(), x, y, z])
    }

    /// Takes out what is given, and leaves nothing picked.
    pub fn take_out(&mut self, glass: i32, thing: NodeId) -> bool {
        let (node, place) = self.glasses[glass as usize];
        self.pick(place, thing);
        let done = self.apply("TakeOut", &[self.here.into(), node.into()]);
        self.apply_in(place, "Unpick", &[]);
        done
    }

    fn pick(&mut self, place: GraphId, thing: NodeId) {
        self.apply_in(place, "Pick", &[thing.into()]);
    }

    pub fn lift_yourself(&mut self, glass: i32) -> bool {
        let (you, place) = (self.you().node, self.inside(glass));
        if place != self.here() {
            return false;
        }
        self.pick(place, you);
        let done = self.apply_in(place, "LiftYourself", &[]);
        self.apply_in(place, "Unpick", &[]);
        done
    }

    pub fn can_print(&self) -> bool {
        self.glasses.len() < MOST
    }

    pub fn set_you(&mut self, at: Vec3, yaw: f32) {
        let you = self.you().node;
        let here = self.here();
        let slots = ["x", "y", "z", "yaw"].map(|s| self.slot("You", s));
        let values = [at.x, at.y, at.z, yaw];
        self.graph.within(here, |g| {
            for (slot, value) in slots.into_iter().zip(values) {
                *g.node_value_mut(you, slot) = Value::Double(value.into());
            }
        });
        if let Some(you) = self.places.get_mut(&here).and_then(|p| p.you.as_mut()) {
            (you.at, you.yaw) = (at, yaw);
        }
    }

    fn read(&mut self) {
        let model = self.program.model().clone();
        let node = |name: &str| model.nodes.find(name).expect("the rules define it");
        let holds = model.edges.find("Holds").expect("the rules define it");
        let (number, inside) = (self.slot("Glass", "n"), self.slot("Glass", "inside"));
        let glasses = self.graph.nodes_of(node("Glass"));
        let mut glasses: Vec<_> = glasses
            .map(|g| {
                let Value::Graph(id) = self.graph.node_value(g, inside) else {
                    unreachable!("every glass shows something");
                };
                (int(&self.graph, g, number), (g, *id))
            })
            .collect();
        glasses.sort_by_key(|g| g.0);
        self.glasses = glasses.into_iter().map(|g| g.1).collect();
        let body_slots = ["x", "y", "z", "yaw", "level", "run"].map(|s| self.slot("You", s));
        let (kind, glass) = (self.slot("Thing", "kind"), self.slot("Thing", "glass"));
        let (run, down) = (self.slot("Sheet", "run"), self.slot("Plate", "down"));
        let open = self.slot("Gate", "open");
        self.places.clear();
        for &(_, id) in &self.glasses {
            let graph = self.graph.graph(id);
            let body = |node: NodeId| {
                let [x, y, z, yaw, level, run] = body_slots;
                let real = |slot| match graph.node_value(node, slot) {
                    Value::Double(v) => *v as f32,
                    _ => 0.0,
                };
                Body {
                    node,
                    at: vec3(real(x), real(y), real(z)),
                    yaw: real(yaw),
                    level: int(graph, node, level),
                    run: int(graph, node, run),
                }
            };
            let held = |node| graph.incoming(node).any(|e| graph.edge_class(e) == holds);
            let things = graph.nodes_of(node("Thing")).map(|t| Thing {
                body: body(t),
                kind: match graph.node_value(t, kind) {
                    Value::Enum(_, k) => Kind::ALL[*k as usize],
                    _ => Kind::Rock,
                },
                glass: int(graph, t, glass),
                held: held(t),
            });
            let yes = |node, slot| *graph.node_value(node, slot) == Value::Boolean(true);
            let mut place = Place {
                run: graph
                    .nodes_of(node("Sheet"))
                    .map(|s| int(graph, s, run))
                    .sum(),
                things: things.collect(),
                ..Place::default()
            };
            if let Some(you) = graph.nodes_of(node("You")).next() {
                place.you = Some(body(you));
                place.lifted = held(you);
            }
            for (to, plate) in place.down.iter_mut().zip(graph.nodes_of(node("Plate"))) {
                *to = yes(plate, down);
            }
            for (to, gate) in place.open.iter_mut().zip(graph.nodes_of(node("Gate"))) {
                *to = yes(gate, open);
            }
            self.places.insert(id, place);
        }
    }
}

fn int(graph: &Graph, node: NodeId, slot: usize) -> i32 {
    match graph.node_value(node, slot) {
        Value::Int(v) => *v,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(place: &Place, kind: Kind) -> usize {
        place.things.iter().filter(|t| t.kind == kind).count()
    }

    #[test]
    fn a_world_inside_itself_is_one_world() {
        let mut world = World::new().unwrap();
        assert_eq!(world.inside(0), world.here());
        let rock = *world
            .place()
            .things
            .iter()
            .find(|t| t.kind == Kind::Rock)
            .unwrap();
        assert!(world.take_out(0, rock.body.node));
        let held = *world.place().held().unwrap();
        assert_eq!((held.kind, held.body.level), (Kind::Rock, -1));
        assert_eq!(count(world.place(), Kind::Rock), 1, "there is only the one");
        assert!(world.apply_at("PutIn", 0, vec3(5.0, 0.0, 7.0)));
        let rock = world
            .place()
            .things
            .iter()
            .find(|t| t.kind == Kind::Rock)
            .unwrap();
        assert_eq!(
            (rock.body.level, rock.held, rock.flat()),
            (0, false, vec2(5.0, 7.0))
        );
    }

    #[test]
    fn a_print_goes_its_own_way_but_still_holds_the_first_world() {
        let mut world = World::new().unwrap();
        let first = world.here();
        assert!(world.apply_at("Print", 0, vec3(TRAY.x, 0.0, TRAY.y)));
        let print = world.inside(1);
        assert_ne!(print, first);
        assert!(world.places[&print].you.is_none());
        assert_eq!(count(&world.places[&print], Kind::Twin), 1);
        assert_eq!(world.places[&print].run, 1);
        assert!(world.place().globe(1).is_some());
        // The globe in the print is the old one: it shows where you came from.
        assert!(world.places[&print].globe(1).is_none());
        let old = world.places[&print].globe(0).unwrap().glass;
        assert_eq!(world.inside(old), first);
        // What is done to one is not done to the other.
        let rock = |w: &World, p| {
            let mut all = w.places[&p].things.iter();
            all.find(|t| t.kind == Kind::Rock && t.body.level == 0)
                .map(|t| t.body.node)
        };
        assert!(world.take_out(1, rock(&world, print).unwrap()));
        assert!(rock(&world, print).is_none() && rock(&world, first).is_some());
        // In, and out again by going further in, with something in your hands.
        let twin = world.places[&print]
            .things
            .iter()
            .find(|t| t.kind == Kind::Twin)
            .unwrap()
            .body
            .node;
        world.apply("Drop", &[]);
        assert!(world.apply_in(first, "Put", &[1.0.into(), 0.0.into(), 1.0.into()]));
        assert!(world.apply_at("Enter", 1, Vec3::ZERO));
        assert_eq!(world.here(), print);
        assert!(world.places[&first].you.is_none());
        assert!(world.apply_in(print, "Lift", &[twin.into()]));
        assert!(world.apply_at("Enter", 0, Vec3::ZERO));
        assert_eq!(world.here(), first);
        assert_eq!(
            world.place().held().map(|t| (t.kind, t.body.level)),
            Some((Kind::Twin, 0))
        );
    }

    #[test]
    fn you_can_only_lift_yourself_at_the_exit() {
        let mut world = World::new().unwrap();
        assert!(!world.lift_yourself(0));
        world.set_you(vec3(EXIT.x, 0.0, EXIT.y), 0.0);
        assert!(world.lift_yourself(0));
        assert!(world.place().lifted);
    }

    #[test]
    fn you_cannot_hold_yourself_twice() {
        let mut world = World::new().unwrap();
        world.set_you(vec3(EXIT.x, 0.0, EXIT.y), 0.0);
        assert!(world.lift_yourself(0));
        assert!(!world.lift_yourself(0));
        let (you, here) = (world.you().node, world.here());
        assert_eq!(world.graph.graph(here).outgoing(you).count(), 1);
    }

    #[test]
    fn a_globe_does_not_go_into_a_globe() {
        let mut world = World::new().unwrap();
        let here = world.here();
        let globe = world.place().globe(0).unwrap().body.node;
        // Not out of one either, though this one is in itself.
        world.take_out(0, globe);
        assert!(world.place().held().is_none());
        assert!(world.apply_in(here, "Lift", &[globe.into()]));
        world.apply_at("PutIn", 0, Vec3::ZERO);
        let held = world.place().held().unwrap();
        assert_eq!((held.kind, held.body.level), (Kind::Globe, 0));
        assert_eq!(world.inside(held.glass), here);
        // Whoever goes in with one in their hands leaves it behind.
        world.apply_at("Enter", 0, Vec3::ZERO);
        assert!(world.place().held().is_none());
        assert!(world.place().globe(0).is_some());
    }

    #[test]
    fn each_sheep_goes_when_it_likes() {
        let mut world = World::new().unwrap();
        let sheep = |w: &World| -> Vec<Vec2> {
            let all = w.place().things.iter();
            all.filter(|t| t.kind == Kind::Sheep)
                .map(Thing::flat)
                .collect()
        };
        let (mut alone, mut together) = (0, 0);
        let mut before = sheep(&world);
        for _ in 0..1000 {
            world.apply("Turn", &[]);
            let now = sheep(&world);
            match now.iter().zip(&before).filter(|(a, b)| a != b).count() {
                0 => {}
                1 => alone += 1,
                _ => together += 1,
            }
            before = now;
        }
        assert!(
            alone > 40 && together < 10,
            "{alone} alone, {together} together"
        );
    }

    #[test]
    fn gates_wait_for_the_right_feet() {
        let mut world = World::new().unwrap();
        let here = world.here();
        world.set_you(vec3(PLATES[0].0.x, 0.0, PLATES[0].0.y), 0.0);
        world.apply("Turn", &[]);
        assert_eq!(world.place().down, [true, false, false]);
        assert_eq!(world.place().open, [false; 2]);
        let kind = world.program.model().enum_item("Kind", "TWIN").unwrap();
        let mut twin = |level: i32, at: Vec2| {
            let [x, z] = at.to_array().map(|v| Value::Double(v.into()));
            let on = [
                kind.clone(),
                level.into(),
                1.into(),
                x,
                0.0.into(),
                z,
                0.0.into(),
            ];
            assert!(world.apply_in(here, "Make", &on));
            world.apply("Turn", &[]);
            (world.place().down, world.place().open)
        };
        assert_eq!(twin(0, PLATES[2].0).1, [false; 2], "too small");
        assert_eq!(twin(0, PLATES[1].0).1, [true, false]);
        assert_eq!(twin(1, PLATES[2].0), ([true; 3], [true; 2]));
    }
}
