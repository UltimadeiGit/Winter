//! What the world looks like, worked out from nothing but the graph.

use std::{collections::HashMap, f32::consts::TAU};

use glam::{Mat4, Quat, Vec3, vec3};
use winter::{
    graph::{Graph, NodeId},
    render::{Instance, Lamp, Mesh, MeshId, Scene},
};

use crate::{
    land::{Land, mix, paint},
    web::{Place, Web},
    world::{Names, World, number},
};

/// Objects with a number of their own. Plants come after these.
pub const GROUND: u32 = 1;
pub const SEA: u32 = 2;
pub const MOTES: u32 = 3;
pub const PLAYER: u32 = 4;
pub const FOLDS: u32 = 5;
const THINGS: u32 = 6;
pub const PLANTS: u32 = 64;

const SKIES: [Vec3; 4] = [
    vec3(0.60, 0.82, 0.80),
    vec3(0.95, 0.78, 0.48),
    vec3(0.82, 0.48, 0.32),
    vec3(0.42, 0.50, 0.70),
];
const STEMS: [Vec3; 4] = [
    vec3(0.20, 0.42, 0.22),
    vec3(0.36, 0.42, 0.14),
    vec3(0.34, 0.18, 0.09),
    vec3(0.20, 0.22, 0.28),
];
const BULBS: [Vec3; 4] = [
    vec3(0.98, 0.58, 0.72),
    vec3(1.0, 0.72, 0.30),
    vec3(0.86, 0.34, 0.16),
    vec3(0.60, 0.80, 1.0),
];
pub const LAMP: Vec3 = vec3(1.0, 0.80, 0.46);
pub const SEED: Vec3 = vec3(0.98, 0.90, 0.55);

/// The shapes everything is made of. A scene gives them the same numbers every
/// time, so what one scene shows can be moved to another.
#[derive(Clone, Copy)]
pub struct Shapes {
    pub ground: MeshId,
    pub ball: MeshId,
    pub rod: MeshId,
    pub leaf: MeshId,
    pub clod: MeshId,
    pub disc: MeshId,
    pub ring: MeshId,
    pub body: MeshId,
    pub sea: MeshId,
}

impl Shapes {
    pub fn new(scene: &mut Scene) -> Self {
        let circle = |k: usize, of: usize| {
            let (sin, cos) = (k as f32 / of as f32 * TAU).sin_cos();
            vec3(cos, sin, 0.0)
        };
        let white = [255, 255, 255, 0];

        // Both sides of a circle that faces along z.
        let mut disc = Mesh::default();
        let mut around: Vec<Vec3> = (0..40).map(|k| circle(k, 40)).collect();
        disc.face(&around, white);
        around.reverse();
        disc.face(&around, white);

        let mut ring = Mesh::default();
        for k in 0..40 {
            for j in 0..6 {
                let at = |k: usize, j: usize| {
                    let (out, along) = (circle(k, 40), circle(j, 6));
                    out * (1.05 + along.x * 0.055) + Vec3::Z * along.y * 0.055
                };
                ring.face(
                    &[at(k, j), at(k + 1, j), at(k + 1, j + 1), at(k, j + 1)],
                    white,
                );
            }
        }

        // What a plant takes with it when it leaves the ground.
        let mut clod = Mesh::default();
        let edge = |k: usize, radius: f32, y: f32| {
            let angle = (k % 8) as f32 / 8.0 * TAU;
            let uneven = 1.0 + (k as f32 * 2.4).sin() * 0.1;
            vec3(
                angle.cos() * radius * uneven,
                y,
                angle.sin() * radius * uneven,
            )
        };
        let (grass, earth) = (white, paint(vec3(0.85, 0.62, 0.45), 0.12));
        let top: Vec<Vec3> = (0..8).rev().map(|k| edge(k, 1.15, 0.0)).collect();
        clod.face(&top, grass);
        for k in 0..8 {
            let (upper, lower) = (|k| edge(k, 1.15, 0.0), |k| edge(k, 0.75, -0.5));
            clod.face(&[upper(k), upper(k + 1), lower(k + 1), lower(k)], earth);
            clod.face(&[lower(k), lower(k + 1), vec3(0.1, -1.3, 0.05)], earth);
        }

        let mut leaf = Mesh::default();
        let (tip, tail) = (vec3(0.0, 1.0, 0.0), Vec3::ZERO);
        let (left, right) = (vec3(-0.3, 0.5, 0.06), vec3(0.3, 0.5, 0.06));
        for face in [
            [tail, right, tip],
            [tail, tip, left],
            [tail, tip, right],
            [tail, left, tip],
        ] {
            leaf.face(&face, white);
        }

        let mut sea = Mesh::default();
        let far: Vec<Vec3> = (0..48)
            .rev()
            .map(|k| circle(k, 48))
            .map(|p| vec3(p.x, 0.0, p.y))
            .collect();
        sea.face(&far, white);

        Self {
            ground: scene.add_mesh(Mesh::default()),
            ball: scene.add_mesh(Mesh::sphere(14)),
            rod: scene.add_mesh(Mesh::cylinder(8)),
            leaf: scene.add_mesh(leaf),
            clod: scene.add_mesh(clod),
            disc: scene.add_mesh(disc),
            ring: scene.add_mesh(ring),
            body: scene.add_mesh(Mesh::capsule(0.3, 1.5, 20)),
            sea: scene.add_mesh(sea),
        }
    }
}

