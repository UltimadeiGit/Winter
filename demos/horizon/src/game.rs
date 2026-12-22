//! You, and what you see.

use std::sync::Arc;

use glam::{Mat3, Mat4, Quat, Vec3, Vec4, vec3};
use winter::{
    app::{
        AxisSource, Bindings, Button, Game, KeyCode, MotionSource, MouseButton, PadButton, Tick,
    },
    graph::{NodeId, Value},
    mesh::Work,
    render::{Camera, Hole, Instance, Lamp, Mesh, MeshId, Patch, Scene},
};

use crate::{
    flow::Flow,
    walk::{Ground, Place},
    world::{Change, Failure, Frame, HOLE, Placed, START, TICKS},
};

const SPEED: f32 = 8.0;
const EYES: f32 = 1.7;
/// How many ticks ahead of the picture the world is worked out.
const AHEAD: i32 = 4;
const CENTRE: Vec3 = Vec3::new(0.0, HOLE, 0.0);
/// How large the hole gets.
const LARGE: f32 = 4.2;
/// How long the hole waits for someone to wake it.
const PATIENCE: f32 = 100.0;

/// What brings back how things were before a change.
enum Undo {
    Land(Patch),
    Torn(usize),
    Thing(usize, Patch),
}

#[derive(Clone, Copy)]
struct You {
    place: Place,
    /// Of the feet above the ground.
    high: f32,
    speed: f32,
    up: Vec3,
    /// The way you face, along the ground.
    ahead: Vec3,
    pitch: f32,
}

struct Prop {
    placed: Placed,
    /// Its own mesh, for when it is torn loose.
    own: MeshId,
    torn: bool,
}

pub struct Horizon {
    flow: Flow,
    scene: Scene,
    ground: Ground,
    points: Vec<NodeId>,
    land: MeshId,
    shapes: Vec<MeshId>,
    ball: MeshId,
    stars: Vec<Vec3>,
    props: Vec<Prop>,
    time: f32,
    asked: i32,
    shown: i32,
    /// The tick at which the hole woke.
    woke: Option<i32>,
    calm_since: f32,
    /// How fast time runs backwards, while it does.
    rewind: f32,
    done: Vec<(i32, Vec<Undo>)>,
    was: Vec<(f32, You)>,
    you: [You; 2],
    last_time: f32,
    busy: f32,
    news: String,
}

impl Horizon {
    pub fn new() -> Result<Self, Failure> {
        let (flow, start) = Flow::new()?;
        let mut scene = Scene::default();
        let ground = Ground::new(start.land.clone());
        let land = scene.add_mesh(start.land);
        let shapes = start
            .shapes
            .into_iter()
            .map(|m| scene.add_mesh(m))
            .collect();
        let props = start.placed.into_iter().map(|placed| Prop {
            placed,
            own: scene.add_mesh(Mesh::default()),
            torn: false,
        });
        let props = props.collect();
        let from = vec3(START.x, 200.0, START.y);
        let (place, _) = ground
            .hit(&ground.rest, from, Vec3::NEG_Y, 0.0)
            .ok_or("there is no ground to stand on")?;
        let you = You {
            place,
            high: 0.0,
            speed: 0.0,
            up: Vec3::Y,
            ahead: Vec3::NEG_Z,
            pitch: 0.3,
        };
        // Evenly over the sky, by the golden angle.
        let stars = (0..420).map(|i| {
            let y = 1.0 - (i as f32 + 0.5) / 210.0;
            let turn = i as f32 * 2.399_963;
            let r = (1.0 - y * y).sqrt();
            let jump = (i as f32 * 12.9898).sin() * 0.12;
            vec3(turn.cos() * r + jump, y - jump, turn.sin() * r).normalize()
        });
        Ok(Self {
            flow,
            ground,
            points: start.points,
            land,
            shapes,
            ball: scene.add_mesh(Mesh::sphere(8)),
            stars: stars.collect(),
            props,
            scene,
            time: 0.0,
            asked: 0,
            shown: 0,
            woke: None,
            calm_since: 0.0,
            rewind: 0.0,
            done: Vec::new(),
            was: Vec::new(),
            you: [you; 2],
            last_time: 0.0,
            busy: 0.0,
            news: String::new(),
        })
    }

    pub fn wake(&mut self) {
        if self.woke.is_none() {
            self.flow.wake();
            self.woke = Some(self.asked);
        }
    }

