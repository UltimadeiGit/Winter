//! Walking about in the world, and drawing it.

use std::f32::consts::TAU;

use glam::{Mat3, Mat4, Quat, Vec3, vec2, vec3, vec4};
use winter::{
    app::{
        AxisSource, Bindings, Button, Game, KeyCode, MotionSource, MouseButton, PadButton, Tick,
    },
    render::{Camera, Instance, Media, Medium, Mesh, MeshId, Scene, Window},
};

use crate::world::{ASCII, Failure, Kind, PENCIL, PIXEL, World, noise};

const GRAVITY: f32 = 22.0;
const SPEED: f32 = 6.5;
const TICK: f32 = 0.09;
const WORDS: [&str; 8] = [
    "", "GROUND", "WALL", "WATER", "TREE", "STAR", "YOU", "EARTH",
];

struct Shapes {
    hex: MeshId,
    cone: MeshId,
    rod: MeshId,
    ball: MeshId,
    star: MeshId,
    body: MeshId,
    disc: MeshId,
    ring: MeshId,
}

impl Shapes {
    fn new(scene: &mut Scene) -> Self {
        let white = [255, 255, 255, 0];
        let around = |k: usize, of: usize, r: f32, y: f32| {
            let (sin, cos) = ((k as f32 + 0.5) / of as f32 * TAU).sin_cos();
            vec3(cos * r, y, sin * r)
        };
        let upright = |v: Vec3| vec3(v.x, v.z, v.y);

        let mut hex = Mesh::default();
        let r = 1.154_700_5;
        let top: Vec<Vec3> = (0..6).rev().map(|k| around(k, 6, r, 0.0)).collect();
        hex.face(&top, white);
        for k in 0..6 {
            let (a, b) = (around(k, 6, r, 0.0), around(k + 1, 6, r, 0.0));
            hex.face(&[a, b, b - Vec3::Y, a - Vec3::Y], [150, 135, 120, 0]);
        }

        let mut cone = Mesh::default();
        for k in 0..7 {
            let (a, b) = (around(k, 7, 1.0, 0.0), around(k + 1, 7, 1.0, 0.0));
            cone.face(&[b, a, Vec3::Y], white);
            cone.face(&[a, b, Vec3::Y * 0.12], [120, 120, 120, 0]);
        }

        let mut star = Mesh::default();
        let point = |k: usize| {
            let angle = (k as f32 / 10.0 + 0.25) * TAU;
            let r = if k.is_multiple_of(2) { 1.0 } else { 0.42 };
            vec3(angle.cos() * r, angle.sin() * r, 0.0)
        };
        for k in 0..10 {
            star.face(&[Vec3::Z * 0.35, point(k), point(k + 1)], white);
            star.face(&[Vec3::NEG_Z * 0.35, point(k + 1), point(k)], white);
        }

        let mut disc = Mesh::default();
        let circle: Vec<Vec3> = (0..48).map(|k| upright(around(k, 48, 1.0, 0.0))).collect();
        disc.face(&circle, white);
        let mut ring = Mesh::default();
        for k in 0..48 {
            let at = |k, r| upright(around(k, 48, r, 0.0));
            ring.face(
                &[at(k, 1.0), at(k, 1.06), at(k + 1, 1.06), at(k + 1, 1.0)],
                white,
            );
        }

        Self {
            hex: scene.add_mesh(hex),
            cone: scene.add_mesh(cone),
            rod: scene.add_mesh(Mesh::cylinder(8)),
            ball: scene.add_mesh(Mesh::sphere(14)),
            star: scene.add_mesh(star),
            body: scene.add_mesh(Mesh::capsule(0.38, 1.5, 18)),
            disc: scene.add_mesh(disc),
            ring: scene.add_mesh(ring),
        }
    }
}

fn medium(number: u8) -> Medium {
    match number {
        ASCII => Medium::Ascii,
        PIXEL => Medium::Pixel,
        PENCIL => Medium::Pencil,
        _ => Medium::Plain,
    }
}

pub struct Redraw {
    world: World,
    scene: Scene,
    shapes: Shapes,
    /// When each plot was last redrawn.
    redrawn: Vec<f32>,
    /// The world as it would be, and what it was worked out from.
    ahead: Option<(World, usize, u32)>,
    changes: u32,
    feet: [Vec3; 2],
    speed: f32,
    facing: f32,
    /// Where to come back to after drowning.
    dry: Vec3,
    yaw: f32,
    pitch: f32,
    lens: f32,
    seconds: f32,
    next: f32,
    color: [f32; 3],
    news: String,
}