fn fixed(at: Vec3) -> Place {
    Place { at, floats: None }
}

/// Something that can be picked up.
#[derive(Clone, Copy, Debug)]
pub struct Thing {
    pub node: NodeId,
    pub at: Vec3,
}

/// A plant that has left the ground.
#[derive(Clone, Copy, Debug)]
pub struct Floating {
    pub plant: NodeId,
    /// The middle of the top of its clod.
    pub top: Vec3,
    pub object: u32,
}

/// Two places that are one, and how open the way between them is. Both ends face
/// the same way, so going through changes where you are and nothing else.
#[derive(Clone, Copy, Debug)]
pub struct Fold {
    pub ends: [Vec3; 2],
    pub facing: Vec3,
    pub size: f32,
}

impl Fold {
    /// Half the width and half the height.
    pub fn reach(&self) -> (f32, f32) {
        (1.25 * self.size, 1.6 * self.size)
    }

    /// Whether going from one point to another passes through an end.
    pub fn crosses(&self, end: usize, from: Vec3, to: Vec3) -> bool {
        let (a, b) = (from - self.ends[end], to - self.ends[end]);
        let (p, q) = (a.dot(self.facing), b.dot(self.facing));
        if (p < 0.0) == (q < 0.0) {
            return false;
        }
        let at = a.lerp(b, p / (p - q));
        let (wide, high) = self.reach();
        let across = at.dot(self.facing.cross(Vec3::Y)) / wide;
        across * across + (at.y / high).powi(2) < 1.0
    }

    /// From one end to the other.
    pub fn shift(&self, end: usize) -> Vec3 {
        self.ends[1 - end] - self.ends[end]
    }
}

pub struct Look {
    pub year: f32,
    pub land: Land,
    pub ground: Mesh,
    pub instances: Vec<Instance>,
    /// The part of `instances` that belongs to each floating plant.
    pub floating: Vec<(Floating, std::ops::Range<usize>)>,
    pub lights: Vec<Lamp>,
    pub lamps: Vec<Thing>,
    pub seeds: Vec<Thing>,
    /// Bulbs worth picking: the ripest of each plant, but where the plant stands.
    pub ripe: Vec<Thing>,
    /// Plots that hold a plant of any kind, as nothing else can be planted there.
    pub planted: Vec<NodeId>,
    pub folds: Vec<Fold>,
    pub sea: Option<f32>,
    pub carried_lamp: bool,
    pub carried_seeds: usize,
    /// Where each node is, except the player's and what they carry.
    pub places: HashMap<NodeId, Place>,
    /// The graph itself, if asked for.
    pub web: Option<Web>,
}

