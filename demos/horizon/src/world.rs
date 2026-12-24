//! The world as graphs, and the rules at work on it.

use std::{collections::HashSet, f32::consts::TAU, sync::Arc, time::Instant};

use glam::{Quat, Vec2, Vec3, vec2, vec3};
use winter::{
    graph::{Engine, Graph, GraphId, NodeId, Program, TypeId, Value, syntax},
    mesh::{Skin, Work, add_mesh},
    render::{Mesh, Patch, Vertex},
};

const RULES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/rules/horizon.grg");
pub type Failure = Box<dyn std::error::Error + Send + Sync>;

pub const TICKS: f32 = 30.0;
/// The height of the hole, and the radius of the ball the world becomes.
pub const HOLE: f32 = 40.0;
pub const EDGE: f32 = 170.0;
/// The distance between points, once the world is a ball.
const SPACING: f32 = 1.55;
/// Where you begin.
pub const START: Vec2 = vec2(3.0, 24.0);
const NEVER: i32 = 1 << 30;

/// Something standing on the land.
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    pub shape: usize,
    pub at: Vec3,
    pub yaw: f32,
    pub size: f32,
    /// The face of the land it stands on.
    pub face: usize,
}

/// What there is to begin with. Vertices and triangles of the land are in the
/// order of the points and faces given.
pub struct Start {
    pub land: Mesh,
    pub points: Vec<NodeId>,
    pub shapes: Vec<Mesh>,
    pub placed: Vec<Placed>,
}

pub enum Change {
    Land(Patch),
    /// A thing got a mesh of its own.
    Torn(usize, Box<Mesh>),
    Thing(usize, Patch),
}

/// What one tick did.
pub struct Frame {
    pub tick: i32,
    pub changes: Vec<Change>,
    pub work: Work,
    /// How long all of it took: the rules, and finding out what to redraw.
    pub seconds: f32,
}

#[derive(Clone)]
struct State {
    graph: Graph,
    land: Skin,
    things: Vec<Option<Skin>>,
    tick: i32,
}

pub struct World {
    now: State,
    /// From when the hole woke.
    kept: Option<State>,
    engine: Engine,
    land: NodeId,
    things: Vec<NodeId>,
    shape_slot: usize,
    begun: usize,
}

impl World {
    pub fn new() -> Result<(Self, Start), Failure> {
        let program = Arc::new(Program::new(&syntax::load(RULES)?)?);
        let model = program.model().clone();
        let node = |name: &str| model.nodes.find(name).expect("the rules define it");
        let slot = |class: TypeId, name: &str| model.nodes[class].slot(name).expect("it has it");
        let begun = program.global("begun").expect("the rules define it");
        let mut graph = program.new_graph();
        graph.seed(3);
        *graph.global_mut(begun) = NEVER.into();

        let land = land();
        let ground = node("Ground");
        let mut inside = wound(&program);
        let (points, faces) = add_mesh(&mut inside, &land, ground);
        for &point in &points {
            for (from, to) in [("x", "rx"), ("y", "ry"), ("z", "rz")] {
                let value = inside.node_value(point, slot(ground, from)).clone();
                *inside.node_value_mut(point, slot(ground, to)) = value;
            }
        }
        let skin = Skin::new(&inside, 0.0);
        let shape_slot = slot(node("Thing"), "shape");
        let land_node = graph.add_node(node("Land"));
        let id = graph.add_graph(inside);
        *graph.node_value_mut(land_node, shape_slot) = id.into();

        // Everything of one kind shares one graph.
        let shapes = vec![tree(), rock(), house()];
        let shared: Vec<GraphId> = shapes
            .iter()
            .map(|shape| {
                let mut inside = wound(&program);
                add_mesh(&mut inside, shape, ground);
                graph.add_graph(inside)
            })
            .collect();
        let placed = place(&land);
        let prop = node("Prop");
        let mut things = Vec::new();
        for p in &placed {
            let thing = graph.add_node(prop);
            let near = land.indices[p.face * 3..][..3].iter().min_by(|a, b| {
                let far = |i: &u32| Vec3::from(land.vertices[*i as usize].position).distance(p.at);
                far(a).total_cmp(&far(b))
            });
            let root = points[*near.expect("there are three") as usize];
            let values: [(&str, Value); 8] = [
                ("shape", shared[p.shape].into()),
                ("root", root.into()),
                ("face", faces[p.face].into()),
                ("px", f64::from(p.at.x).into()),
                ("py", f64::from(p.at.y).into()),
                ("pz", f64::from(p.at.z).into()),
                ("yaw", f64::from(p.yaw).into()),
                ("size", f64::from(p.size).into()),
            ];
            for (name, value) in values {
                *graph.node_value_mut(thing, slot(prop, name)) = value;
            }
            things.push(thing);
        }
        let start = Start {
            land: skin.mesh().clone(),
            points,
            shapes,
            placed,
        };
        let world = Self {
            now: State {
                graph,
                land: skin,
                things: vec![None; things.len()],
                tick: 0,
            },
            kept: None,
            engine: Engine::new(program),
            land: land_node,
            things,
            shape_slot,
            begun,
        };
        Ok((world, start))
    }