impl Redraw {
    pub fn new(at: [f32; 3]) -> Result<Self, Failure> {
        let world = World::new()?;
        let mut scene = Scene::default();
        let shapes = Shapes::new(&mut scene);
        scene.beyond = Some(Box::new(scene.clone()));
        let mut feet = vec3(at[0], 0.0, at[1]);
        feet.y = world.cell(feet).map_or(1.0, |c| world.cells[c].floor());
        Ok(Self {
            redrawn: vec![-9.0; world.cells.len()],
            ahead: None,
            changes: 0,
            feet: [feet; 2],
            speed: 0.0,
            facing: at[2],
            dry: feet,
            yaw: at[2],
            pitch: 0.3,
            lens: 0.0,
            seconds: 0.0,
            next: 0.0,
            color: [0.0; 3],
            news: "FIND THE THREE STARS. EACH IS SAFE FROM YOU ONLY IN ITS OWN MEDIUM.".into(),
            world,
            scene,
            shapes,
        })
    }

    fn change(&mut self, rule: &str, on: &[winter::graph::Value]) -> bool {
        let before: Vec<u8> = self.world.cells.iter().map(|c| c.medium).collect();
        let done = self.world.apply(rule, on);
        let mut any = false;
        for (i, cell) in self.world.cells.iter().enumerate() {
            if cell.medium != before[i] {
                self.redrawn[i] = self.seconds;
                any = true;
            }
        }
        if any || (done && rule != "Tick") {
            self.changes += 1;
        }
        done
    }

    fn walk(&mut self, tick: &Tick) {
        self.feet[0] = self.feet[1];
        let mut feet = self.feet[1];
        let way = tick.input.axis("move");
        let push = Quat::from_rotation_y(self.yaw) * vec3(way.x, 0.0, -way.y);
        if push.length() > 0.1 {
            self.facing = f32::atan2(-push.x, -push.z);
        }
        let here = self.world.cell(feet).map(|c| self.world.cells[c]);
        let floor = |at: Vec3| {
            let cell = self.world.cell(at);
            cell.map(|c| self.world.cells[c].floor())
        };
        // One axis at a time, so as to slide along what is in the way.
        for step in [Vec3::X * push.x, Vec3::Z * push.z] {
            let to = feet + step * SPEED * tick.seconds;
            let ahead = to + step.normalize_or_zero() * 0.3;
            if [to, ahead]
                .into_iter()
                .all(|p| floor(p).is_some_and(|f| f < feet.y + 0.5))
            {
                feet = to;
            }
        }
        let ground = floor(feet).unwrap_or(-20.0);
        let resting = feet.y <= ground + 0.02;
        if resting && tick.input.pressed("jump") {
            // Pixels jump as pixels always have.
            let high = if here.is_some_and(|c| c.medium == PIXEL) {
                4.9
            } else {
                1.0
            };
            self.speed = f32::sqrt(2.0 * GRAVITY * high);
        } else {
            self.speed -= GRAVITY * tick.seconds;
        }
        feet.y += self.speed * tick.seconds;
        if feet.y <= ground {
            // Lifted, if the ground has just become higher.
            feet.y += (ground - feet.y).min(14.0 * tick.seconds);
            self.speed = self.speed.max(0.0);
        }
        if let Some(cell) = self.world.cell(feet).map(|c| self.world.cells[c]) {
            if cell.drowns() && feet.y < cell.at.y - 1.3 {
                feet = self.dry;
                self.speed = 0.0;
                self.feet[0] = feet;
                self.news = "WATER IS ONLY WET WHEN IT IS NOT A DRAWING.".into();
            } else if !matches!(cell.thing, Some((_, Kind::Water))) && resting {
                self.dry = feet;
            }
        }
        self.feet[1] = feet;
    }