impl Look {
    pub fn new(world: &World, shapes: &Shapes, with_web: bool) -> Self {
        let (graph, names) = (&world.graph, &*world.names);
        let land = Land::new(graph, names);
        let mut look = Self {
            year: world.year() as f32,
            ground: Land::mesh(&land.cells),
            instances: Vec::new(),
            floating: Vec::new(),
            lights: Vec::new(),
            lamps: Vec::new(),
            seeds: Vec::new(),
            ripe: Vec::new(),
            planted: Vec::new(),
            folds: Vec::new(),
            sea: (world.global("mirror") > 1.0).then(|| world.sea() as f32),
            carried_lamp: false,
            carried_seeds: 0,
            places: HashMap::new(),
            web: None,
            land,
        };
        for cell in &look.land.cells {
            look.places.insert(cell.plot, fixed(cell.middle));
        }
        look.instances
            .push(Instance::new(shapes.ground, Mat4::IDENTITY, GROUND));
        for plant in graph.nodes_of(names.plant) {
            look.plant(graph, names, shapes, plant);
        }
        for edge in graph.edges_of(names.on) {
            let (node, plot) = (graph.source(edge), graph.target(edge));
            let at = look.land.cell(plot).middle;
            if graph.node_class(node) == names.lamp {
                look.lamps.push(Thing { node, at });
                let light = at + Vec3::Y * 1.75;
                look.places.insert(node, fixed(light));
                look.lights.push(Lamp {
                    position: light,
                    reach: 6.5,
                });
                look.lamp(shapes, light, Some(at));
            } else {
                look.seeds.push(Thing { node, at });
                look.places.insert(node, fixed(at + Vec3::Y * 0.35));
                look.instances.push(Instance {
                    color: SEED,
                    glow: 0.6,
                    ..Instance::new(
                        shapes.ball,
                        Mat4::from_translation(at + Vec3::Y * 0.1)
                            * Mat4::from_scale(vec3(0.13, 0.2, 0.13)),
                        THINGS,
                    )
                });
            }
        }
        for edge in graph.edges_of(names.carries) {
            if graph.node_class(graph.target(edge)) == names.lamp {
                look.carried_lamp = true;
            } else {
                look.carried_seeds += 1;
            }
        }
        for edge in graph.edges_of(names.fold) {
            let size = number(graph.edge_value(edge, names.size)) as f32;
            let ends = [graph.source(edge), graph.target(edge)].map(|p| look.land.cell(p).middle);
            let facing = (ends[1] - ends[0]).with_y(0.0).normalize_or(Vec3::Z);
            // Beside the lamps that made it, not on top of them.
            let aside = facing.cross(Vec3::Y) * 1.9 + Vec3::Y * 1.65;
            look.folds.push(Fold {
                ends: ends.map(|end| end + aside),
                facing,
                size: size.clamp(0.0, 1.0),
            });
        }
        if let Some(plot) = world.sundial {
            look.sundial(shapes, plot);
        }
        if with_web {
            look.web = Some(Web::new(world, &look));
        }
        look
    }

    /// The colour of the sky over a place, and which way its light goes.
    pub fn sky(&self, at: Vec3) -> (Vec3, Vec3) {
        let seasons = self.seasons(at);
        // The sun goes around once a year, and is lowest in winter.
        let angle = self.year * TAU;
        let high = 0.75 + 0.55 * (angle - 0.375 * TAU).cos();
        let light = -vec3(angle.cos() * 0.8, high, angle.sin() * 0.8).normalize();
        (mix(seasons, SKIES), light)
    }

    pub fn seasons(&self, at: Vec3) -> [f32; 4] {
        let cells = || self.land.cells.iter();
        self.land
            .nearest(at)
            .or_else(|| {
                let far = |c: &crate::land::Cell| (c.middle - at).with_y(0.0).length_squared();
                cells().min_by(|a, b| far(a).total_cmp(&far(b)))
            })
            .map_or([1.0, 0.0, 0.0, 0.0], |cell| cell.seasons)
    }

    pub fn lamp(&mut self, shapes: &Shapes, light: Vec3, foot: Option<Vec3>) {
        if let Some(foot) = foot {
            self.instances.push(Instance {
                color: Vec3::splat(0.12),
                ..Instance::new(
                    shapes.rod,
                    Mat4::from_translation(foot)
                        * Mat4::from_scale(vec3(0.05, light.y - foot.y, 0.05)),
                    THINGS + 1,
                )
            });
        }
        self.instances.push(Instance {
            color: LAMP,
            glow: 1.0,
            ..Instance::new(
                shapes.ball,
                Mat4::from_translation(light) * Mat4::from_scale(Vec3::splat(0.24)),
                THINGS + 2,
            )
        });
    }

    /// Four stones for the seasons, and a hand that points at the time of year.
    fn sundial(&mut self, shapes: &Shapes, plot: NodeId) {
        let at = self.land.cell(plot).middle;
        let way = |year: f32| Quat::from_rotation_y(-year * TAU) * Vec3::X;
        for (i, color) in BULBS.into_iter().enumerate() {
            let place = at + way(0.125 + i as f32 * 0.25) * 0.75;
            self.instances.push(Instance {
                color,
                glow: 0.5,
                ..Instance::new(
                    shapes.ball,
                    Mat4::from_translation(place) * Mat4::from_scale(Vec3::splat(0.14)),
                    THINGS + 3,
                )
            });
        }
        let hand = (way(self.year) + Vec3::Y * 0.9).normalize();
        self.instances.push(Instance {
            color: Vec3::splat(0.9),
            ..Instance::new(
                shapes.rod,
                Mat4::from_translation(at)
                    * Mat4::from_quat(Quat::from_rotation_arc(Vec3::Y, hand))
                    * Mat4::from_scale(vec3(0.045, 1.1, 0.045)),
                THINGS + 4,
            )
        });
    }

