//! Turns the graph into glass and lead to draw. Each side of a chip is one
//! triangle of glass, to the middle of the chip, and each side between panes is a
//! strip of lead. After a change, only what it touched is made again.

use std::collections::BTreeSet;

use glam::{Vec2, Vec3, vec2, vec3};
use winter::{
    graph::{Graph, NodeId},
    render::{Mesh, Patch, Vertex},
};

use crate::{
    picture::{CLEAR, Shape, hash},
    world::{Names, PaneKind, Reader, SideKind, World},
};

/// What one side takes up in each mesh.
const GLASS: usize = 6;
const LEAD: usize = 9 + 2 * 8;
const LEAD_INDICES: usize = 24 + 2 * 21;
const NOWHERE: u32 = u32::MAX;

/// Linear RGB of each colour, in several tints.
pub const HUES: [[Vec3; 5]; 7] = [
    [
        vec3(0.95, 0.93, 0.80),
        vec3(0.86, 0.93, 0.90),
        vec3(1.0, 0.90, 0.72),
        vec3(0.80, 0.90, 0.95),
        vec3(0.95, 0.86, 0.78),
    ],
    [
        vec3(0.78, 0.008, 0.02),
        vec3(0.58, 0.003, 0.03),
        vec3(0.92, 0.03, 0.02),
        vec3(0.68, 0.004, 0.05),
        vec3(0.85, 0.02, 0.06),
    ],
    [
        vec3(1.0, 0.60, 0.02),
        vec3(1.0, 0.72, 0.10),
        vec3(0.92, 0.50, 0.01),
        vec3(1.0, 0.66, 0.05),
        vec3(1.0, 0.78, 0.22),
    ],
    [
        vec3(1.0, 0.20, 0.006),
        vec3(0.92, 0.14, 0.004),
        vec3(1.0, 0.27, 0.01),
        vec3(0.85, 0.16, 0.01),
        vec3(1.0, 0.23, 0.03),
    ],
    [
        vec3(0.008, 0.07, 0.72),
        vec3(0.004, 0.035, 0.45),
        vec3(0.01, 0.16, 0.85),
        vec3(0.006, 0.09, 0.60),
        vec3(0.02, 0.24, 0.80),
    ],
    [
        vec3(0.30, 0.012, 0.60),
        vec3(0.20, 0.008, 0.42),
        vec3(0.42, 0.02, 0.62),
        vec3(0.26, 0.02, 0.72),
        vec3(0.38, 0.03, 0.50),
    ],
    [
        vec3(0.008, 0.36, 0.06),
        vec3(0.004, 0.22, 0.05),
        vec3(0.05, 0.48, 0.05),
        vec3(0.01, 0.40, 0.14),
        vec3(0.10, 0.50, 0.03),
    ],
];

/// Finished shapes have colours of their own.
fn finished(name: &str) -> Option<[Vec3; 5]> {
    Some(match name {
        "WHALE" => [
            vec3(0.02, 0.22, 0.85),
            vec3(0.02, 0.50, 0.80),
            vec3(0.25, 0.72, 0.85),
            vec3(0.01, 0.10, 0.65),
            vec3(0.55, 0.85, 0.90),
        ],
        "WEED" => [
            vec3(0.03, 0.50, 0.08),
            vec3(0.25, 0.70, 0.05),
            vec3(0.01, 0.35, 0.15),
            vec3(0.50, 0.75, 0.10),
            vec3(0.02, 0.45, 0.25),
        ],
        "CORAL" => [
            vec3(0.95, 0.04, 0.03),
            vec3(1.0, 0.25, 0.15),
            vec3(0.75, 0.01, 0.06),
            vec3(1.0, 0.40, 0.30),
            vec3(0.90, 0.02, 0.12),
        ],
        "TREE" => [
            vec3(0.02, 0.45, 0.05),
            vec3(0.35, 0.65, 0.03),
            vec3(0.01, 0.28, 0.06),
            vec3(0.65, 0.75, 0.08),
            vec3(0.05, 0.55, 0.10),
        ],
        "HOUSE" => [
            vec3(0.80, 0.03, 0.02),
            vec3(0.95, 0.12, 0.05),
            vec3(1.0, 0.62, 0.15),
            vec3(0.60, 0.01, 0.03),
            vec3(0.90, 0.05, 0.03),
        ],
        "BOAT" => [
            vec3(1.0, 0.24, 0.01),
            vec3(1.0, 0.50, 0.08),
            vec3(0.80, 0.12, 0.01),
            vec3(1.0, 0.75, 0.35),
            vec3(0.95, 0.32, 0.02),
        ],
        "COMET" => [
            vec3(1.0, 0.30, 0.01),
            vec3(1.0, 0.60, 0.05),
            vec3(1.0, 0.85, 0.40),
            vec3(1.0, 0.18, 0.01),
            vec3(1.0, 0.72, 0.15),
        ],
        "CLOUD" => [
            vec3(0.45, 0.10, 0.70),
            vec3(0.75, 0.35, 0.80),
            vec3(0.30, 0.04, 0.60),
            vec3(0.90, 0.55, 0.80),
            vec3(0.55, 0.18, 0.78),
        ],
        "MOON" => [
            vec3(1.0, 0.97, 0.82),
            vec3(0.85, 0.95, 1.0),
            vec3(1.0, 0.90, 0.62),
            vec3(0.95, 1.0, 0.95),
            vec3(0.75, 0.88, 0.98),
        ],
        _ => return None,
    })
}

