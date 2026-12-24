//! Flying about in the glass, and drawing it.

use std::{f32::consts::TAU, sync::Arc};

use glam::{Mat4, Vec2, Vec3, vec2, vec3};
use winter::{
    app::{AxisSource, Bindings, Button, Game, KeyCode, MouseButton, PadButton, Tick},
    graph::{NodeId, Value},
    render::{Camera, Instance, Mesh, MeshId, Motion, Scene, Vertex},
};

use crate::{
    glaze::{Glaze, HUES},
    picture::{ANY, HEART_SHAPE, ROSE, arch, hash},
    world::{Failure, PaneKind, SideKind, World},
};

const SPEED: f32 = 7.5;
/// How close you get to lead that will not let you by.
const ROOM: f32 = 0.09;
const TICK: f32 = 1.0 / 30.0;
const START: Vec2 = vec2(0.6, 8.4);
/// The way sunlight travels, for each metre into the room. As in finish.wgsl.
const SUN: Vec3 = vec3(0.22, -0.75, 1.0);
const FALLS: usize = 5;
/// Black, as finish.wgsl colours stone, and looks for light by its colour.
const STONE: [u8; 4] = [0, 0, 0, 255];
const NAMES: [&str; 7] = [
    "CLEAR", "RED", "YELLOW", "ORANGE", "BLUE", "VIOLET", "GREEN",
];

/// The kinds of surface that finish.wgsl knows.
mod surface {
    pub const GLASS: u8 = 1;
    pub const LEAD: u8 = 2;
    pub const POOL: u8 = 3;
    pub const SHADE: u8 = 4;
    pub const WALL: u8 = 5;
    pub const FLOOR: u8 = 6;
    pub const BIRD: u8 = 7;
    pub const SHARD: u8 = 8;
    pub const COLUMN: u8 = 9;
}

struct Shapes {
    glass: MeshId,
    lead: MeshId,
    wall: MeshId,
    floor: MeshId,
    column: MeshId,
    ball: MeshId,
    /// Glass and lead of your body, then of one wing.
    body: [MeshId; 2],
    wing: [MeshId; 2],
    falls: [MeshId; FALLS],
}

/// Pieces of glass laid out by hand, and the lead around them.
fn pieces(all: &[&[(f32, f32)]]) -> [Mesh; 2] {
    let mut meshes = [Mesh::default(), Mesh::default()];
    for piece in all {
        let corners: Vec<Vec2> = piece.iter().map(|p| Vec2::from(*p)).collect();
        let middle = corners.iter().sum::<Vec2>() / corners.len() as f32;
        for (mesh, by, z) in [(0, -0.026, 0.02), (1, 0.12, 0.0)] {
            let moved = corners.iter().map(|p| {
                let out = *p - middle;
                (middle + out * (1.0 + by / out.length())).extend(z)
            });
            let shade = 170 + (hash(middle * 9.0) * 85.0) as u8;
            let color = if mesh == 0 {
                [shade, shade, shade, 255]
            } else {
                [255; 4]
            };
            meshes[mesh].face(&moved.collect::<Vec<_>>(), color);
        }
    }
    for mesh in &mut meshes {
        mesh.two_sided = true;
    }
    meshes
}

impl Shapes {
    fn new(scene: &mut Scene, glaze: [Mesh; 2]) -> Self {
        let [glass, lead] = glaze.map(|mesh| scene.add_mesh(mesh));
        // A wall with a hole for the window, wider towards the room.
        let edge = arch();
        let mut wall = Mesh {
            two_sided: true,
            ..Mesh::default()
        };
        let middle = vec2(0.0, 16.0);
        let grown = |p: Vec2, by: f32| p + (p - middle).normalize() * by;
        let far = |p: Vec2| {
            let way = p - middle;
            let to = (80.0 / way.x.abs()).min(60.0 / way.y.abs());
            middle + way * to
        };
        for (k, &a) in edge.iter().enumerate() {
            let b = edge[(k + 1) % edge.len()];
            let rings = [(-0.05, -0.3), (0.1, 0.7), (1.5, 1.6), (1.8, 1.6)];
            for pair in rings.windows(2) {
                let [(r, z), (s, y)] = [pair[0], pair[1]];
                let face = [
                    grown(a, r).extend(z),
                    grown(b, r).extend(z),
                    grown(b, s).extend(y),
                    grown(a, s).extend(y),
                ];
                wall.face(&face, STONE);
            }
            let face = [
                grown(a, 1.8).extend(1.6),
                grown(b, 1.8).extend(1.6),
                far(b).extend(1.6),
                far(a).extend(1.6),
            ];
            wall.face(&face, STONE);
        }
        let mut floor = Mesh::default();
        let far = [(-90.0, 90.0), (90.0, 90.0), (90.0, 0.0), (-90.0, 0.0)];
        floor.face(&far.map(|(x, z)| vec3(x, 0.0, z)), STONE);

        let body = pieces(&[
            &[(0.72, 0.0), (0.38, 0.17), (0.30, 0.0), (0.38, -0.17)],
            &[
                (0.34, 0.18),
                (0.10, 0.22),
                (-0.42, 0.05),
                (-0.42, 0.0),
                (0.27, 0.0),
            ],
            &[
                (0.34, -0.18),
                (0.27, 0.0),
                (-0.42, 0.0),
                (-0.42, -0.05),
                (0.10, -0.22),
            ],
            &[(-0.38, 0.05), (-0.85, 0.24), (-0.62, 0.01)],
            &[(-0.38, -0.05), (-0.62, -0.01), (-0.85, -0.24)],
        ]);
        let wing = pieces(&[
            &[(0.34, 0.24), (0.06, 0.26), (-0.10, 0.62), (0.26, 0.66)],
            &[(0.24, 0.70), (-0.10, 0.66), (-0.30, 0.95), (0.06, 1.02)],
            &[(0.02, 1.05), (-0.31, 0.99), (-0.75, 1.48)],
            &[(0.02, 0.26), (-0.24, 0.17), (-0.36, 0.55), (-0.13, 0.61)],
        ]);
        let mut add = |mesh| scene.add_mesh(mesh);
        Self {
            glass,
            lead,
            wall: add(wall),
            floor: add(floor),
            column: add(Mesh::cylinder(28)),
            ball: add(Mesh::sphere(10)),
            body: body.map(&mut add),
            wing: wing.map(&mut add),
            falls: std::array::from_fn(|_| add(Mesh::default())),
        }
    }
}