    /// Seconds since the hole woke.
    fn awake(&self) -> f32 {
        self.woke
            .map_or(-1.0, |tick| self.time - tick as f32 / TICKS)
    }

    fn hole(&self) -> f32 {
        let grown = smooth(self.awake() / 5.0);
        0.35 + (LARGE - 0.35) * grown
    }

    fn show(&mut self, frame: Frame) {
        let undo = frame.changes.into_iter().map(|change| match change {
            Change::Land(patch) => Undo::Land(self.scene.patch_mesh(self.land, Arc::new(patch))),
            Change::Torn(i, mesh) => {
                self.scene.set_mesh(self.props[i].own, *mesh);
                self.props[i].torn = true;
                Undo::Torn(i)
            }
            Change::Thing(i, patch) => {
                let own = self.props[i].own;
                Undo::Thing(i, self.scene.patch_mesh(own, Arc::new(patch)))
            }
        });
        let undo: Vec<Undo> = undo.collect();
        self.shown = frame.tick;
        if self.woke.is_some_and(|woke| frame.tick > woke) {
            self.done.push((frame.tick, undo));
        }
        self.busy = self.busy.max(frame.seconds);
        if frame.work != Work::default() {
            self.news = format!(
                "{} of {} points and {} normals worked out again in {:.0} µs",
                frame.work.points,
                self.points.len(),
                frame.work.normals,
                frame.skinning * 1e6
            );
        }
    }

    fn go_on(&mut self, seconds: f32) {
        self.time += seconds;
        let now = (self.time * TICKS).floor() as i32;
        while self.asked < now + AHEAD {
            self.flow.ask();
            self.asked += 1;
        }
        while self.shown < now {
            let frame = self.flow.take();
            self.show(frame);
        }
    }

    /// Undoes one change after another. Nothing is worked out for this, as every
    /// path can be followed either way.
    fn go_back(&mut self, seconds: f32) {
        let Some(woke) = self.woke else { return };
        self.rewind = (self.rewind + seconds * 6.0).min(9.0);
        let start = woke as f32 / TICKS;
        self.time = (self.time - seconds * self.rewind).max(start);
        while let Some((_, undo)) = self
            .done
            .pop_if(|(tick, _)| *tick as f32 / TICKS > self.time)
        {
            for undo in undo.into_iter().rev() {
                match undo {
                    Undo::Land(patch) => {
                        self.scene.patch_mesh(self.land, Arc::new(patch));
                    }
                    Undo::Torn(i) => self.props[i].torn = false,
                    Undo::Thing(i, patch) => {
                        self.scene.patch_mesh(self.props[i].own, Arc::new(patch));
                    }
                }
            }
        }
        while let Some((_, you)) = self.was.pop_if(|(time, _)| *time >= self.time) {
            self.you[1] = you;
        }
        if self.time <= start {
            self.flow.go_back();
            (self.asked, self.shown) = (woke, woke);
            self.woke = None;
            self.rewind = 0.0;
            self.calm_since = self.time;
            self.was.clear();
            self.news = "None of that happened.".into();
        }
    }

    fn eye(&self, you: &You) -> Vec3 {
        let land = self.scene.mesh(self.land);
        self.ground.at(land, you.place, self.time) + you.up * (EYES + you.high)
    }

    fn walk(&mut self, tick: &Tick) {
        let mut you = self.you[1];
        let look = tick.input.motion("look");
        you.pitch = (you.pitch - look.y).clamp(-1.5, 1.5);
        let land = self.scene.mesh(self.land);
        let bent = self.ground.bent(land, you.place.face, self.time);
        let up = bent.turn * Vec3::Y;
        you.up = (you.up + (up - you.up) * (tick.seconds * 5.0).min(1.0)).normalize_or(up);
        let ahead = Quat::from_axis_angle(you.up, -look.x) * you.ahead;
        you.ahead =
            (ahead - you.up * ahead.dot(you.up)).normalize_or(you.up.any_orthonormal_vector());

        let way = tick.input.axis("move");
        let push = you.ahead * way.y + you.ahead.cross(you.up) * way.x;
        let step = push * SPEED * tick.seconds;
        let new = self.ground.walk(land, you.place, step, self.time);
        let (old_at, new_at) = (self.ground.flat(you.place), self.ground.flat(new));
        let blocked = self.props.iter().any(|p| {
            let wide = p.placed.size * [0.45, 1.0, 2.1][p.placed.shape];
            let far = |at: Vec3| at.with_y(0.0).distance(p.placed.at.with_y(0.0));
            !p.torn && far(new_at) < wide && far(new_at) < far(old_at)
        });
        if !blocked {
            you.place = new;
        }
        if you.high <= 0.0 && tick.input.pressed("jump") {
            you.speed = 9.0;
        }
        you.speed -= 18.0 * tick.seconds;
        you.high += you.speed * tick.seconds;
        if you.high <= 0.0 {
            (you.high, you.speed) = (0.0, 0.0);
        }
        self.you[1] = you;
    }