    pub fn apply(&mut self, rule: &str, on: &[Value]) {
        if let Err(e) = self.engine.apply(&mut self.now.graph, rule, on) {
            eprintln!("{rule}: {e}");
        }
    }

    /// Applies a rule to the land by itself.
    pub fn apply_to_land(&mut self, rule: &str, on: &[Value]) {
        let graph = &mut self.now.graph;
        let Value::Graph(id) = *graph.node_value(self.land, self.shape_slot) else {
            unreachable!("the land has a shape");
        };
        let engine = &mut self.engine;
        if let Some(Err(e)) = graph.within(id, |land| engine.apply(land, rule, on)) {
            eprintln!("{rule}: {e}");
        }
    }

    /// Lets a tick pass, and brings every mesh that could have changed up to date.
    pub fn advance(&mut self) -> Frame {
        let start = Instant::now();
        self.apply("Advance", &[]);
        self.now.tick += 1;
        let (tick, time) = (self.now.tick, self.now.tick as f32 / TICKS);
        let mut changes = Vec::new();
        let mut work = Work::default();
        let State {
            graph,
            land,
            things,
            ..
        } = &mut self.now;
        let (slot, graph) = (self.shape_slot, &*graph);
        let shape = |node: NodeId| match graph.node_value(node, slot) {
            Value::Graph(id) => *id,
            _ => unreachable!("everything has a shape"),
        };
        let mut count = |did: Work| {
            work.points += did.points;
            work.normals += did.normals;
            work.faces += did.faces;
        };
        let patch = land.update(graph.graph(shape(self.land)), time);
        count(land.work());
        if !patch.is_empty() {
            changes.push(Change::Land(patch));
        }
        for (i, (&node, skin)) in self.things.iter().zip(things).enumerate() {
            if let Some(skin) = skin {
                let patch = skin.update(graph.graph(shape(node)), time);
                count(skin.work());
                if !patch.is_empty() {
                    changes.push(Change::Thing(i, patch));
                }
            } else if is_free(graph, node) {
                let new = Skin::new(graph.graph(shape(node)), time);
                count(new.work());
                changes.push(Change::Torn(i, new.mesh().clone().into()));
                *skin = Some(new);
            }
        }
        Frame {
            tick,
            changes,
            work,
            seconds: start.elapsed().as_secs_f32(),
        }
    }

    pub fn wake(&mut self) {
        self.kept = Some(self.now.clone());
        self.apply("Wake", &[]);
    }

    /// Goes back to when the hole woke, as if it had not.
    pub fn go_back(&mut self) {
        if let Some(kept) = self.kept.take() {
            self.now = kept;
            debug_assert_eq!(*self.now.graph.global(self.begun), NEVER.into());
        }
    }

    #[cfg(test)]
    pub fn land_graph(&self) -> &Graph {
        let Value::Graph(id) = self.now.graph.node_value(self.land, self.shape_slot) else {
            unreachable!()
        };
        self.now.graph.graph(*id)
    }