/// A drop of melted lead.
struct Drop {
    at: Vec3,
    speed: Vec3,
    left: f32,
}

pub struct Leadlight {
    world: World,
    glaze: Glaze,
    scene: Scene,
    shapes: Shapes,
    at: [Vec2; 2],
    speed: Vec2,
    facing: f32,
    /// The pane that lead keeps you out of.
    ahead: Option<NodeId>,
    seconds: f32,
    next: f32,
    beat: f32,
    /// How far back the camera is: 0 near you, 1 to see the whole window.
    back: f32,
    look: Vec2,
    day: f32,
    /// When the last piece went in.
    whole: Option<f32>,
    drops: Vec<Drop>,
    trail: Vec<(Vec2, f32)>,
    fallen: usize,
    /// The pane on its way down, when it lands, and how it will lie.
    landing: Option<(MeshId, f32, Mesh)>,
    news: String,
    news_until: f32,
    renewed: f32,
}

impl Leadlight {
    pub fn new() -> Result<Self, Failure> {
        let mut world = World::new(START)?;
        let chip = world.chip();
        let at = world.read().middle(chip);
        world.apply("Dye", &[world.you.into()]);
        let mut glaze = Glaze::new(&world);
        let mut scene = Scene::default();
        let blank = || Mesh {
            two_sided: true,
            ..Mesh::default()
        };
        let shapes = Shapes::new(&mut scene, [blank(), blank()]);
        for (mesh, patch) in [shapes.glass, shapes.lead]
            .into_iter()
            .zip(glaze.update(&world))
        {
            scene.patch_mesh(mesh, Arc::new(patch));
        }
        Ok(Self {
            world,
            glaze,
            scene,
            shapes,
            at: [at; 2],
            speed: Vec2::ZERO,
            facing: 0.7,
            ahead: None,
            seconds: 0.0,
            next: 0.0,
            beat: 0.0,
            back: 1.0,
            look: at,
            day: 0.0,
            whole: None,
            drops: Vec::new(),
            trail: Vec::new(),
            fallen: 0,
            landing: None,
            news: String::new(),
            news_until: 0.0,
            renewed: 0.0,
        })
    }

    fn say(&mut self, news: impl Into<String>, seconds: f32) {
        self.news = news.into();
        self.news_until = self.seconds + seconds;
    }

    /// The chip across a side, and whether lead or night keeps you out of it.
    fn across(&self, side: NodeId, from: NodeId) -> Option<(NodeId, bool)> {
        let read = self.world.read();
        let chip = read.chips(side).find(|c| *c != from)?;
        let pane = read.pane(chip)?;
        let kind = read.side_kind(side);
        let hue = read.hue(pane);
        let open = match read.pane_kind(pane) {
            PaneKind::Shut | PaneKind::Dark | PaneKind::Murk => false,
            PaneKind::Lit => true,
            PaneKind::Loose | PaneKind::Gap => {
                let soft = !matches!(kind, SideKind::Lead | SideKind::Bar);
                soft || hue == 0 || hue == self.world.hue()
            }
        };
        Some((chip, open))
    }

    /// Everything close by that keeps you out: its line, and the pane beyond.
    fn walls(&self, at: Vec2) -> Vec<([Vec2; 2], Option<NodeId>)> {
        let read = self.world.read();
        let mut chips = vec![self.world.chip()];
        let mut walls = Vec::new();
        let mut k = 0;
        while k < chips.len() {
            for side in read.sides(chips[k]) {
                let Some(ends) = read.ends(side) else {
                    continue;
                };
                let line = ends.map(|s| read.place(s));
                if closest(line, at).distance(at) > 1.3 {
                    continue;
                }
                match self.across(side, chips[k]) {
                    Some((chip, true)) => {
                        if !chips.contains(&chip) {
                            chips.push(chip);
                        }
                    }
                    Some((chip, false)) => walls.push((line, read.pane(chip))),
                    None => walls.push((line, None)),
                }
            }
            k += 1;
        }
        walls
    }

    /// The chip at a place, if you can get there from yours in a straight line.
    fn chip_at(&self, at: Vec2) -> Option<NodeId> {
        let read = self.world.read();
        let mut here = self.world.chip();
        for _ in 0..12 {
            let middle = read.middle(here);
            let out = read.sides(here).find(|side| {
                read.ends(*side).is_some_and(|ends| {
                    let [a, b] = ends.map(|s| read.place(s));
                    let side_of = |p: Vec2| (b - a).perp_dot(p - a);
                    let end_of = |p: Vec2| (at - middle).perp_dot(p - middle);
                    // Two sides can lie in one line, so it has to be between the ends.
                    side_of(at) * side_of(middle) < 0.0 && end_of(a) * end_of(b) <= 0.0
                })
            });
            let Some(side) = out else { return Some(here) };
            here = self.across(side, here).filter(|c| c.1)?.0;
        }
        None
    }

