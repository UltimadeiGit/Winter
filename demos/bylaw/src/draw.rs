//! Turns the graph into something to print.

use std::f32::consts::{PI, TAU};

use glam::{Mat3, Mat4, Vec2, Vec3, vec2, vec3};
use winter::render::{Camera, Instance, MeshId, Scene};

use crate::{
    law::{Kind, Law, motto},
    shapes::{Shapes, made_of::*},
    world::{BLOCKS, World, chance},
};

/// What each plot was when last drawn, and when that changed.
pub struct Shown {
    kinds: Vec<Kind>,
    since: Vec<f32>,
}

impl Shown {
    pub fn new(world: &World) -> Self {
        Self {
            kinds: world.cells.iter().map(|c| c.kind).collect(),
            since: vec![-9.0; world.cells.len()],
        }
    }

    /// Returns the plots that have changed.
    pub fn update(&mut self, world: &World, now: f32) -> Vec<usize> {
        let mut changed = Vec::new();
        for (i, cell) in world.cells.iter().enumerate() {
            if self.kinds[i] != cell.kind {
                self.kinds[i] = cell.kind;
                self.since[i] = now;
                changed.push(i);
            }
        }
        changed
    }
}

/// A piece cut out of the world, on its way to the ground.
pub struct Chip {
    pub from: Vec3,
    pub speed: Vec3,
    pub spin: f32,
    pub born: f32,
}

/// The laws being changed, held up to be read.
pub struct Sign {
    pub laws: Vec<Law>,
    pub asleep: Vec<bool>,
    pub turned: Vec<f32>,
    pub at: usize,
    pub held: Option<usize>,
}

/// Everything there is to see.
pub struct Look<'a> {
    pub world: &'a World,
    pub shown: &'a Shown,
    pub feet: Vec2,
    pub facing: f32,
    pub going: f32,
    pub yaw: f32,
    pub camera: Camera,
    pub seconds: f32,
    pub chips: &'a [Chip],
    pub obeyed: [f32; BLOCKS],
    pub turned: [f32; BLOCKS],
    pub near: Option<usize>,
    pub sign: Option<Sign>,
    pub text: [String; 2],
    pub press: f32,
    pub proof: f32,
    pub free: f32,
}

pub struct Art {
    pub scene: Scene,
    shapes: Shapes,
}

/// The first of the numbers that keep things apart.
const PLOTS: u32 = 1000;
const FLAT: u32 = 50;

/// Where flat things are put: a plane, and how it lies in the world.
struct Sheet {
    place: Mat4,
    /// Whether it is in front of the eye, where nearer things are smaller.
    in_view: bool,
}

impl Sheet {
    fn at(&self, x: f32, y: f32, size: Vec2, layer: u32) -> Mat4 {
        let up = layer as f32;
        if self.in_view {
            let d = 0.30 - up * 0.002;
            self.place
                * Mat4::from_translation(vec3(x * d, y * d, -d))
                * Mat4::from_scale(vec3(size.x * d, size.y * d, d))
        } else {
            self.place
                * Mat4::from_translation(vec3(x, y, up * 0.012))
                * Mat4::from_scale(size.extend(1.0))
        }
    }
}

impl Art {
    pub fn new() -> Self {
        let mut scene = Scene::default();
        let shapes = Shapes::new(&mut scene);
        // It comes from where the sun is, only higher.
        scene.light = vec3(0.50, -0.72, 0.52).normalize();
        Self { scene, shapes }
    }

    pub fn draw(&mut self, look: &Look) {
        let mut all = std::mem::take(&mut self.scene.instances);
        all.clear();
        self.land(look, &mut all);
        self.plots(look, &mut all);
        self.blocks(look, &mut all);
        self.you(look, &mut all);
        self.chips(look, &mut all);
        self.flat(look, &mut all);
        self.scene.instances = all;
        self.scene.time = look.seconds;
        let middle = vec3(look.feet.x, 0.0, look.feet.y - 6.0);
        let far = 42.0 + 30.0 * look.free;
        self.scene.shadows = Some((middle, far));
        let camera = &look.camera;
        let ahead = (camera.target - camera.eye).normalize();
        let right = ahead.cross(camera.up).normalize();
        let up = right.cross(ahead);
        self.scene.tune = [
            camera.eye.extend(look.proof),
            right.extend(look.press),
            up.extend(look.free),
            ahead.extend((camera.fov * 0.5).tan()),
        ];
    }