    /// Checks that all the small changes have come to what starting over gives.
    #[cfg(test)]
    pub fn land_skin(&self) -> &Skin {
        &self.now.land
    }
}

fn is_free(graph: &Graph, node: NodeId) -> bool {
    let slot = graph.model().nodes[graph.node_class(node)].slot("free");
    *graph.node_value(node, slot.expect("props have it")) == Value::Boolean(true)
}

/// A graph with nothing in it but a clock.
fn wound(program: &Program) -> Graph {
    let model = program.model();
    let node = |name: &str| model.nodes.find(name).expect("the rules define it");
    let mut graph = program.new_graph();
    let tick = node("Tick");
    let ticks = (0..32).map(|n: i32| {
        let node = graph.add_node(tick);
        let slot = model.nodes[tick].slot("n").expect("ticks have it");
        *graph.node_value_mut(node, slot) = n.into();
        Value::Node(node)
    });
    let ticks = Value::Array(Arc::new(ticks.collect()));
    let clock = graph.add_node(node("Clock"));
    let slot = model.nodes[node("Clock")].slot("ticks");
    *graph.node_value_mut(clock, slot.expect("clocks have it")) = ticks;
    graph
}

fn noise(p: Vec2) -> f32 {
    let hash = |x: f32, y: f32| {
        let n = (x as i32).wrapping_mul(374_761_393) ^ (y as i32).wrapping_mul(668_265_263);
        let n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
        ((n ^ (n >> 16)) & 0xffff) as f32 / 65535.0
    };
    let (cell, part) = (p.floor(), p - p.floor());
    let s = part * part * (3.0 - 2.0 * part);
    let row = |y: f32| {
        let (a, b) = (hash(cell.x, cell.y + y), hash(cell.x + 1.0, cell.y + y));
        a + (b - a) * s.x
    };
    row(0.0) + (row(1.0) - row(0.0)) * s.y
}

/// How much larger things are at a distance, so that they are all of one size
/// once the world is a ball: the map shrinks by just as much.
fn grown(p: Vec2) -> f32 {
    1.0 + p.length_squared() / (4.0 * HOLE * HOLE)
}

/// Where a place in the flat world would be on a map of the ball.
fn on_ball(p: Vec2) -> Vec2 {
    p.normalize_or_zero() * 2.0 * HOLE * (p.length() / (2.0 * HOLE)).atan()
}

fn height(p: Vec2) -> f32 {
    let q = on_ball(p);
    let hills =
        noise(q * 0.075 + 31.0) * 0.65 + noise(q * 0.17 + 7.0) * 0.27 + noise(q * 0.4) * 0.08;
    let hills = (hills - 0.38).max(-0.12);
    (hills * 13.0 + hills.max(0.0).powi(2) * 26.0) * grown(p).powf(0.9)
}