    fn fly(&mut self, tick: &Tick) {
        let push = tick.input.axis("move");
        let goal = push * SPEED;
        self.speed += (goal - self.speed) * (tick.seconds * 11.0).min(1.0);
        if push.length() > 0.15 {
            let turn = (push.to_angle() - self.facing + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0;
            self.facing += turn * (tick.seconds * 16.0).min(1.0);
        }
        self.beat += tick.seconds * (5.0 + self.speed.length() * 1.6);
        let from = self.at[1];
        let walls = self.walls(from);
        let goal = from + self.speed * tick.seconds;
        // You squeeze through where the glass is too narrow for you.
        let squeezed = [1.0, 0.5, 0.2, 0.0].map(|part| ROOM * part);
        let found = squeezed.iter().find_map(|room| {
            let mut at = goal;
            for _ in 0..8 {
                for (line, _) in &walls {
                    let near = closest(*line, at);
                    let gap = at.distance(near);
                    if gap < *room {
                        at += (at - near).normalize_or(from - near) * (room - gap);
                    }
                }
            }
            let free = walls
                .iter()
                .all(|(line, _)| closest(*line, at).distance(at) > room * 0.7);
            free.then(|| self.chip_at(at)).flatten().map(|c| (at, c))
        });
        let at = if let Some((at, chip)) = found {
            if chip != self.world.chip() {
                self.world
                    .apply("Enter", &[self.world.you.into(), chip.into()]);
            }
            at
        } else {
            self.speed = Vec2::ZERO;
            from.lerp(self.world.read().middle(self.world.chip()), 0.1)
        };
        self.at = [from, at];

        // What you are up against, in the direction you face.
        let way = Vec2::from_angle(self.facing);
        let probe = at + way * 0.45;
        let near = walls.iter().filter_map(|(line, pane)| {
            let gap = closest(*line, probe).distance(probe);
            let to = closest(*line, at) - at;
            (gap < 0.62 && to.dot(way) > 0.0).then_some((gap, (*pane)?))
        });
        self.ahead = near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|n| n.1);
        // The night gives way by itself to the colour it waits for.
        let touched = walls.iter().filter_map(|(line, pane)| {
            (closest(*line, at).distance(at) < ROOM + 0.2).then_some((*pane)?)
        });
        let touched: Vec<NodeId> = touched.collect();
        for pane in touched {
            if matches!(
                self.world.read().pane_kind(pane),
                PaneKind::Dark | PaneKind::Murk
            ) {
                self.bring(pane);
            }
        }
    }

    fn bring(&mut self, pane: NodeId) {
        let Some(shape) = self.world.read().shape(pane) else {
            return;
        };
        let (name, tier, wants) = {
            let s = &self.world.shapes[shape];
            (s.name, s.tier, s.wants)
        };
        if !self.world.is_open(tier) {
            return;
        }
        let murk = self.world.read().pane_kind(pane) == PaneKind::Murk;
        if !self.world.bring(pane, shape) {
            let hue = NAMES[self.world.hue() as usize];
            if self.world.is_beside(shape, self.world.hue()) {
                self.say("NO TWO PETALS SIDE BY SIDE CAN BE ALIKE.", 2.5);
            } else if !self.world.is_done(shape) && !murk {
                let wants = if wants == ANY {
                    "ANY COLOUR"
                } else {
                    NAMES[wants as usize]
                };
                self.say(format!("THE {name} WANTS {wants}. YOU ARE {hue}."), 2.5);
            }
            return;
        }
        if shape == HEART_SHAPE {
            self.whole = Some(self.seconds);
            self.say("", 0.0);
        } else if self.world.is_open(tier + 1) {
            let news = match tier {
                1 => "THE SEA IS LIT. THE IRON GIVES WAY: ON, UP INTO THE HILLS.",
                2 => "THE HILLS ARE LIT. ON, UP INTO THE SKY.",
                3 => {
                    "THE SKY IS LIT. PAINT THE ROSE AS YOU LIKE, BUT NO TWO PETALS SIDE BY SIDE ALIKE."
                }
                _ => "ONE PIECE OF THE WINDOW IS STILL MISSING. IT IS YOU.",
            };
            self.say(news, 7.0);
        } else {
            self.say(format!("LIGHT COMES THROUGH THE {name}."), 3.0);
        }
    }

    fn act(&mut self, tick: &Tick) {
        let you: Value = self.world.you.into();
        let chip = self.world.chip();
        let read = self.world.read();
        let Some(own) = read.pane(chip) else { return };
        let loose = |p| matches!(read.pane_kind(p), PaneKind::Loose | PaneKind::Gap);
        let mine = loose(own);
        if tick.input.pressed("melt")
            && let Some(pane) = self.ahead.filter(|p| loose(*p))
        {
            let other = read.hue(pane);
            let before = self.world.hue();
            let done = if mine {
                self.world
                    .apply("Melt", &[you.clone(), own.into(), pane.into()])
            } else {
                self.world.apply("Steep", &[you.clone(), pane.into()])
            };
            if done {
                self.say("", 0.0);
                let way = Vec2::from_angle(self.facing);
                for k in 0..9 {
                    let r = |n: f32| hash(vec2(self.seconds + k as f32, n)) - 0.5;
                    let to = self.at[1] + way * 0.35 + way.perp() * r(1.0) * 1.8;
                    self.drops.push(Drop {
                        at: to.extend(0.2),
                        speed: vec3(r(2.0) * 2.0, 1.0 + r(3.0), 1.5 + r(4.0) * 2.0),
                        left: 1.5,
                    });
                }
            } else {
                let [a, b] = [before, other].map(|h| NAMES[h as usize]);
                self.say(
                    format!("{a} AND {b} WOULD LET NO LIGHT THROUGH. BE SIMPLER FIRST."),
                    3.0,
                );
            }
        } else if tick.input.pressed("melt")
            && let Some(pane) = self.ahead.filter(|p| read.pane_kind(*p) == PaneKind::Murk)
        {
            self.world.apply("Free", &[pane.into()]);
        } else if tick.input.pressed("crack") {
            if mine {
                let way = Vec2::from_angle(self.facing);
                let line = [self.at[1].x, self.at[1].y, way.x, way.y];
                let mut on: Vec<Value> = vec![own.into()];
                on.extend(line.map(|n| Value::from(f64::from(n))));
                let mixed = matches!(self.world.hue(), 3 | 5 | 6);
                if self.world.apply("Strike", &on) && mixed {
                    self.say("STEP TO THE SIDE YOU WANT WHILE THE CRACK IS HOT.", 2.5);
                }
                self.world.apply("Dye", &[you]);
            } else {
                self.say("FINISHED GLASS WILL NOT CRACK.", 2.0);
            }
        } else if tick.input.pressed("fall") {
            if mine {
                self.let_fall(own);
            } else {
                self.say("FINISHED GLASS HOLDS.", 2.0);
            }
        }
    }