    fn land(&self, look: &Look, into: &mut Vec<Instance>) {
        let (lo, hi) = look.world.size();
        let middle = (lo + hi) * 0.5;
        let size = hi - lo;
        let inside = Mat4::from_translation(vec3(middle.x, 0.0, middle.y));
        for (size, up, object, of) in [
            (size.extend(1.0), 0.0, 1, GROUND),
            (vec3(900.0, 900.0, 1.0), -0.06, 2, UNCUT),
        ] {
            let place = inside
                * Mat4::from_translation(Vec3::Y * up)
                * Mat4::from_scale(vec3(size.x, 1.0, size.y));
            into.push(made(self.shapes.ground, place, object, of));
        }
        for k in 0..26 {
            let turn = k as f32 / 26.0 * TAU;
            let luck = chance(vec2(k as f32, 3.0));
            let far = 150.0 + 60.0 * chance(vec2(k as f32, 9.0));
            let at = vec3(
                middle.x + turn.sin() * far,
                -1.0,
                middle.y - turn.cos() * far,
            );
            let size = vec3(24.0 + 14.0 * luck, 7.0 + 11.0 * luck, 24.0 + 10.0 * luck);
            let sink = Vec3::NEG_Y * look.free * 60.0;
            let place = Mat4::from_translation(at + sink)
                * Mat4::from_rotation_y(luck * 9.0)
                * Mat4::from_scale(size);
            let hill = made(self.shapes.hill, place, 100 + k, HILL);
            into.push(Instance {
                shadow: false,
                ..hill
            });
        }
    }

    fn plots(&self, look: &Look, into: &mut Vec<Instance>) {
        let s = &self.shapes;
        let eye = vec2(look.camera.eye.x, look.camera.eye.z);
        let back = (eye - look.feet).normalize_or_zero();
        for (i, cell) in look.world.cells.iter().enumerate() {
            let luck = chance(cell.at);
            let more = chance(cell.at + 40.0);
            // Things that are new spring up, past their size and back.
            let since = ((look.seconds - look.shown.since[i]) / 0.42).clamp(0.0, 1.0);
            let grown = 1.0 + 2.2 * (since - 1.0).powi(3) + 1.2 * (since - 1.0).powi(2);
            let own = PLOTS + i as u32;
            let nudge = vec2(luck - 0.5, more - 0.5) * 0.42;
            let to = cell.at + nudge;
            let at = vec3(to.x, 0.0, to.y);
            // What stands between you and the eye ducks.
            let beside = to - look.feet;
            let along = beside.dot(back);
            let hides = along > 0.3 && along < 5.5 && beside.perp_dot(back).abs() < 1.7;
            // And what stands before a law that you could read.
            let covers = look
                .near
                .and_then(|b| look.world.site(b))
                .is_some_and(|site| {
                    let beside = to - look.world.cells[site].at;
                    beside.length() < 2.9 && beside.dot(back) > 0.1
                });
            let hides = hides || covers;
            let duck = if hides && look.free == 0.0 && look.proof == 0.0 {
                0.42
            } else {
                1.0
            };
            let put = |x: f32, y: f32| {
                Mat4::from_translation(at)
                    * Mat4::from_rotation_y(luck * TAU)
                    * Mat4::from_scale(vec3(x, y, x) * grown)
            };
            match cell.kind {
                Kind::Nothing => {
                    if luck > 0.62 {
                        let size = 0.8 + more * 0.6;
                        let turned = Mat4::from_translation(at)
                            * Mat4::from_rotation_y(look.yaw)
                            * Mat4::from_scale(Vec3::splat(size));
                        into.push(Instance {
                            shadow: false,
                            ..made(s.tuft, turned, own, INK)
                        });
                    }
                }
                Kind::Tree => {
                    let crown = s.crowns[(more * 2.99) as usize];
                    let size = 0.88 + luck * 0.22;
                    let sway = (look.seconds * 1.1 + at.x * 0.4).sin() * 0.03;
                    let lean = Mat4::from_translation(at)
                        * Mat4::from_rotation_z(sway)
                        * Mat4::from_translation(-at);
                    into.push(made(s.trunk, put(1.0, duck), own, BARK));
                    into.push(made(crown, lean * put(size, size * duck), own, CROWN));
                }
                Kind::Fire => {
                    // Redrawn eight times a second, as if from separate prints.
                    let frame = (look.seconds * 8.0 + luck * 7.0).floor();
                    let jump = chance(vec2(frame, luck * 50.0));
                    let high = 0.75 + 0.35 * jump;
                    let flame = s.flames[(frame as usize) % 2];
                    into.push(Instance {
                        shadow: false,
                        glow: 0.8,
                        ..made(flame, put(1.05, high), own, FLAME)
                    });
                }
                Kind::Water => {
                    let at = Mat4::from_translation(vec3(cell.at.x, 0.03, cell.at.y))
                        * Mat4::from_scale(vec3(grown, 1.0, grown));
                    into.push(Instance {
                        shadow: false,
                        ..made(s.pool, at, 7, WATER)
                    });
                }
                Kind::Stone => {
                    let stone = s.stones[(more * 2.99) as usize];
                    let high = 0.8 + 0.5 * luck;
                    into.push(made(stone, put(1.0, high), own, STONE));
                }
                Kind::You => {
                    let feet = Mat4::from_translation(vec3(cell.at.x, 0.0, cell.at.y))
                        * Mat4::from_rotation_y(look.facing + (luck - 0.5) * 0.5)
                        * Mat4::from_scale(Vec3::splat(grown * (0.9 + 0.15 * more)));
                    self.person(feet, own, false, into);
                }
                Kind::Frame => {
                    let at = Mat4::from_translation(vec3(cell.at.x, 0.0, cell.at.y))
                        * Mat4::from_scale(vec3(1.0, grown, 1.0));
                    into.push(made(s.post, at, 8, FRAME));
                }
            }
        }
    }