    fn act(&mut self, tick: &Tick) {
        let feet = self.feet[1];
        let Some(here) = self.world.cell(feet) else {
            return;
        };
        let you = self.world.you;
        if tick.input.pressed("cast") {
            self.change("Cast", &[self.world.cells[here].plot.into()]);
            self.news = match self.world.cells[here].medium {
                ASCII => "PIXELS READ AS TEXT.",
                PIXEL => "PENCIL SCANNED INTO PIXELS.",
                _ => "TEXT SCRIBBLED OVER IN PENCIL.",
            }
            .into();
        }
        if tick.input.pressed("word") {
            let front = feet + Quat::from_rotation_y(self.facing) * Vec3::NEG_Z * 2.0;
            if let Some(word) = self.world.carried() {
                let to = self.world.cell(front).map(|c| self.world.cells[c].plot);
                let done = to.is_some_and(|p| self.change("Put", &[you.into(), p.into()]));
                self.news = if done {
                    format!("YOU WROTE {word}. IT IS A {word}.")
                } else {
                    "WORDS CAN ONLY BE WRITTEN ON EMPTY TEXT.".into()
                };
            } else {
                let far =
                    |c: &crate::world::Cell| vec2(c.at.x, c.at.z).distance(vec2(front.x, front.z));
                let cells = self.world.cells.iter();
                let near = cells
                    .filter(|c| far(c) < 2.4 && c.thing.is_some_and(|t| t.1 != Kind::Star))
                    .min_by(|a, b| far(a).total_cmp(&far(b)));
                let thing = near.and_then(|c| c.thing);
                let done = thing.is_some_and(|t| self.change("Take", &[you.into(), t.0.into()]));
                self.news = match self.world.carried() {
                    Some(word) if done => {
                        format!("YOU TOOK THE WORD {word}. THERE IS NO {word} HERE NOW.")
                    }
                    _ => "THERE IS NO WORD HERE TO TAKE. ONLY TEXT IS MADE OF WORDS.".into(),
                };
            }
        }
        let cells = self.world.cells.iter();
        let star = cells
            .filter(|c| c.at.with_y(0.0).distance(feet.with_y(0.0)) < 1.5)
            .filter(|c| (c.at.y - feet.y).abs() < 1.5)
            .find_map(|c| c.thing.filter(|t| t.1 == Kind::Star));
        if let Some((star, _)) = star {
            self.change("Collect", &[you.into(), star.into()]);
            self.news = if self.world.found() == [true; 3] {
                "NOTHING HOLDS THE MEDIA BACK NOW. THEY WILL CHASE EACH OTHER FOREVER.".into()
            } else {
                "A STAR. ITS MEDIUM REMEMBERS COLOUR.".into()
            };
        }
    }