    /// Your pane drops out of the window onto the floor.
    fn let_fall(&mut self, pane: NodeId) {
        let read = self.world.read();
        let color = HUES[read.hue(pane) as usize][read.tint(pane).rem_euclid(5) as usize];
        let [r, g, b] = (color * 255.0)
            .to_array()
            .map(|x| x.clamp(0.0, 255.0) as u8);
        let mut mesh = Mesh {
            two_sided: true,
            ..Mesh::default()
        };
        let high = self.at[1].y;
        let lasts = (2.0 * high / 16.0).sqrt();
        for chip in read.chips_of(pane) {
            let middle = read.middle(chip);
            let n = |k: f32| hash(middle * 3.1 + k);
            // Each piece ends up flat on the floor, some way into the room.
            let lands = vec3(middle.x + n(1.0) * 3.0 - 1.5, 0.05, 1.5 + n(2.0) * 6.0);
            let turn = Mat4::from_rotation_y(n(3.0) * TAU) * Mat4::from_rotation_x(-TAU / 4.0);

            for side in read.sides(chip) {
                let Some(ends) = read.ends(side) else {
                    continue;
                };
                let base = mesh.vertices.len() as u32;
                let [a, b2] = ends.map(|s| read.place(s));
                for p in [middle, a, b2] {
                    let to = lands + turn.transform_vector3((p - middle).extend(0.0) * 0.9);
                    mesh.vertices.push(Vertex {
                        color: [r, g, b, 255],
                        ..Vertex::new(p.extend(0.1), Vec3::Z)
                    });
                    let drift = (to - p.extend(0.1)) * vec3(1.0, 0.0, 1.0) / lasts;
                    mesh.motion.push(Motion {
                        to: to.into(),
                        start: self.seconds,
                        leaves: (drift + Vec3::Y * 0.5).into(),
                        duration: lasts,
                        arrives: (drift - Vec3::Y * 16.0 * lasts).into(),
                        normal: [0.0, 1.0, 0.0],
                        ..Motion::default()
                    });
                }
                mesh.indices.extend([base, base + 1, base + 2]);
            }
        }
        if self
            .world
            .apply("Drop", &[self.world.you.into(), pane.into()])
        {
            let id = self.shapes.falls[self.fallen % FALLS];
            let mut landed = mesh.clone();
            for (vertex, motion) in landed.vertices.iter_mut().zip(landed.motion.drain(..)) {
                vertex.position = motion.to;
                vertex.normal = motion.normal;
            }
            self.scene.set_mesh(id, mesh);
            self.landing = Some((id, self.seconds + lasts, landed));
            self.fallen += 1;
            self.say(
                "NOW YOU ARE CLEAR. THE NEXT COLOUR YOU MELT INTO WILL BE YOURS.",
                4.0,
            );
        }
    }

    fn text(&self) -> Vec<String> {
        if let Some(when) = self.whole {
            let since = self.seconds - when;
            let [melts, cracks, falls] = self.world.counts();
            return if since < 5.0 {
                Vec::new()
            } else if since < 12.0 {
                vec!["THE WINDOW IS WHOLE. ITS HEART IS THE COLOUR YOU BROUGHT.".into()]
            } else {
                vec![
                    format!(
                        "YOU MELTED {melts} LEADS, CRACKED THE GLASS {cracks} TIMES AND LET {falls} PANES FALL."
                    ),
                    "OPTIONS OR R: BEGIN AGAIN, IN OTHER COLOURS.".into(),
                ]
            };
        }
        let hue = self.world.hue();
        let you = NAMES[hue as usize];
        let read = self.world.read();
        let first = if self.seconds < self.news_until && !self.news.is_empty() {
            self.news.clone()
        } else {
            self.goal()
        };
        // The pane ahead may have gone this very tick, melted or cracked away.
        let ahead = self.ahead.filter(|p| self.world.graph.has_node(*p));
        let ahead = ahead.map(|p| (read.pane_kind(p), read.hue(p)));
        let second = match ahead {
            Some((PaneKind::Loose | PaneKind::Gap, other)) if hue | other != 7 => {
                let (other, mix) = (NAMES[other as usize], NAMES[(hue | other) as usize]);
                format!("CROSS OR SPACE: MELT INTO THE {other}, AND BE {mix}.")
            }
            Some((PaneKind::Murk, _)) => "CROSS OR SPACE: BURN THE NIGHT OUT OF THIS PANE.".into(),
            Some((PaneKind::Shut, _)) => "THE IRON HOLDS UNTIL EVERY SHAPE BELOW IT IS LIT.".into(),
            _ if matches!(hue, 3 | 5 | 6) => {
                let low = if hue == 6 { 2 } else { 1 };
                let [a, b] = [low, hue - low].map(|h| NAMES[h as usize]);
                format!(
                    "YOU ARE {you}. SQUARE OR E: CRACK IT INTO {a} AND {b}.  TRIANGLE OR Q: LET IT FALL."
                )
            }
            Some((PaneKind::Loose, _)) => {
                format!("YOU ARE {you}. TRIANGLE OR Q: LET YOUR PANE FALL, AND BE CLEAR.")
            }
            _ => format!("YOU ARE {you}. YOU CAN GO WHERE THE GLASS IS {you}, OR FINISHED."),
        };
        vec![first, second]
    }