    fn person(&self, feet: Mat4, object: u32, is_you: bool, into: &mut Vec<Instance>) {
        let s = &self.shapes;
        let put = |at: Vec3, size: Vec3| feet * Mat4::from_translation(at) * Mat4::from_scale(size);
        let hat = if is_you { HAT } else { CROWN };
        into.push(made(s.robe, put(Vec3::ZERO, Vec3::ONE), object, CLOTH));
        let head = put(vec3(0.0, 1.32, 0.0), Vec3::splat(0.24));
        into.push(made(s.ball, head, object, SKIN));
        let brim = put(vec3(0.0, 1.45, 0.0), Vec3::ONE);
        into.push(made(s.hat, brim, object, hat));
        for side in [-0.085, 0.085] {
            let eye = put(vec3(side, 1.30, -0.215), Vec3::splat(0.045));
            into.push(made(s.ball, eye, object, INK));
        }
    }

    fn you(&self, look: &Look, into: &mut Vec<Instance>) {
        let bob = (look.seconds * 13.0).sin() * look.going;
        let feet = Mat4::from_translation(vec3(look.feet.x, bob.abs() * 0.12, look.feet.y))
            * Mat4::from_rotation_y(look.facing)
            * Mat4::from_rotation_z(bob * 0.09);
        self.person(feet, 5, true, into);
    }