    fn draw(&self, world: &World, feet: Vec3, into: &mut Vec<Instance>, real: bool) {
        into.clear();
        let s = &self.shapes;
        let made = |mesh, transform, color, object, m: u8, word| Instance {
            color,
            surface: medium(m).with(word),
            ..Instance::new(mesh, transform, object)
        };
        let put =
            |at: Vec3, x: f32, y: f32| Mat4::from_translation(at) * Mat4::from_scale(vec3(x, y, x));
        for (i, cell) in world.cells.iter().enumerate() {
            // Redrawn ground jumps, so the front goes by as a wave.
            let since = self.seconds - self.redrawn[i];
            let wave = if real && since < 1.0 {
                (since * 9.0).sin() * (1.0 - since) * 0.55
            } else {
                0.0
            };
            let (m, at) = (cell.medium, cell.at + Vec3::Y * wave);
            let speck = noise(vec2(at.x, at.z) * 0.9);
            let level = 10 + (cell.at.y * 5.0) as u32;
            let kind = cell.thing.map(|t| t.1);
            let own = 1000 + i as u32;
            if kind == Some(Kind::Water) {
                let ripple = (self.seconds * 1.6 + at.x * 0.5 + at.z * 0.3).sin() * 0.08;
                let blue = vec3(0.10, 0.34, 0.75) * (0.85 + ripple * 2.0);
                let low = Vec3::Y * (ripple - 0.25);
                into.push(made(s.hex, put(at + low, 1.0, 4.0), blue, 9, m, 3));
                continue;
            }
            let grass = vec3(0.26, 0.55, 0.16).lerp(vec3(0.55, 0.66, 0.22), speck);
            let word = if cell.at.y > 3.0 { 7 } else { 1 };
            into.push(made(s.hex, put(at, 1.0, 7.0), grass, level, m, word));
            match kind {
                Some(Kind::Wall) => {
                    let stone = vec3(0.72, 0.50, 0.36) * (0.8 + speck * 0.4);
                    into.push(made(
                        s.hex,
                        put(at + Vec3::Y * 5.2, 1.0, 5.2),
                        stone,
                        8,
                        m,
                        2,
                    ));
                    let tooth = at + vec3(0.0, 5.8, 0.0);
                    into.push(made(s.hex, put(tooth, 0.5, 0.6), stone, 8, m, 2));
                }
                Some(Kind::Tree) => {
                    let high = 0.8 + speck * 0.6;
                    let bark = vec3(0.35, 0.2, 0.1);
                    into.push(made(s.rod, put(at, 0.17, 1.2), bark, own, m, 4));
                    let sway = (self.seconds * 1.3 + at.x).sin() * 0.05;
                    for k in 0..3 {
                        let up = 0.9 + k as f32 * 0.95 * high;
                        let leaf = vec3(0.10, 0.40, 0.18) * (0.8 + k as f32 * 0.25);
                        let to = at + vec3(sway * k as f32, up, 0.0);
                        let wide = 1.15 - k as f32 * 0.28;
                        into.push(made(s.cone, put(to, wide, 1.6 * high), leaf, own, m, 4));
                    }
                }
                Some(Kind::Star) => {
                    let up = 1.5 + (self.seconds * 2.0).sin() * 0.2;
                    let turn = Mat4::from_rotation_y(self.seconds * 1.5);
                    let at = put(at + Vec3::Y * up, 0.8, 0.8) * turn;
                    let mut star = made(s.star, at, vec3(1.0, 0.72, 0.1), own, m, 5);
                    star.glow = 0.5;
                    into.push(star);
                    // Seen from anywhere, and in colour before anything else is.
                    let beam = Mat4::from_translation(cell.at + Vec3::Y * 3.2)
                        * Mat4::from_scale(vec3(0.16, 60.0, 0.16));
                    into.push(Instance {
                        color: vec3(1.0, 0.65, 0.08),
                        glow: 1.0,
                        shadow: false,
                        ..Instance::new(s.rod, beam, 6)
                    });
                }
                _ => {
                    if speck > 0.6 && cell.at.y < 3.0 {
                        let to = at + vec3(speck - 0.8, 0.0, 0.5 - speck);
                        let bloom = [vec3(0.9, 0.3, 0.3), vec3(0.95, 0.85, 0.4)][i % 2];
                        into.push(made(s.cone, put(to, 0.13, 0.55), grass * 0.8, own, m, 1));
                        let to = to + Vec3::Y * 0.55;
                        into.push(made(s.ball, put(to, 0.14, 0.14), bloom, own, m, 1));
                    }
                }
            }
        }
        // You are drawn as whatever you stand on is.
        let m = world.cell(feet).map_or(PENCIL, |c| world.cells[c].medium);
        let body = Mat4::from_translation(feet) * Mat4::from_rotation_y(self.facing);
        let part = |mesh, at: Vec3, scale: Vec3, color| {
            let place = body * Mat4::from_translation(at) * Mat4::from_scale(scale);
            Instance {
                glow: 0.75,
                ..made(mesh, place, color, 5, m, 6)
            }
        };
        let coat = vec3(0.75, 0.10, 0.08);
        into.push(part(
            s.body,
            Vec3::Y * 0.75,
            Vec3::ONE,
            vec3(0.92, 0.88, 0.8),
        ));
        into.push(part(s.cone, Vec3::Y * 0.1, vec3(0.62, 1.15, 0.62), coat));
        into.push(part(s.cone, Vec3::Y * 1.36, vec3(0.62, 1.0, 0.62), coat));
        for side in [-0.14, 0.14] {
            let eye = Vec3::splat(0.07);
            into.push(part(s.ball, vec3(side, 1.2, -0.34), eye, Vec3::ZERO));
        }
    }
}

impl Game for Redraw {
    fn bindings(&self) -> Bindings {
        bindings()
    }