/// The colour of a pane, and how much light it lets through.
fn color(read: Reader, shapes: &[Shape], pane: NodeId) -> (Vec3, f32) {
    let tint = read.tint(pane).rem_euclid(5) as usize;
    let of = |hue: i32| HUES[hue.clamp(0, 6) as usize][tint];
    let shape = read.shape(pane).map(|s| &shapes[s]);
    if read.sparks(pane) {
        return (of(read.hue(pane)).lerp(vec3(1.0, 0.9, 0.7), 0.6), 1.0);
    }
    match read.pane_kind(pane) {
        PaneKind::Shut => (of(read.hue(pane)), 0.05),
        PaneKind::Loose => (of(read.hue(pane)), 0.62),
        PaneKind::Gap => (HUES[CLEAR as usize][tint], 1.0),
        PaneKind::Murk => (of(read.hue(pane)) * 0.35 + vec3(0.03, 0.02, 0.09), 0.04),
        PaneKind::Lit => {
            let own = shape.and_then(|s| finished(s.name));
            (own.map_or_else(|| of(read.hue(pane)), |o| o[tint]), 0.9)
        }
        PaneKind::Dark => {
            // What it waits for shows faintly, and clearly in one chip.
            let wants = shape.map_or(CLEAR, |s| s.wants);
            let own = of(if wants > 6 { CLEAR } else { wants });
            if read.jewel(pane) {
                (own, 0.85)
            } else {
                let own = own * if wants > 6 { 0.15 } else { 0.6 };
                (own + vec3(0.02, 0.03, 0.10), 0.035)
            }
        }
    }
}

/// Which place in the meshes each side has.
#[derive(Default)]
struct Places {
    of: Vec<u32>,
    free: Vec<u32>,
    count: u32,
}

impl Places {
    fn give(&mut self, node: u32) -> u32 {
        if self.of.len() <= node as usize {
            self.of.resize(node as usize + 1, NOWHERE);
        }
        if self.of[node as usize] == NOWHERE {
            self.of[node as usize] = self.free.pop().unwrap_or_else(|| {
                self.count += 1;
                self.count - 1
            });
        }
        self.of[node as usize]
    }

    fn take(&mut self, node: u32) -> Option<u32> {
        let place = self.of.get_mut(node as usize).filter(|p| **p != NOWHERE)?;
        self.free.push(*place);
        Some(std::mem::replace(place, NOWHERE))
    }
}

pub struct Glaze {
    seen: Graph,
    places: Places,
    glass: Mesh,
    lead: Mesh,
    /// How many sides the last update made again.
    pub remade: usize,
}

impl Glaze {
    /// Nothing yet: the first update makes all of it.
    pub fn new(world: &World) -> Self {
        let mesh = || Mesh {
            two_sided: true,
            ..Mesh::default()
        };
        Self {
            seen: Graph::new(world.graph.model().clone()),
            places: Places::default(),
            glass: mesh(),
            lead: mesh(),
            remade: 0,
        }
    }