/// Rings of points that are evenly spread over the ball, not the flat world.
fn land() -> Mesh {
    let mut mesh = Mesh {
        two_sided: true,
        ..Mesh::default()
    };
    let step = SPACING / HOLE;
    let last = 2.0 * (EDGE / (2.0 * HOLE)).atan();
    let rings = (last / step).round() as u32;
    let mut inner: (u32, u32, f32) = (0, 1, 0.0);
    let point = |p: Vec2| {
        let y = height(p);
        let high = y / grown(p);
        let speck = noise(p * 1.9 + 50.0) * 0.1;
        let light = match high {
            h if h > 5.2 => 1.0,
            h if h > 0.2 => 0.72 + speck,
            _ => 0.42 + speck,
        };
        let light = (light * 255.0) as u8;
        Vertex {
            color: [light, light, light, 0],
            ..Vertex::new(vec3(p.x, y, p.y), Vec3::Y)
        }
    };
    mesh.vertices.push(point(Vec2::ZERO));
    for ring in 1..=rings {
        let angle = last * ring as f32 / rings as f32;
        let r = 2.0 * HOLE * (angle / 2.0).tan();
        let count = ((TAU * angle.sin() / step).round() as u32).max(6);
        let turn = noise(vec2(ring as f32 * 3.7, 0.5)) * TAU;
        let base = mesh.vertices.len() as u32;
        for k in 0..count {
            let wobble = (noise(vec2(k as f32 * 1.3, ring as f32 * 1.7)) - 0.5) * 0.5;
            let a = turn + (k as f32 + wobble) / count as f32 * TAU;
            mesh.vertices.push(point(Vec2::from_angle(a) * r));
        }
        // Around both rings at once, always moving on along the one behind.
        let (start, old, old_turn) = inner;
        let at = |n: u32, count: u32, turn: f32| turn + n as f32 / count as f32 * TAU;
        let mut i = 0;
        let begin = ((turn - old_turn).rem_euclid(TAU) / TAU * old as f32).round() as u32;
        let from = old_turn + begin as f32 / old as f32 * TAU;
        let ahead = (turn - from).rem_euclid(TAU);
        let turn_now = if ahead > TAU / 2.0 {
            ahead - TAU
        } else {
            ahead
        };
        let mut j = 0;
        let old_steps = if old == 1 { 0 } else { old };
        while i < count || j < old_steps {
            let outer = base + i % count;
            let within = start + (begin + j) % old;
            let next_outer = at(i + 1, count, turn_now);
            let next_inner = at(j + 1, old, 0.0);
            if j >= old_steps || (i < count && next_outer <= next_inner) {
                let next = base + (i + 1) % count;
                mesh.indices.extend([within, next, outer]);
                i += 1;
            } else {
                let next = start + (begin + j + 1) % old;
                mesh.indices.extend([within, next, outer]);
                j += 1;
            }
        }
        inner = (base, count, turn);
    }
    mesh
}

fn place(land: &Mesh) -> Vec<Placed> {
    let mut placed: Vec<Placed> = Vec::new();
    let mut taken = HashSet::new();
    for (face, corners) in land.indices.as_chunks::<3>().0.iter().enumerate() {
        let corners = corners.map(|i| Vec3::from(land.vertices[i as usize].position));
        let at = corners.iter().sum::<Vec3>() / 3.0;
        let flat = vec2(at.x, at.z);
        let q = on_ball(flat);
        let (woods, chance) = (noise(q * 0.09 + 90.0), noise(q * 7.3 + 11.0));
        let high = at.y / grown(flat);
        let shape = match chance {
            _ if flat.distance(START) < 10.0 + flat.length() * 0.03 => continue,
            c if c > 0.93 && high < 1.5 && woods < 0.5 => 2,
            c if c > 0.85 && high < 5.0 && woods > 0.48 => 0,
            c if c < 0.06 => 1,
            _ => continue,
        };
        let room = if shape == 2 { 5.0 } else { 2.2 };
        let near = |other: &Placed| on_ball(vec2(other.at.x, other.at.z)).distance(q) < room;
        if flat.length() > EDGE - 14.0 || placed.iter().any(near) || !taken.insert(face) {
            continue;
        }
        placed.push(Placed {
            shape,
            at,
            yaw: noise(q * 3.1) * TAU * 2.0,
            size: grown(flat) * (0.75 + noise(q * 5.7) * 0.6),
            face,
        });
    }
    placed
}

fn around(k: usize, of: usize, r: f32, y: f32) -> Vec3 {
    let (sin, cos) = (k as f32 / of as f32 * TAU).sin_cos();
    vec3(sin * r, y, cos * r)
}

fn tree() -> Mesh {
    let mut mesh = Mesh::default();
    for k in 0..5 {
        let [a, b] = [k, k + 1].map(|k| around(k, 5, 0.16, 1.3));
        let down = Vec3::Y * 1.6;
        mesh.face(&[a - down, b - down, b, a], [70, 70, 70, 0]);
    }
    for (y, r, high, light) in [
        (0.8, 1.15, 1.7, 80),
        (1.8, 0.9, 1.5, 105),
        (2.7, 0.6, 1.3, 130),
    ] {
        for k in 0..7 {
            let [a, b] = [k, k + 1].map(|k| around(k, 7, r, y));
            mesh.face(&[a, b, Vec3::Y * (y + high)], [light, light, light, 0]);
            mesh.face(&[b, a, Vec3::Y * (y + 0.25)], [40, 40, 40, 0]);
        }
    }
    mesh
}