    fn plant(&mut self, graph: &Graph, names: &Names, shapes: &Shapes, plant: NodeId) {
        let of = |node, name| names.of(graph, node, name) as f32;
        let holds = graph
            .outgoing(plant)
            .find(|&e| [names.rooted, names.tether].contains(&graph.edge_class(e)))
            .expect("every plant is held by a plot");
        let cell = self.land.cell(graph.target(holds));
        let (middle, seasons, color) = (cell.middle, cell.seasons, cell.color);
        let floats = graph.edge_class(holds) == names.tether;
        let top = middle + Vec3::Y * if floats { of(plant, "height") } else { 0.0 };
        // Told apart by number, so that each has an outline of its own.
        let object = PLANTS + self.planted.len() as u32;
        self.planted.push(graph.target(holds));

        // Its number once it is added below.
        let floating = floats.then_some(self.floating.len());
        let place = |at| Place {
            at,
            floats: floating,
        };
        self.places.insert(plant, place(top + Vec3::Y * 0.3));
        let start = self.instances.len();
        let (stem, bulb) = (mix(seasons, STEMS), mix(seasons, BULBS));
        if floats {
            self.instances.push(Instance {
                color,
                ..Instance::new(shapes.clod, Mat4::from_translation(top), object)
            });
            // What it is still held by.
            let long = (top.y - middle.y - 1.2).max(0.01);
            self.instances.push(Instance {
                color: stem,
                ..Instance::new(
                    shapes.rod,
                    Mat4::from_translation(top - Vec3::Y * (1.2 + long))
                        * Mat4::from_scale(vec3(0.018, long, 0.018)),
                    object,
                )
            });
        }
        let parts: Vec<NodeId> = graph
            .incoming(plant)
            .filter(|&e| graph.edge_class(e) == names.of)
            .map(|e| graph.source(e))
            .collect();
        let bears = |e: &_| graph.edge_class(*e) == names.bears;
        let base = Mat4::from_translation(top) * Mat4::from_rotation_y(of(plant, "turn"));
        let mut ripest = (0.0, plant);
        let mut left: Vec<(NodeId, Mat4)> = parts
            .iter()
            .filter(|&&p| !graph.incoming(p).any(|e| bears(&e)))
            .map(|&p| (p, base))
            .collect();
        while let Some((part, frame)) = left.pop() {
            let class = graph.node_class(part);
            let (size, depth) = (of(part, "size"), of(part, "depth"));
            let frame = frame
                * Mat4::from_rotation_y(of(part, "turn"))
                * Mat4::from_rotation_x(of(part, "lean"));
            let mut add = |mesh, transform, color, glow| {
                self.instances.push(Instance {
                    color,
                    glow,
                    ..Instance::new(mesh, transform, object)
                });
            };
            if class == names.bulb {
                let swell = of(part, "swell");
                if swell > ripest.0 {
                    ripest = (swell, part);
                }
                let radius = 0.1 + swell.max(0.0) * 0.3;
                let middle = frame.transform_point3(Vec3::Y * radius);
                self.places.insert(part, place(middle));
                add(
                    shapes.ball,
                    frame
                        * Mat4::from_translation(Vec3::Y * radius)
                        * Mat4::from_scale(Vec3::splat(radius)),
                    bulb,
                    0.35 + swell.clamp(0.0, 1.0) * 0.4,
                );
                continue;
            }
            let length = (0.95 - depth * 0.07) * size.max(0.02);
            let radius = (0.10 - depth * 0.012) * (0.4 + size * 0.6);
            add(
                shapes.rod,
                frame * Mat4::from_scale(vec3(radius, length, radius)),
                stem,
                0.0,
            );
            if class == names.tip {
                for side in [0.0, 2.1, 4.2] {
                    add(
                        shapes.leaf,
                        frame
                            * Mat4::from_translation(Vec3::Y * length * 0.9)
                            * Mat4::from_rotation_y(side)
                            * Mat4::from_rotation_x(0.7)
                            * Mat4::from_scale(Vec3::splat(0.55 * size.max(0.1))),
                        stem * 1.7,
                        0.0,
                    );
                }
            }
            let end = frame * Mat4::from_translation(Vec3::Y * length);
            self.places.insert(part, place(end.w_axis.truncate()));
            let next = graph.outgoing(part).filter(bears);
            left.extend(next.map(|e| (graph.target(e), end)));
        }
        if ripest.0 > 0.5 {
            self.ripe.push(Thing {
                node: ripest.1,
                at: top,
            });
        }
        if floats {
            let floating = Floating { plant, top, object };
            self.floating.push((floating, start..self.instances.len()));
        }
    }

    /// How far each floating plant has risen since an earlier look.
    pub fn risen(&self, since: &Self) -> Vec<f32> {
        let before: HashMap<_, _> = since
            .floating
            .iter()
            .map(|(f, _)| (f.plant, f.top.y))
            .collect();
        self.floating
            .iter()
            .map(|(f, _)| f.top.y - before.get(&f.plant).copied().unwrap_or(f.top.y))
            .collect()
    }
}