    fn tick(&mut self, tick: &Tick) {
        self.seconds += tick.seconds;
        if tick.input.pressed("again")
            && let Ok(new) = Self::new([0.0, 4.0, 0.0])
        {
            *self = new;
            return;
        }
        let look = tick.input.motion("look");
        self.yaw -= look.x;
        self.pitch = (self.pitch - look.y).clamp(-0.1, 1.4);
        self.walk(tick);
        self.act(tick);
        let found = self.world.found();
        if self.seconds >= self.next {
            self.next = self.seconds + TICK;
            self.change("Tick", &[]);
            if found == [true; 3] {
                self.change("Turn", &[]);
            }
        }
        for (color, found) in self.color.iter_mut().zip(found) {
            let goal = f32::from(u8::from(found));
            *color += (goal - *color) * (tick.seconds * 1.5).min(1.0);
        }
        let open = f32::from(u8::from(tick.input.held("lens")));
        self.lens += (open - self.lens) * (tick.seconds * 12.0).min(1.0);
        // Tries the rule out on a copy, whenever the answer could be another.
        if open > 0.0
            && let Some(here) = self.world.cell(self.feet[1])
        {
            let known = self.ahead.as_ref().map(|a| (a.1, a.2));
            if known != Some((here, self.changes)) {
                let mut world = self.world.split();
                world.apply("Cast", &[world.cells[here].plot.into()]);
                for _ in 0..9 {
                    world.apply("Tick", &[]);
                }
                self.ahead = Some((world, here, self.changes));
            }
        }
    }

    fn view(&mut self, blend: f32) -> (&Scene, Camera) {
        let feet = self.feet[0].lerp(self.feet[1], blend);
        let turn = Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-self.pitch);
        let target = feet + Vec3::Y * 1.3;
        // As far back as nothing is in the way.
        let back = turn * Vec3::Z;
        let clear = |far: f32| {
            let at = target + back * far;
            let cell = self.world.cell(at).map(|c| self.world.cells[c]);
            cell.is_none_or(|c| {
                let tree = matches!(c.thing, Some((_, Kind::Tree)));
                c.floor() + if tree { 4.0 } else { 0.7 } < at.y
            })
        };
        let steps = (1..=36).map(|k| k as f32 * 0.25);
        let far = steps.take_while(|far| clear(*far)).last().unwrap_or(0.25);
        let mut eye = target + back * far.max(1.6);
        if let Some(cell) = self.world.cell(eye) {
            eye.y = eye.y.max(self.world.cells[cell].floor() + 0.5);
        }
        let camera = Camera::new(eye, target);

        let mut scene = std::mem::take(&mut self.scene);
        let mut all = std::mem::take(&mut scene.instances);
        self.draw(&self.world, feet, &mut all, true);
        let here = self
            .world
            .cell(feet)
            .map_or(PENCIL, |c| self.world.cells[c].medium);
        let mut media = Media {
            sky: medium(here).with(0),
            words: WORDS.map(String::from).to_vec(),
            color: self.color,
        };
        scene.windows.clear();
        if self.lens > 0.02
            && let Some((ahead, at, _)) = &self.ahead
        {
            let mut beyond = scene.beyond.take().expect("made at the start");
            self.draw(ahead, feet, &mut beyond.instances, false);
            beyond.media = Some(Media {
                sky: medium(ahead.cells[*at].medium).with(0),
                ..media.clone()
            });
            beyond.light = scene.light;
            beyond.time = self.seconds;
            beyond.shadows = Some((Vec3::ZERO, 42.0));
            scene.beyond = Some(beyond);
            scene.windows.push(Window {
                through: Mat4::IDENTITY,
                clip: vec4(0.0, 0.0, 0.0, 1.0),
                beyond: true,
                strength: 1.0,
                ripple: 0.0,
            });
            let ahead = (target - eye).normalize();
            let side = ahead.cross(Vec3::Y).normalize();
            let facing = Quat::from_mat3(&Mat3::from_cols(side, side.cross(ahead), -ahead));
            let place = Mat4::from_translation(eye + ahead * 2.0)
                * Mat4::from_quat(facing)
                * Mat4::from_scale(Vec3::splat(0.72 * self.lens));
            for (mesh, window) in [(self.shapes.disc, Some(0)), (self.shapes.ring, None)] {
                all.push(Instance {
                    color: vec3(0.95, 0.72, 0.2),
                    glow: 1.0,
                    shadow: false,
                    window,
                    ..Instance::new(mesh, place, 7)
                });
            }
        }
        media.words.truncate(64);
        scene.text = self.text(here);
        scene.media = Some(media);
        scene.instances = all;
        scene.light = vec3(-0.55, -0.8, -0.45);
        scene.time = self.seconds;
        scene.shadows = Some((Vec3::ZERO, 42.0));
        self.scene = scene;
        (&self.scene, camera)
    }
}