    fn look(&self, you: &You) -> Vec3 {
        let side = you.ahead.cross(you.up);
        Quat::from_axis_angle(side, you.pitch) * you.ahead
    }

    /// Raises or lowers the ground you look at.
    fn heave(&mut self, by: f64) {
        let you = self.you[1];
        let land = self.scene.mesh(self.land);
        let hit = self
            .ground
            .hit(land, self.eye(&you), self.look(&you), self.time);
        if let Some((place, far)) = hit
            && far < 60.0
            && self.ground.is_whole(land, place.face)
        {
            let corner = place.near.max_position();
            let point = self.points[land.indices[place.face * 3 + corner] as usize];
            self.flow
                .act("Heave", vec![Value::Node(point), Value::Double(by)]);
        }
    }

    pub fn describe(&self) -> String {
        let torn = self.props.iter().filter(|p| p.torn).count();
        let land = self.scene.mesh(self.land);
        let faces = 0..land.indices.len() / 3;
        let left = faces.filter(|&f| !self.ground.is_gone(land, f)).count();
        format!(
            "{:.1} s, awake {:.1}, {left} faces left, {torn} of {} things torn loose, you at {:.1}, \
             busiest tick {:.1} ms; {}",
            self.time,
            self.awake(),
            self.props.len(),
            self.eye(&self.you[1]),
            self.busy * 1e3,
            self.news
        )
    }
}

impl Game for Horizon {
    fn bindings(&self) -> Bindings {
        bindings()
    }

    fn tick(&mut self, tick: &Tick) {
        self.you[0] = self.you[1];
        self.last_time = self.time;
        if self.rewind > 0.0 {
            self.go_back(tick.seconds);
            return;
        }
        self.go_on(tick.seconds);
        self.walk(tick);
        if self.woke.is_some() {
            self.was.push((self.time, self.you[1]));
        }
        if tick.input.pressed("raise") {
            self.heave(1.3);
        }
        if tick.input.pressed("dig") {
            self.heave(-1.3);
        }
        let bored = self.woke.is_none() && self.time > self.calm_since + PATIENCE;
        if tick.input.pressed("wake") || bored {
            self.wake();
        }
        let you = self.you[1];
        let land = self.scene.mesh(self.land);
        let inside = self.eye(&you).distance(CENTRE) < self.hole() * 1.1
            || self.ground.is_gone(land, you.place.face);
        if self.awake() > 0.0 && (inside || self.awake() > 75.0 || tick.input.pressed("again")) {
            self.rewind = 0.01;
            self.news = "Time runs backwards.".into();
        }
    }