    /// What is still to be done here.
    fn goal(&self) -> String {
        let tier = (1..=5).rev().find(|t| self.world.is_open(*t)).unwrap_or(1);
        let left = self.world.shapes.iter().enumerate();
        let left: Vec<_> = left
            .filter(|(k, s)| s.tier == tier && !self.world.is_done(*k))
            .map(|(_, s)| s)
            .collect();
        match tier {
            4 => format!(
                "PAINT THE PETALS OF THE ROSE, NO TWO SIDE BY SIDE ALIKE. {} TO GO.",
                left.len()
            ),
            5 => "ONE PIECE OF THE WINDOW IS STILL MISSING. IT IS YOU.".into(),
            _ => {
                let wants = left
                    .iter()
                    .map(|s| format!("THE {} WANTS {}.", s.name, NAMES[s.wants as usize]));
                let wants: Vec<String> = wants.collect();
                let start = if self.world.counts() == [0; 3] && left.len() == 3 && tier == 1 {
                    "NIGHT GOT INTO THE GLASS. "
                } else {
                    ""
                };
                format!("{start}{}", wants.join(" "))
            }
        }
    }

    fn draw(&mut self, at: Vec2) {
        let s = &self.shapes;
        let made = |mesh, transform, object: u32, surface: u8| Instance {
            surface,
            glow: 1.0,
            shadow: false,
            ..Instance::new(mesh, transform, object)
        };
        // The same meshes again, laid out on the floor as the sun would.
        let slope = vec3(SUN.x, 0.0, SUN.z) / -SUN.y;
        let lying = |lift: f32| {
            Mat4::from_cols(
                Vec3::X.extend(0.0),
                slope.extend(0.0),
                (Vec3::Y * 0.001).extend(0.0),
                (Vec3::Y * lift).extend(1.0),
            )
        };
        let mut all = vec![
            Instance {
                glow: 0.0,
                ..made(s.glass, Mat4::IDENTITY, 1, surface::GLASS)
            },
            made(s.lead, Mat4::IDENTITY, 2, surface::LEAD),
            Instance {
                glow: 0.0,
                ..made(s.glass, lying(0.02), 3, surface::POOL)
            },
            made(s.lead, lying(0.03), 4, surface::SHADE),
            made(s.wall, Mat4::IDENTITY, 5, surface::WALL),
            made(s.floor, Mat4::IDENTITY, 6, surface::FLOOR),
        ];
        for (x, z) in [(-23.5, 13.0), (23.5, 13.0), (-25.0, 34.0), (25.0, 34.0)] {
            for (r, h) in [(2.1, 60.0), (2.9, 1.2), (2.5, 2.0)] {
                let size = Mat4::from_scale(vec3(r, h, r));
                let to = Mat4::from_translation(vec3(x, 0.0, z)) * size;
                all.push(Instance {
                    color: Vec3::ZERO,
                    ..made(s.column, to, 9, surface::COLUMN)
                });
            }
        }
        let hue = self.world.hue();
        let color = HUES[hue as usize][0];
        // You.
        let rest = self
            .whole
            .map_or(0.0, |w| ((self.seconds - w) / 2.0).clamp(0.0, 1.0));
        let upright = self.facing * (1.0 - rest) + TAU / 4.0 * rest;
        let size = 1.0 + rest * 0.25;
        let place = Mat4::from_translation(at.extend(0.16))
            * Mat4::from_rotation_z(upright)
            * Mat4::from_scale(Vec3::splat(size));
        let flap = 0.80 + 0.22 * self.beat.sin() * (1.0 - rest) + rest * 0.2;
        let wings = [1.0, -1.0].map(|side| {
            let sweep = Mat4::from_rotation_z(side * (1.0 - flap) * 0.5);
            place * sweep * Mat4::from_scale(vec3(1.0, side * flap, 1.0))
        });
        let parts = [(s.body, place), (s.wing, wings[0]), (s.wing, wings[1])];
        for ([glass, lead], to) in parts {
            all.push(Instance {
                color: color * 0.8 + 0.12,
                ..made(glass, to, 7, surface::BIRD)
            });
            all.push(Instance {
                color: Vec3::splat(0.012),
                ..made(lead, to, 8, surface::LEAD)
            });
        }
        // A light inside you, that no other glass has.
        for (along, r) in [(0.16, 0.075), (0.02, 0.05)] {
            let to = place
                * Mat4::from_translation(vec3(along, 0.0, 0.03))
                * Mat4::from_scale(vec3(r * 2.0, r, 0.02));
            all.push(made(s.ball, to, 7, surface::BIRD));
        }
        for (p, when) in &self.trail {
            let left = 1.0 - (self.seconds - when) / 0.6;
            let to = Mat4::from_translation(p.extend(0.1))
                * Mat4::from_rotation_z(when * 40.0)
                * Mat4::from_scale(Vec3::splat(0.075 * left.max(0.0)));
            all.push(Instance {
                color,
                ..made(s.ball, to, 7, surface::BIRD)
            });
        }
        for drop in &self.drops {
            let hot = (drop.left / 1.5).clamp(0.0, 1.0);
            let to = Mat4::from_translation(drop.at) * Mat4::from_scale(Vec3::splat(0.07));
            all.push(Instance {
                color: vec3(1.0, 0.35, 0.05) * hot * hot + 0.012,
                ..made(s.ball, to, 2, surface::LEAD)
            });
        }
        for mesh in s.falls {
            all.push(made(mesh, Mat4::IDENTITY, 10, surface::SHARD));
        }
        self.scene.instances = all;
    }
}

/// The place on a line that is closest to another.
fn closest([a, b]: [Vec2; 2], p: Vec2) -> Vec2 {
    let way = b - a;
    a + way * ((p - a).dot(way) / way.length_squared().max(1e-6)).clamp(0.0, 1.0)
}