impl Redraw {
    fn text(&self, here: u8) -> Vec<String> {
        let law = match here {
            ASCII => "ASCII: THINGS ARE ONLY WORDS. WALK THROUGH WALLS, OR TAKE THEIR WORD.",
            PIXEL => "PIXELS: YOU CAN JUMP AS HIGH AS A HOUSE.",
            _ => "PENCIL: WATER IS ONLY DRAWN. WALK ON IT.",
        };
        let stars = self.world.found().iter().filter(|f| **f).count();
        let mut status = format!("STARS {stars}/3");
        if let Some(word) = self.world.carried() {
            status += &format!("   YOU CARRY THE WORD {word}");
        }
        vec![law.into(), self.news.clone(), status]
    }

    /// Skips to the end, to see what happens then.
    pub fn finish(&mut self) {
        self.world.find_all();
        self.color = [1.0; 3];
        self.news = "NOTHING HOLDS THE MEDIA BACK NOW.".into();
        self.changes += 1;
    }

    pub fn describe(&self) -> String {
        let feet = self.feet[1];
        let here = self.world.cell(feet).map(|c| self.world.cells[c].medium);
        let mut count = [0; 3];
        for cell in &self.world.cells {
            count[cell.medium as usize - 1] += 1;
        }
        format!(
            "at {:.1} {:.1} {:.1} in {here:?}, found {:?}, plots {count:?}, {}",
            feet.x,
            feet.y,
            feet.z,
            self.world.found(),
            self.news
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
    let (key, pad) = (Button::Key, Button::Pad);
    let mouse = Button::Mouse;
    Bindings::default()
        .axis("move", &[keys, AxisSource::LeftStick])
        .motion(
            "look",
            &[MotionSource::Mouse(0.0025), MotionSource::RightStick(2.6)],
        )
        .action("jump", &[key(KeyCode::Space), pad(PadButton::South)])
        .action(
            "cast",
            &[
                key(KeyCode::KeyE),
                mouse(MouseButton::Left),
                pad(PadButton::West),
                pad(PadButton::RightTrigger2),
            ],
        )
        .action("word", &[key(KeyCode::KeyQ), pad(PadButton::North)])
        .action(
            "lens",
            &[
                key(KeyCode::KeyF),
                mouse(MouseButton::Right),
                pad(PadButton::LeftTrigger),
                pad(PadButton::LeftTrigger2),
            ],
        )
        .action("again", &[key(KeyCode::KeyR), pad(PadButton::Start)])
}

/// The way each of the three regions lies from the middle.
#[cfg(test)]
mod tests {
    use std::path::Path;

    use glam::Vec2;
    use winter::app::{Config, Script, run_script};

    use super::*;
    use crate::world::regions;

    /// Starts outside a region, facing its star.
    fn play(region: usize, script: &str) -> Redraw {
        let (star, _): (Vec2, u8) = regions()[region];
        let from = star * (1.0 - 14.5 / star.length());
        let facing = f32::atan2(-star.x, -star.y);
        let mut game = Redraw::new([from.x, from.y, facing]).unwrap();
        let script = Script::parse(script, &bindings()).unwrap();
        run_script(&mut game, &script, Path::new("."), &Config::default()).unwrap();
        game
    }

    #[test]
    fn everything_can_be_done_with_a_gamepad() {
        assert!(bindings().beyond_gamepads().is_empty());
    }

    #[test]
    fn the_lake_can_be_crossed_only_once_drawn() {
        let walk = "axis move 0 1\n900 end";
        assert_eq!(play(1, &format!("0 {walk}")).world.found(), [false; 3]);
        let drawn = play(1, &format!("0 tap cast\n150 tap cast\n300 {walk}"));
        assert!(drawn.world.found()[1], "{}", drawn.describe());
    }

    #[test]
    fn the_garden_can_be_entered_only_as_text() {
        let walk = "axis move 0 1\n900 end";
        assert_eq!(play(2, &format!("0 {walk}")).world.found(), [false; 3]);
        let text = play(2, &format!("0 tap cast\n150 tap cast\n300 {walk}"));
        assert!(text.world.found()[2], "{}", text.describe());
    }

    #[test]
    fn the_table_can_be_climbed_only_in_pixels() {
        let jumps: String = (300..1200)
            .step_by(60)
            .map(|t| format!("{t} tap jump\n"))
            .collect();
        let walk = format!("240 axis move 0 1\n{jumps}1300 end");
        assert_eq!(play(0, &walk).world.found(), [false; 3]);
        let pixels = play(0, &format!("0 tap cast\n150 tap cast\n{walk}"));
        assert!(pixels.world.found()[0], "{}", pixels.describe());
    }
}