    fn view(&mut self, blend: f32) -> (&Scene, Camera) {
        let time = self.last_time + (self.time - self.last_time) * blend;
        let [a, b] = self.you;
        let mut you = b;
        you.up = a.up.lerp(b.up, blend).normalize_or(b.up);
        you.ahead = a.ahead.lerp(b.ahead, blend).normalize_or(b.ahead);
        you.pitch = a.pitch + (b.pitch - a.pitch) * blend;
        you.high = a.high + (b.high - a.high) * blend;
        let land = self.scene.mesh(self.land);
        let feet = [a, b].map(|y| self.ground.at(land, y.place, time));
        let eye = feet[0].lerp(feet[1], blend) + you.up * (EYES + you.high);
        let mut camera = Camera::new(eye, eye + self.look(&you));
        camera.up = you.up;
        camera.fov = 1.2;

        let awake = self.awake();
        let night = smooth((awake - 0.5) / 7.0);
        let mut all = std::mem::take(&mut self.scene.instances);
        let land = self.scene.mesh(self.land);
        all.clear();
        all.push(Instance::new(self.land, Mat4::IDENTITY, 1));
        for (i, prop) in self.props.iter().enumerate() {
            let object = 10 + i as u32;
            if prop.torn {
                all.push(Instance::new(prop.own, Mat4::IDENTITY, object));
                continue;
            }
            let p = &prop.placed;
            let place = Place {
                face: p.face,
                near: Vec3::splat(1.0 / 3.0),
            };
            let bent = self.ground.bent(land, p.face, time);
            let turn = bent.turn * Mat3::from_rotation_y(p.yaw) * (bent.grown * p.size);
            let at = self.ground.at(land, place, time);
            let to = Mat4::from_translation(at) * Mat4::from_mat3(turn);
            all.push(Instance::new(self.shapes[p.shape], to, object));
        }
        if night > 0.0 {
            for (i, star) in self.stars.iter().enumerate() {
                let size = (0.35 + (i % 7) as f32 * 0.09) * night;
                let to = Mat4::from_translation(eye + *star * 260.0)
                    * Mat4::from_scale(Vec3::splat(size));
                all.push(Instance {
                    glow: 1.0,
                    shadow: false,
                    ..Instance::new(self.ball, to, 5)
                });
            }
        }
        let radius = self.hole();
        let text: &[&str] = match self.awake() {
            _ if self.rewind > 0.0 => &["TIME RUNS BACKWARDS."],
            a if a < 0.0 => &[
                "WAKE THE HOLE: E, OR TRIANGLE.",
                "SHAPE THE GROUND: MOUSE BUTTONS, OR R2 AND L2.",
            ],
            a if a > 3.0 && a < 10.0 => &["KEEP WALKING."],
            _ => &[],
        };
        let text = text.iter().map(|line| line.to_string()).collect();
        let scene = &mut self.scene;
        scene.instances = all;
        scene.time = time;
        scene.light = vec3(-0.45, -0.75, -0.4);
        scene.background = Vec3::splat(0.86).lerp(vec3(0.012, 0.012, 0.02), night);
        scene.shadows = Some((Vec3::Y * 20.0, 185.0));
        scene.text = text;
        scene.text_color = Vec3::splat(0.02).lerp(vec3(0.95, 0.9, 0.8), night);
        scene.text_box = Vec4::ZERO;
        scene.hole = Some(Hole {
            position: CENTRE,
            radius,
        });
        scene.lamp_color = vec3(1.0, 0.93, 0.82);
        scene.lamps = vec![Lamp {
            position: CENTRE,
            reach: 1.0 + night * 80.0,
        }];
        (&self.scene, camera)
    }

    fn title(&self) -> Option<String> {
        (!self.news.is_empty()).then(|| format!("Horizon: {}", self.news))
    }
}

fn smooth(part: f32) -> f32 {
    let part = part.clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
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
        .motion(
            "look",
            &[MotionSource::Mouse(0.0025), MotionSource::RightStick(2.6)],
        )
        .action("jump", &[key(KeyCode::Space), pad(PadButton::South)])
        .action(
            "raise",
            &[mouse(MouseButton::Left), pad(PadButton::RightTrigger2)],
        )
        .action(
            "dig",
            &[mouse(MouseButton::Right), pad(PadButton::LeftTrigger2)],
        )
        .action("wake", &[key(KeyCode::KeyE), pad(PadButton::North)])
        .action("again", &[key(KeyCode::KeyR), pad(PadButton::Start)])
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use winter::app::{Config, Script, run_script};

    use super::*;

    fn play(script: &str) -> Horizon {
        let mut game = Horizon::new().unwrap();
        let script = Script::parse(script, &bindings()).unwrap();
        run_script(&mut game, &script, Path::new("."), &Config::default()).unwrap();
        game
    }

    #[test]
    fn everything_can_be_done_with_a_gamepad() {
        assert!(bindings().beyond_gamepads().is_empty());
    }

    #[test]
    fn it_all_goes_back_to_how_it_was() {
        let mut game = play("0 tap wake\n4200 tap again\n4300 end");
        while game.rewind > 0.0 {
            game.go_back(1.0 / 120.0);
        }
        let (land, rest) = (game.scene.mesh(game.land), &game.ground.rest);
        assert_eq!(land.indices[..rest.indices.len()], rest.indices);
        assert!(land.indices[rest.indices.len()..].iter().all(|i| *i == 0));
        for (now, then) in land.vertices.iter().zip(&rest.vertices) {
            assert_eq!(now.position, then.position);
        }
        assert!(game.props.iter().all(|p| !p.torn));
        // And it can happen all over again.
        game.wake();
        for _ in 0..2400 {
            game.go_on(1.0 / 120.0);
        }
        assert!(game.props.iter().any(|p| p.torn), "{}", game.describe());
    }
}