    /// Catches up with the graph. Returns what changed of the glass and the lead.
    pub fn update(&mut self, world: &World) -> [Patch; 2] {
        let names: &Names = &world.names;
        let read = world.read();
        let changed = world.graph.changes_since(&self.seen);
        let mut sides: BTreeSet<u32> = BTreeSet::new();
        let mut gone = Vec::new();
        let around = |chip: NodeId, sides: &mut BTreeSet<u32>| {
            sides.extend(read.sides(chip).map(NodeId::place));
        };
        for &place in &changed.nodes {
            match world.graph.node_at(place) {
                Some(node) if read.is(node, names.side) => _ = sides.insert(place),
                now => {
                    gone.extend(self.places.take(place));
                    match now {
                        Some(node) if read.is(node, names.chip) => around(node, &mut sides),
                        Some(node) if read.is(node, names.pane) => {
                            read.chips_of(node).for_each(|c| around(c, &mut sides));
                        }
                        _ => {}
                    }
                }
            }
        }
        for &place in &changed.edges {
            for (version, now) in [(&self.seen, false), (&world.graph, true)] {
                let Some(edge) = version.edge_at(place) else {
                    continue;
                };
                let class = version.edge_class(edge);
                let from = version.source(edge);
                if class == names.end || class == names.rim {
                    let here = world.graph.node_at(from.place());
                    if here.is_some_and(|n| read.is(n, names.side)) {
                        sides.insert(from.place());
                    }
                } else if class == names.on {
                    let pane = world.graph.node_at(version.target(edge).place());
                    for pane in pane.into_iter().filter(|p| read.is(*p, names.pane)) {
                        read.chips_of(pane).for_each(|c| around(c, &mut sides));
                    }
                } else if class == names.within && now {
                    around(from, &mut sides);
                }
            }
        }
        let mut dirty: BTreeSet<u32> = gone.into_iter().collect();
        for &place in &dirty {
            self.blank(place as usize);
        }
        for &place in &sides {
            let side = world.graph.node_at(place).expect("checked above");
            let at = self.places.give(place);
            self.make(read, &world.shapes, side, at as usize);
            dirty.insert(at);
        }
        self.remade = sides.len();
        self.seen = world.graph.snapshot();
        let dirty: Vec<u32> = dirty.into_iter().collect();
        [
            patch(&self.glass, &dirty, GLASS, GLASS),
            patch(&self.lead, &dirty, LEAD, LEAD_INDICES),
        ]
    }

    fn blank(&mut self, at: usize) {
        self.glass.indices[at * GLASS..][..GLASS].fill(0);
        self.lead.indices[at * LEAD_INDICES..][..LEAD_INDICES].fill(0);
    }

    fn make(&mut self, read: Reader, shapes: &[Shape], side: NodeId, at: usize) {
        let none = Vertex::new(Vec3::ZERO, Vec3::Z);
        let grow = |mesh: &mut Mesh, vertices: usize, indices: usize| {
            if mesh.vertices.len() < vertices {
                mesh.vertices.resize(vertices, none);
                mesh.indices.resize(indices, 0);
            }
        };
        grow(&mut self.glass, (at + 1) * GLASS, (at + 1) * GLASS);
        grow(&mut self.lead, (at + 1) * LEAD, (at + 1) * LEAD_INDICES);
        self.blank(at);
        let Some(ends) = read.ends(side) else { return };
        let [a, b] = ends.map(|s| read.place(s));
        for (k, chip) in read.chips(side).take(2).enumerate() {
            let Some(pane) = read.pane(chip) else {
                continue;
            };
            let middle = read.middle(chip);
            let (rgb, light) = color(read, shapes, pane);
            // The finish reads two numbers out of the normal: how the glass was
            // rolled, and which chip it is.
            let seed = hash(vec2(pane.place() as f32 * 0.37, 1.7)) * 2.0 - 1.0;
            let own = hash(vec2(chip.place() as f32 * 0.61, 5.1)) * 2.0 - 1.0;
            let normal = vec3(own, seed, 1.0).normalize();
            let flip = (a - middle).perp_dot(b - middle) < 0.0;
            let [a, b] = if flip { [b, a] } else { [a, b] };
            let base = at * GLASS + k * 3;
            for (i, p) in [middle, a, b].into_iter().enumerate() {
                self.glass.vertices[base + i] = Vertex {
                    color: bytes(rgb, light),
                    ..Vertex::new(p.extend(0.0), normal)
                };
                self.glass.indices[base + i] = (base + i) as u32;
            }
        }
        let edge = read.chips(side).count() < 2;
        // Fine glass has fine lead.
        let sizes = read.chips(side).map(|c| read.size(c));
        let fine = sizes.fold(1.0, f32::min).sqrt().clamp(0.42, 1.0);
        let (wide, heat) = match read.side_kind(side) {
            SideKind::Weld => return,
            SideKind::Lead => (if edge { 0.2 } else { 0.088 * fine }, 0.0),
            SideKind::Hot(heat) => (0.088 * fine, heat as f32 / 36.0),
            SideKind::Bar => (0.24, 0.0),
            SideKind::Drip(left) => (0.09 * left as f32 / 14.0, 1.0),
        };
        self.strip(ends, [a, b], wide, heat.min(1.0), at);
    }