impl Game for Leadlight {
    fn bindings(&self) -> Bindings {
        bindings()
    }

    fn tick(&mut self, tick: &Tick) {
        self.seconds += tick.seconds;
        if tick.input.pressed("again")
            && let Ok(new) = Self::new()
        {
            *self = new;
            return;
        }
        if self.whole.is_none() {
            self.fly(tick);
            if self.whole.is_none() {
                self.act(tick);
            }
        } else {
            self.at[0] = self.at[1];
            self.at[1] = self.at[1].lerp(ROSE, (tick.seconds * 2.5).min(1.0));
        }
        if self.seconds >= self.next {
            self.next += TICK;
            self.world.apply("Tick", &[]);
            if self.whole.is_none() {
                self.world.apply("Dye", &[self.world.you.into()]);
            }
            if self.speed.length() > 2.0 && self.whole.is_none() {
                self.trail.push((self.at[1], self.seconds));
            }
        }
        if self.seconds > self.renewed + 4.0 {
            self.renewed = self.seconds;
            for hue in [1, 2, 4] {
                self.world.apply("Renew", &[hue.into()]);
            }
        }
        if self.landing.as_ref().is_some_and(|l| self.seconds >= l.1)
            && let Some((id, _, mesh)) = self.landing.take()
        {
            self.scene.set_mesh(id, mesh);
        }
        let now = self.seconds;
        self.trail.retain(|t| now - t.1 < 0.6);
        for drop in &mut self.drops {
            drop.speed.y -= 14.0 * tick.seconds;
            drop.at += drop.speed * tick.seconds;
            drop.left -= tick.seconds;
        }
        self.drops.retain(|d| d.left > 0.0 && d.at.y > 0.0);

        let wide = tick.input.held("whole") || self.seconds < 1.6 || self.whole.is_some();
        let pace = if self.whole.is_some() { 0.7 } else { 2.6 };
        let goal = f32::from(u8::from(wide));
        self.back += (goal - self.back) * (tick.seconds * pace).min(1.0);
        let look = self.at[1] + self.speed * 0.22;
        self.look += (look - self.look) * (tick.seconds * 3.0).min(1.0);
        let all = self.world.shapes.len();
        let done = (0..all).filter(|k| self.world.is_done(*k)).count();
        let day = done as f32 / all as f32;
        self.day += (day - self.day) * (tick.seconds * 0.8).min(1.0);
    }

    fn view(&mut self, blend: f32) -> (&Scene, Camera) {
        let at = self.at[0].lerp(self.at[1], blend);
        let patches = self.glaze.update(&self.world);
        for (mesh, patch) in [self.shapes.glass, self.shapes.lead]
            .into_iter()
            .zip(patches)
        {
            if !patch.is_empty() {
                self.scene.patch_mesh(mesh, Arc::new(patch));
            }
        }
        self.draw(at);

        let look = self.look.clamp(vec2(-8.0, 6.5), vec2(8.0, 29.0));
        let near = (
            vec3(look.x * 0.72, look.y - 2.6, 20.5),
            vec3(look.x, look.y, 0.0),
        );
        // Slowly from side to side, once there is nothing left to do.
        let sway = self
            .whole
            .map_or(0.0, |w| ((self.seconds - w) * 0.12).sin() * 9.0);
        let far = (vec3(sway, 9.0, 58.0), vec3(sway * 0.1, 14.6, 0.0));
        let t = self.back * self.back * (3.0 - 2.0 * self.back);
        let mut camera = Camera::new(near.0.lerp(far.0, t), near.1.lerp(far.1, t));
        camera.fov = 42f32.to_radians();

        let ahead = (camera.target - camera.eye).normalize();
        let whole = self
            .whole
            .map_or(0.0, |w| ((self.seconds - w) / 5.0).clamp(0.0, 1.0));
        let color = HUES[self.world.hue() as usize][0];
        let text = self.text();
        let scene = &mut self.scene;
        scene.tune = [
            camera.eye.extend((camera.fov * 0.5).tan()),
            ahead.extend(self.day),
            [at.x, at.y, 5.0 - 5.0 * self.day, 6.0 + 21.0 * self.day].into(),
            color.extend(whole),
        ];
        scene.background = Vec3::ZERO;
        // From behind the window, so that only what glows shows a colour.
        scene.light = vec3(0.0, -0.3, 1.0);
        scene.time = self.seconds;
        scene.shadows = Some((Vec3::ZERO, 60.0));
        scene.text_color = vec3(1.0, 0.86, 0.55);
        scene.text_box = Vec3::splat(0.0).extend(0.62);
        scene.text = text;
        (&self.scene, camera)
    }
}

impl Leadlight {
    pub fn describe(&self) -> String {
        let done = self.world.shapes.iter().enumerate();
        let left: Vec<&str> = done
            .filter(|(k, _)| !self.world.is_done(*k))
            .map(|(_, s)| s.name)
            .collect();
        format!(
            "at {:.1}, {} after {:.0} s, whole {}, {} sides remade, still dark: {left:?}, {:?}",
            self.at[1],
            NAMES[self.world.hue() as usize],
            self.seconds,
            self.whole.is_some(),
            self.glaze.remade,
            self.world.counts(),
        )
    }
}

pub fn bindings() -> Bindings {
    let keys = AxisSource::Keys {
        up: KeyCode::KeyW,
        down: KeyCode::KeyS,
        left: KeyCode::KeyA,
        right: KeyCode::KeyD,
    };
    let (key, pad, mouse) = (Button::Key, Button::Pad, Button::Mouse);
    Bindings::default()
        .axis("move", &[keys, AxisSource::LeftStick])
        .action(
            "melt",
            &[
                key(KeyCode::Space),
                mouse(MouseButton::Left),
                pad(PadButton::South),
            ],
        )
        .action(
            "crack",
            &[
                key(KeyCode::KeyE),
                mouse(MouseButton::Right),
                pad(PadButton::West),
            ],
        )
        .action(
            "fall",
            &[
                key(KeyCode::KeyQ),
                mouse(MouseButton::Middle),
                pad(PadButton::North),
            ],
        )
        .action(
            "whole",
            &[
                key(KeyCode::Tab),
                pad(PadButton::LeftTrigger),
                pad(PadButton::LeftTrigger2),
            ],
        )
        .action("again", &[key(KeyCode::KeyR), pad(PadButton::Start)])
}