fn rock() -> Mesh {
    let mut mesh = Mesh::default();
    let ring = |k: usize| around(k % 6, 6, 0.8 + (k % 6 % 2) as f32 * 0.25, 0.25);
    let top = |k: usize| around(k % 6, 6, 0.45, 0.8 + (k % 3) as f32 * 0.12);
    for k in 0..6 {
        let low = Vec3::Y * 0.6;
        let grey = [150, 150, 150, 0];
        mesh.face(
            &[ring(k) - low, ring(k + 1) - low, ring(k + 1), ring(k)],
            grey,
        );
        mesh.face(&[ring(k), ring(k + 1), top(k + 1), top(k)], grey);
        mesh.face(&[top(k), top(k + 1), Vec3::Y * 1.05], [235, 235, 235, 0]);
    }
    mesh
}

fn house() -> Mesh {
    let mut mesh = Mesh::default();
    let (wide, long, high) = (1.3, 1.8, 1.9);
    let (wall, roof) = ([215, 215, 215, 0], [60, 60, 60, 0]);
    for (turn, w, d) in [
        (0.0, wide, long),
        (0.25, long, wide),
        (0.5, wide, long),
        (0.75, long, wide),
    ] {
        let place = |x: f32, y: f32| Quat::from_rotation_y(turn * TAU) * vec3(x, y, d);
        mesh.face(
            &[
                place(-w, -0.8),
                place(w, -0.8),
                place(w, high),
                place(-w, high),
            ],
            wall,
        );
        if turn == 0.0 || turn == 0.5 {
            mesh.face(
                &[place(-w, high), place(w, high), place(0.0, high + 1.2)],
                wall,
            );
            let out = |x: f32, y: f32| place(x, y) * vec3(1.0, 1.0, 1.003);
            mesh.face(
                &[
                    out(-0.35, 0.0),
                    out(0.35, 0.0),
                    out(0.35, 1.1),
                    out(-0.35, 1.1),
                ],
                roof,
            );
        }
    }
    for side in [-1.0, 1.0] {
        let eave = vec3(side * (wide + 0.3), high - 0.25, long + 0.3);
        let ridge = vec3(0.0, high + 1.25, long + 0.3);
        let back = vec3(1.0, 1.0, -1.0);
        let corners = [eave, ridge, ridge * back, eave * back];
        let corners = if side > 0.0 {
            corners
        } else {
            [corners[1], corners[0], corners[3], corners[2]]
        };
        let mut up = corners;
        up.reverse();
        mesh.face(&corners.map(|c| c - Vec3::Y * 0.12), roof);
        mesh.face(&up, roof);
    }
    mesh
}

#[cfg(test)]
mod tests {
    use glam::Mat3;

    use super::*;
    use crate::walk::{Ground, Place};

    /// The whole story, checked against starting over at a few points of it.
    #[test]
    fn the_world_ends_and_every_patch_is_right() {
        let (mut world, start) = World::new().unwrap();
        let mut copy = start.land.clone();
        let points = start.points.len();
        world.apply_to_land("Heave", &[start.points[40].into(), 1.2.into()]);
        let lifted = world.advance();
        assert!((12..40).contains(&lifted.work.points), "{:?}", lifted.work);
        for _ in 0..20 {
            world.advance();
        }
        assert_eq!(
            world.advance().work,
            Work::default(),
            "nothing changes by itself"
        );
        copy.clone_from(world.land_skin().mesh());
        world.wake();
        let (mut most, mut total, mut busiest) = (0, 0, 0.0_f32);
        for tick in 0..60 * 30 {
            let frame = world.advance();
            most = most.max(frame.work.points);
            total += frame.work.points;
            busiest = busiest.max(frame.seconds);
            for change in &frame.changes {
                if let Change::Land(patch) = change {
                    copy.apply(patch);
                }
            }
            if tick % 120 == 0 {
                let left = world.land_graph().node_count();
                println!(
                    "{:4.1} s: {left} nodes, {:?}, {:.2} ms",
                    tick as f32 / 30.0,
                    frame.work,
                    frame.seconds * 1e3
                );
            }
        }
        println!("{points} points; {total} updates, at most {most} a tick; {busiest} s at worst");
        assert_eq!(copy.indices, world.land_skin().mesh().indices);
        assert_eq!(
            world.land_graph().node_count(),
            33,
            "only the clock is left"
        );
        world.go_back();
        assert_eq!(world.land_skin().mesh().indices, start.land.indices);
    }