    /// Lead with a round top, never quite the same width, and a blob at each end.
    fn strip(&mut self, spots: [NodeId; 2], [a, b]: [Vec2; 2], wide: f32, heat: f32, at: usize) {
        let glow = vec3(1.0, 0.22, 0.015) * heat * heat + Vec3::splat(0.012);
        let tint = bytes(glow, 1.0);
        let across = (b - a).normalize_or(Vec2::X).perp();
        let uneven = |seed: f32| 0.78 + 0.5 * hash(vec2(seed * 0.73, 2.9));
        let ends = spots.map(|s| uneven(s.place() as f32));
        let high = wide * 0.75;
        let base = at * LEAD;
        let mut next = base;
        let mut put = |mesh: &mut Mesh, p: Vec2, z: f32, normal: Vec3| {
            mesh.vertices[next] = Vertex {
                color: tint,
                ..Vertex::new(p.extend(z), normal.normalize())
            };
            next += 1;
        };
        let middle = uneven(at as f32 * 1.9 + 4.0);
        for (t, width) in [(0.0, ends[0]), (0.5, middle), (1.0, ends[1])] {
            let p = a.lerp(b, t);
            for side in [-1.0, 0.0, 1.0f32] {
                let to = p + across * side * wide * width;
                let normal = (across * side).extend(1.0 - 0.8 * side.abs());
                put(&mut self.lead, to, high * (1.0 - side.abs()), normal);
            }
        }
        for (p, width) in [(a, ends[0]), (b, ends[1])] {
            put(&mut self.lead, p, high * 1.25, Vec3::Z);
            for k in 0..7 {
                let way = Vec2::from_angle(k as f32 / 7.0 * std::f32::consts::TAU);
                let r = wide * width * 1.28;
                put(&mut self.lead, p + way * r, 0.0, way.extend(0.25));
            }
        }
        let base = base as u32;
        let mut indices = Vec::with_capacity(LEAD_INDICES);
        for row in 0..2 {
            for column in 0..2 {
                let i = base + row * 3 + column;
                indices.extend([i, i + 3, i + 1, i + 1, i + 3, i + 4].map(|i: u32| i));
            }
        }
        for blob in 0..2 {
            let middle = base + 9 + blob * 8;
            for k in 0..7 {
                indices.extend([middle, middle + 1 + k, middle + 1 + (k + 1) % 7]);
            }
        }
        // Counter-clockwise, as seen from the front.
        for t in indices.as_chunks_mut::<3>().0 {
            let [p, q, r] = t.map(|i| Vec3::from(self.lead.vertices[i as usize].position));
            if (q - p).cross(r - p).z < 0.0 {
                t.swap(1, 2);
            }
        }
        self.lead.indices[at * LEAD_INDICES..][..LEAD_INDICES].copy_from_slice(&indices);
    }
}

fn bytes(rgb: Vec3, light: f32) -> [u8; 4] {
    rgb.extend(light)
        .to_array()
        .map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// The parts of a mesh that belong to some sides.
fn patch(mesh: &Mesh, places: &[u32], vertices: usize, indices: usize) -> Patch {
    let runs = || places.chunk_by(|a, b| b - a < 4);
    let span = |run: &[u32], size: usize| {
        let start = run[0] as usize * size;
        start..(run[run.len() - 1] as usize + 1) * size
    };
    Patch {
        vertices: runs()
            .map(|run| {
                let span = span(run, vertices);
                (span.start as u32, mesh.vertices[span].to_vec())
            })
            .collect(),
        indices: runs()
            .map(|run| {
                let span = span(run, indices);
                (span.start as u32, mesh.indices[span].to_vec())
            })
            .collect(),
        ..Patch::default()
    }
}