#[cfg(test)]
mod tests {
    use std::{
        collections::{BinaryHeap, HashMap},
        fmt::Write as _,
        path::Path,
    };

    use winter::app::{Config, Script, run_script};

    use super::*;

    #[test]
    fn everything_can_be_done_with_a_gamepad() {
        assert!(bindings().beyond_gamepads().is_empty());
    }

    fn play(game: &mut Leadlight, script: &str) {
        let script = Script::parse(script, &bindings()).unwrap();
        run_script(game, &script, Path::new("."), &Config::default()).unwrap();
    }

    #[test]
    fn the_window_can_be_finished() {
        let mut game = Leadlight::new().unwrap();
        play(&mut game, include_str!("../play.script"));
        assert!(game.whole.is_some(), "{}", game.describe());
        let read = game.world.read();
        let mut panes = game.world.graph.nodes_of(game.world.names.pane);
        assert!(panes.all(|p| read.pane_kind(p) == PaneKind::Lit));
    }

    /// Draws a picture after every tick, as a window may.
    struct Watched(Leadlight);

    impl Game for Watched {
        fn bindings(&self) -> Bindings {
            self.0.bindings()
        }

        fn tick(&mut self, tick: &Tick) {
            self.0.tick(tick);
            self.0.view(1.0);
        }

        fn view(&mut self, blend: f32) -> (&Scene, Camera) {
            self.0.view(blend)
        }
    }