    /// A thing stays where it was drawn when it is torn loose, though the ground
    /// under it has been raised or dug.
    #[test]
    fn what_is_torn_loose_does_not_jump() {
        let (mut world, start) = World::new().unwrap();
        let middle = |mesh: &Mesh| {
            let sum: Vec3 = mesh.vertices.iter().map(|v| Vec3::from(v.position)).sum();
            sum / mesh.vertices.len() as f32
        };
        // Rocks, as they are too low for it to matter much how the ground tilts.
        let rocks = start.placed.iter().zip(0..).filter(|(p, _)| p.shape == 1);
        let rocks: Vec<usize> = rocks.map(|(_, i)| i).step_by(25).collect();
        for (&i, by) in rocks.iter().zip([2.0, -2.0].into_iter().cycle()) {
            let corner = start.land.indices[start.placed[i].face * 3] as usize;
            world.apply_to_land("Heave", &[start.points[corner].into(), by.into()]);
        }
        for _ in 0..20 {
            world.advance();
        }
        let ground = Ground::new(start.land.clone());
        world.wake();
        let mut torn = 0;
        while torn < rocks.len() {
            let frame = world.advance();
            assert!(frame.tick < 60 * 30, "only {torn} came loose");
            let time = frame.tick as f32 / TICKS;
            let land = world.land_skin().mesh();
            for change in &frame.changes {
                let Change::Torn(i, mesh) = change else {
                    continue;
                };
                if !rocks.contains(i) {
                    continue;
                }
                torn += 1;
                // As Horizon::view draws it until then.
                let p = &start.placed[*i];
                let near = Vec3::splat(1.0 / 3.0);
                let at = ground.at(land, Place { face: p.face, near }, time);
                let bent = ground.bent(land, p.face, time);
                let turn = bent.turn * Mat3::from_rotation_y(p.yaw) * (bent.grown * p.size);
                let was = at + turn * middle(&start.shapes[p.shape]);
                let far = middle(mesh).distance(was);
                assert!(far < 0.3, "thing {i} jumps by {far}");
            }
        }
    }

    /// With the map known exactly, the paths can be checked against it.
    #[test]
    fn space_bends_as_the_formula_says() {
        let (mut world, start) = World::new().unwrap();
        world.wake();
        let begun = 0.0;
        for tick in 1..=400 {
            world.advance();
            let mesh = world.land_skin().mesh();
            // Between ticks, where nothing was worked out.
            let time = (tick as f32 + 0.5) / TICKS;
            for (from, vertex) in start.land.vertices.iter().zip(0..).step_by(37) {
                let x = Vec3::from(from.position);
                let far = vec2(x.x, x.z).length();
                let u = ((time - begun - far / 60.0) / 9.0).clamp(0.0, 1.0);
                let b = 0.0125 * u * u * (3.0 - 2.0 * u);
                let d = 1.0 + 2.0 * b * x.y + b * b * x.length_squared();
                let truth = (x + Vec3::Y * b * x.length_squared()) / d;
                let at = mesh.motion[vertex].at(mesh.vertices[vertex].position.into(), time);
                assert!(
                    at.distance(truth) < 0.05,
                    "tick {tick}: {at} is not {truth}"
                );
            }
        }
    }
}