    /// The blocks where they stand, or over your head.
    fn blocks(&self, look: &Look, into: &mut Vec<Instance>) {
        for b in 0..BLOCKS {
            let site = look.world.site(b);
            let (at, up) = match site {
                Some(cell) => (look.world.cells[cell].at, 1.2),
                None => (look.feet, 2.45),
            };
            let kick = (1.0 - (look.seconds - look.obeyed[b]) / 0.3).clamp(0.0, 1.0);
            let near = if look.near == Some(b) {
                (look.seconds * 5.0).sin() * 0.05 + 0.10
            } else {
                0.0
            };
            let spin = (1.0 - (look.seconds - look.turned[b]) / 0.45).clamp(0.0, 1.0);
            let place = Mat4::from_translation(vec3(at.x, up + kick * 0.14 + near, at.y))
                * Mat4::from_rotation_y(look.yaw + spin * spin * PI)
                * Mat4::from_rotation_x(-0.22);
            let object = 200 + b as u32;
            let s = &self.shapes;
            let slab = place
                * Mat4::from_translation(vec3(0.0, 0.56, -0.13))
                * Mat4::from_scale(vec3(2.95, 1.12, 0.22));
            into.push(made(s.cube, slab, object, PLANK));
            if site.is_some() {
                for side in [-0.9, 0.9] {
                    let leg = Mat4::from_translation(vec3(at.x, 0.0, at.y))
                        * Mat4::from_rotation_y(look.yaw)
                        * Mat4::from_translation(vec3(side, 0.62, -0.12))
                        * Mat4::from_scale(vec3(0.2, 1.3, 0.2));
                    into.push(made(s.cube, leg, object, INK));
                }
            }
            let sheet = Sheet {
                place: place * Mat4::from_translation(vec3(0.0, 0.56, 0.0)),
                in_view: false,
            };
            let first = 300 + b as u32 * 40;
            for (i, kind) in look.world.law(b).into_iter().enumerate() {
                let x = [-1.10, -0.50, 0.50, 1.10][i];
                self.tile(&sheet, kind, vec2(x, 0.0), 0.56, 1, first, into);
            }
            let arrow = sheet.at(0.0, 0.0, vec2(0.32, 0.46), 1);
            let color = if site.is_some() { RED } else { PAPER };
            into.push(flat(s.arrow, arrow, first + 1, color));
        }
    }

    /// A picture on its piece of paper.
    #[allow(clippy::too_many_arguments)]
    fn tile(
        &self,
        sheet: &Sheet,
        kind: Kind,
        at: Vec2,
        size: f32,
        layer: u32,
        object: u32,
        into: &mut Vec<Instance>,
    ) {
        let s = &self.shapes;
        let paper = sheet.at(at.x, at.y, Vec2::splat(size), layer);
        into.push(flat(s.square, paper, object, PAPER));
        for (i, (mesh, of)) in s.icons[&kind].iter().enumerate() {
            let place = sheet.at(at.x, at.y, Vec2::splat(size * 0.94), layer + 1 + i as u32);
            into.push(flat(*mesh, place, object + 2 + i as u32, *of));
        }
    }

    fn chips(&self, look: &Look, into: &mut Vec<Instance>) {
        for (i, chip) in look.chips.iter().enumerate() {
            let t = look.seconds - chip.born;
            let mut at = chip.from + chip.speed * t + Vec3::NEG_Y * 8.0 * t * t;
            at.y = at.y.max(0.06);
            let fading = ((1.6 - t) / 0.4).clamp(0.0, 1.0);
            let place = Mat4::from_translation(at)
                * Mat4::from_rotation_y(chip.spin * t)
                * Mat4::from_rotation_x(if at.y > 0.07 { chip.spin * t } else { 0.0 })
                * Mat4::from_scale(Vec3::splat(0.42 * fading));
            into.push(Instance {
                shadow: false,
                ..made(self.shapes.chip, place, 20_000 + i as u32, CHIP)
            });
        }
    }