    #[test]
    fn a_picture_can_be_drawn_after_any_tick() {
        let mut game = Watched(Leadlight::new().unwrap());
        let script = Script::parse(include_str!("../play.script"), &bindings()).unwrap();
        run_script(&mut game, &script, Path::new("."), &Config::default()).unwrap();
        assert!(game.0.whole.is_some(), "{}", game.0.describe());
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Step {
        Go(NodeId, NodeId),
        Melt(NodeId, NodeId),
        Crack(bool),
        Fall,
    }

    /// The first step of the cheapest way to give any shape what it wants, across none of the
    /// sides in `avoid`.
    fn plan(game: &Leadlight, avoid: &[NodeId]) -> Option<Step> {
        let read = game.world.read();
        let start = (game.world.chip(), game.world.hue());
        let mut best = HashMap::from([(start, 0)]);
        let mut heap = BinaryHeap::from([(0, 0usize)]);
        let mut seen = vec![(start, None)];
        while let Some((cost, at)) = heap.pop() {
            let ((chip, hue), first) = seen[at];
            if best[&(chip, hue)] < -cost {
                continue;
            }
            let pane = read.pane(chip)?;
            let mut add = |to: (NodeId, i32), step: Step, more: i32| {
                let total = -cost + more;
                if best.get(&to).is_none_or(|b| *b > total) {
                    best.insert(to, total);
                    seen.push((to, first.or(Some(step))));
                    heap.push((-total, seen.len() - 1));
                }
            };
            if at > 0 && read.pane_kind(pane) == PaneKind::Dark {
                return first;
            }
            if read.pane_kind(pane) == PaneKind::Loose && hue != 0 {
                add((chip, 0), Step::Fall, 14);
                if matches!(hue, 3 | 5 | 6) {
                    let low = if hue == 6 { 2 } else { 1 };
                    add((chip, low), Step::Crack(true), 9);
                    add((chip, hue - low), Step::Crack(false), 9);
                }
            }
            for side in read.sides(chip) {
                let Some(next) = read.chips(side).find(|c| *c != chip) else {
                    continue;
                };
                let [a, b] = read.ends(side).unwrap().map(|s| read.place(s));
                if a.distance(b) < 0.24 || avoid.contains(&side) {
                    continue;
                }
                let to = read.pane(next)?;
                let other = read.hue(to);
                match read.pane_kind(to) {
                    PaneKind::Shut => {}
                    PaneKind::Murk => add((next, hue), Step::Melt(side, next), 5),
                    PaneKind::Dark => {
                        let shape = read.shape(to)?;
                        let s = &game.world.shapes[shape];
                        let wants = (s.wants == hue || (s.wants == ANY && hue != 0))
                            && !game.world.is_beside(shape, hue);
                        if wants && !game.world.is_done(shape) && game.world.is_open(s.tier) {
                            add((next, hue), Step::Go(side, next), 1);
                        }
                    }
                    PaneKind::Lit => add((next, hue), Step::Go(side, next), 1),
                    _ if to == pane || other == 0 || other == hue => {
                        add((next, hue), Step::Go(side, next), 1);
                    }
                    _ if hue | other != 7 => {
                        add((next, hue | other), Step::Melt(side, next), 4);
                    }
                    _ => {}
                }
            }
        }
        None
    }

    /// Plays on by itself to the end, and returns the script of what it did.
    fn finish(game: &mut Leadlight) -> String {
        let mut script = String::new();
        let mut now = 0;
        let mut go = |game: &mut Leadlight, way: Vec2, tap: Option<&str>, ticks: u32| {
            let axis = format!("axis move {:.2} {:.2}", way.x, way.y);
            let tap = |at| tap.map_or(String::new(), |t| format!("{at} tap {t}\n"));
            play(game, &format!("0 {axis}\n{}{ticks} end", tap(0)));
            write!(script, "{now} {axis}\n{}", tap(now)).unwrap();
            now += ticks;
        };
        let mut still = 0;
        // How many shapes are lit, since when nothing has come of trying, and what was tried.
        let (mut lit, mut since, mut avoid) = (0, game.seconds, Vec::new());
        let until = game.seconds + 400.0;
        while game.whole.is_none() && game.seconds < until {
            let at = game.at[1];
            let way = |to: Vec2| (to - at).normalize_or_zero() * (at.distance(to) * 4.0).min(1.0);
            let shapes = 0..game.world.shapes.len();
            let now_lit = shapes.filter(|s| game.world.is_done(*s)).count();
            if now_lit != lit {
                (lit, since) = (now_lit, game.seconds);
                avoid.clear();
            }
            let mut step = plan(game, &avoid);
            if step.is_none() && !avoid.is_empty() {
                avoid.clear();
                step = plan(game, &avoid);
            }
            if game.seconds - since > 15.0 {
                since = game.seconds;
                if let Some(Step::Go(side, _) | Step::Melt(side, _)) = step {
                    avoid.push(side);
                }
            }
            match step {
                None => go(game, Vec2::from_angle(game.seconds * 7.0), None, 8),
                Some(Step::Fall) => go(game, Vec2::ZERO, Some("fall"), 30),
                Some(Step::Crack(left)) => {
                    let facing = Vec2::from_angle(game.facing);
                    let side = if left { facing.perp() } else { -facing.perp() };
                    go(game, Vec2::ZERO, Some("crack"), 2);
                    go(game, side, None, 14);
                }
                Some(step @ (Step::Go(side, next) | Step::Melt(side, next))) => {
                    let read = game.world.read();
                    let [a, b] = read.ends(side).unwrap().map(|s| read.place(s));
                    let along = (b - a).normalize();
                    let mut over = along.perp();
                    if over.dot(read.middle(next) - a) < 0.0 {
                        over = -over;
                    }
                    let middle = (a + b) * 0.5;
                    let aside = (at - middle).dot(along).abs();
                    let to = if aside < 0.15 {
                        middle + over * 0.6
                    } else {
                        middle - over * 0.3
                    };
                    let melt = matches!(step, Step::Melt(..)) && game.ahead == read.pane(next);
                    // Out of a corner, if it has got into one.
                    let way = if still > 40 {
                        Vec2::from_angle(game.seconds * 7.0)
                    } else {
                        way(to)
                    };
                    go(game, way, melt.then_some("melt"), 4);
                }
            }
            still = if at.distance(game.at[1]) < 0.02 {
                (still + 1) % 60
            } else {
                0
            };
        }
        go(game, Vec2::ZERO, None, 1400);
        writeln!(script, "{now} end").unwrap();
        script
    }

    /// Run this after changing the window or the rules:
    /// cargo test --release -p leadlight record -- --ignored --nocapture
    #[test]
    #[ignore = "writes play.script"]
    fn record() {
        let mut game = Leadlight::new().unwrap();
        let script = finish(&mut game);
        println!("{}", game.describe());
        assert!(game.whole.is_some());
        let script = format!("# Written by the test `record` in src/game.rs.\n{script}");
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/play.script"), script).unwrap();
    }

    #[test]
    fn nothing_you_do_can_spoil_the_window() {
        for seed in 0..12 {
            let mut game = Leadlight::new().unwrap();
            let r = |k: i32, n: f32| hash(vec2(k as f32 + seed as f32 * 91.7, n));
            for k in 0..1200 {
                let way = Vec2::from_angle(r(k / 5, 1.0) * TAU);
                let does = ["melt", "melt", "crack", "fall", "melt"][(r(k, 2.0) * 4.99) as usize];
                let tap = if r(k, 3.0) < 0.4 {
                    format!("1 tap {does}\n")
                } else {
                    String::new()
                };
                play(
                    &mut game,
                    &format!("0 axis move {} {}\n{tap}8 end", way.x, way.y),
                );
            }
            let before = game.describe();
            finish(&mut game);
            assert!(
                game.whole.is_some(),
                "{seed}: {before}\n{}",
                game.describe()
            );
        }
    }

    /// cargo test --release -p leadlight speed -- --ignored --nocapture
    #[test]
    #[ignore = "measures, and proves nothing"]
    fn speed() {
        use std::time::{Duration, Instant};
        use winter::render::{Gpu, Renderer};
        let mut game = Leadlight::new().unwrap();
        let gpu = Gpu::headless().unwrap();
        let mut renderer = Renderer::for_images(&gpu, game.view(1.0).0);
        renderer.settings = crate::config(None).render;
        let mut measure = |game: &mut Leadlight, what: &str| {
            let (scene, camera) = game.view(1.0);
            renderer.update(&gpu, scene);
            let times = renderer
                .time_frames(&gpu, &camera, (1600, 900), 40)
                .unwrap();
            println!(
                "{what}: {:.2?} a frame",
                times.iter().sum::<Duration>() / 40
            );
        };
        measure(&mut game, "at the start");
        play(&mut game, "0 axis move 0 0\n400 end");
        measure(&mut game, "near");

        // The last light, which changes every pane there is.
        let mut game = Leadlight::new().unwrap();
        let script = include_str!("../play.script").trim_end();
        let (script, end) = script.rsplit_once('\n').unwrap();
        let end: u32 = end.split(' ').next().unwrap().parse().unwrap();
        play(&mut game, &format!("{script}\n{} end", end - 1396));
        let mut worst = [Duration::ZERO; 2];
        for _ in 0..300 {
            let start = Instant::now();
            play(&mut game, "0 axis move 0 0\n4 end");
            worst[0] = worst[0].max(start.elapsed());
            let start = Instant::now();
            game.view(1.0);
            worst[1] = worst[1].max(start.elapsed());
        }
        println!("longest for the rules and for the glass: {worst:.2?}");
        measure(&mut game, "whole");
    }
}