    /// Letters, and the law that is being changed.
    fn flat(&self, look: &Look, into: &mut Vec<Instance>) {
        let camera = &look.camera;
        let ahead = (camera.target - camera.eye).normalize();
        let right = ahead.cross(camera.up).normalize();
        let half = (camera.fov * 0.5).tan();
        let facing = Mat4::from_mat3(Mat3::from_cols(right, right.cross(ahead), -ahead));
        let sheet = Sheet {
            place: Mat4::from_translation(camera.eye)
                * facing
                * Mat4::from_scale(vec3(half, half, 1.0)),
            in_view: true,
        };
        self.write(
            &sheet,
            &look.text[0],
            vec2(0.0, -0.875),
            0.052,
            INK,
            0,
            into,
        );
        self.write(
            &sheet,
            &look.text[1],
            vec2(0.0, -0.962),
            0.036,
            RED,
            0,
            into,
        );
        let Some(sign) = &look.sign else {
            return;
        };
        let count = sign.laws.len();
        let wide = 1.62;
        for (b, law) in sign.laws.iter().enumerate() {
            let middle = (b as f32 - (count - 1) as f32 * 0.5) * (wide + 0.06);
            let y = -0.50;
            let s = &self.shapes;
            let since = ((look.seconds - sign.turned[b]) / 0.3).clamp(0.0, 1.0);
            // Turning it around squeezes it for a moment.
            let squeeze = (since * 2.0 - 1.0).abs().max(0.05);
            let slab = sheet.at(middle, y, vec2(wide * squeeze, 0.47), 1);
            into.push(flat(s.square, slab, FLAT, PLANK));
            for (i, kind) in law.iter().enumerate() {
                let slot = b * 4 + i;
                let x = middle + [-0.60, -0.265, 0.265, 0.60][i] * squeeze;
                let is_held = sign.held == Some(slot);
                let lift = if is_held {
                    0.05 + 0.012 * (look.seconds * 7.0).sin()
                } else {
                    0.0
                };
                let at = vec2(x, y + 0.045 + lift);
                let first = FLAT + 100 + slot as u32 * 40;
                if sign.at == slot {
                    let edge = sheet.at(at.x, at.y, vec2(0.345, 0.345), 2);
                    into.push(flat(s.square, edge, first + 38, RED));
                }
                self.tile(&sheet, *kind, at, 0.30 * squeeze.max(0.2), 3, first, into);
                let under = vec2(x, y - 0.185);
                self.write(&sheet, kind.word(), under, 0.036, PAPER, 3, into);
            }
            let arrow = sheet.at(middle, y + 0.045, vec2(0.17, 0.20), 3);
            let color = if sign.asleep[b] { PAPER } else { RED };
            into.push(flat(s.arrow, arrow, FLAT + 1, color));
            // The rule itself, as the engine is given it.
            if sign.at / 4 == b {
                let text = if sign.asleep[b] {
                    "ASLEEP IN YOUR HANDS".into()
                } else {
                    motto(*law)
                };
                let at = vec2(middle, y + 0.268);
                let strip = sheet.at(at.x, at.y, vec2(wide, 0.066), 2);
                into.push(flat(s.square, strip, FLAT + 3, PAPER));
                self.write(
                    &sheet,
                    &text,
                    at,
                    0.034_f32.min(self.fit(&text, wide - 0.05)),
                    INK,
                    3,
                    into,
                );
            }
        }
    }

    fn width(&self, letter: char) -> f32 {
        self.shapes.letters.get(&letter).map_or(0.52, |l| l.1)
    }

    /// The size at which a line is as wide as this.
    fn fit(&self, text: &str, wide: f32) -> f32 {
        wide / text.chars().map(|c| self.width(c)).sum::<f32>().max(1.0)
    }

    /// Writes with the middle of the line at a place.
    #[allow(clippy::too_many_arguments)]
    fn write(
        &self,
        sheet: &Sheet,
        text: &str,
        at: Vec2,
        size: f32,
        color: u8,
        layer: u32,
        into: &mut Vec<Instance>,
    ) {
        let letters = &self.shapes.letters;
        // Long lines are cut smaller, to fit on the paper.
        let size = size.min(self.fit(text, 3.35));
        let whole: f32 = text.chars().map(|c| self.width(c)).sum();
        let mut x = at.x - whole * size * 0.5;
        for (i, c) in text.chars().enumerate() {
            if let Some((mesh, _)) = letters.get(&c) {
                // Nobody cuts two letters at quite the same height.
                let luck = chance(vec2(i as f32, c as u32 as f32)) - 0.5;
                let place = sheet.at(
                    x + 0.1 * size,
                    at.y - size * 0.5 + luck * size * 0.10,
                    Vec2::splat(size * (1.0 + luck * 0.07)),
                    layer,
                );
                into.push(flat(*mesh, place, FLAT + 2, color));
            }
            x += self.width(c) * size;
        }
    }
}

fn made(mesh: MeshId, place: Mat4, object: u32, surface: u8) -> Instance {
    Instance {
        surface,
        ..Instance::new(mesh, place, object)
    }
}

fn flat(mesh: MeshId, place: Mat4, object: u32, surface: u8) -> Instance {
    Instance {
        shadow: false,
        glow: 1.0,
        ..made(mesh, place, object, surface)
    }
}
