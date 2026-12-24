//! You, your hands, and where you look from.

use std::{
    collections::{BTreeMap, HashMap},
    f32::consts::TAU,
};

use glam::{Mat4, Quat, Vec2, Vec3, Vec4, vec2, vec3};
use winter::{
    app::{
        AxisSource, Bindings, Button, Game, KeyCode, MotionSource, MouseButton, PadButton, Tick,
    },
    graph::{GraphId, NodeId, Value},
    render::{Camera, Scene},
};

use crate::{
    draw::{Figure, Moving, Now, Pose, Printer, into_globe},
    shapes::{Brush, Shapes},
    world::{
        BED, CANAL, EXIT, EXIT_REACH, Failure, GATES, K, Kind, LAND, LEVER, PLATES, Place, TABLE,
        TRAY, Thing, World, grown,
    },
};

const SPEED: f32 = 5.5;
const HAND_SPEED: f32 = 9.0;
const WIDE: f32 = 0.35;
/// Seconds between one step of the worlds and the next.
const TURN: f32 = 0.1;
/// How long it takes to go into a globe.
const FALL: f32 = 1.5;
/// How long you are carried up before you are out of the glass.
const RISE: f32 = 3.6;
/// How far above your feet a hand is that has you by the tip of your hat.
const GRIP: f32 = 2.92;
/// How many of you hold each other, and how long it takes to see them all.
const SELVES: i32 = 4;
const OUTWARDS: f32 = 15.0;
/// How you see yourself being held: which way you look, and how steeply.
const HELD_VIEW: (f32, f32, f32) = (0.5, 0.2, 4.6);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    Walk,
    /// With an arm in a globe, above a place in it.
    Reach {
        glass: i32,
        over: Vec2,
        high: f32,
        dip: f32,
    },
    /// On the way into a globe.
    Fall {
        glass: i32,
        from: Vec3,
        to: Vec3,
        time: f32,
    },
    /// In your own hand.
    Rise {
        from: Vec3,
        time: f32,
    },
    /// Seeing whose hand that was.
    Outwards {
        time: f32,
    },
    Out {
        time: f32,
    },
}

#[derive(Clone, Copy, Debug)]
struct Eye {
    at: Vec3,
    target: Vec3,
}

pub struct Keepsake {
    world: World,
    scene: Scene,
    printer: Printer,
    poses: HashMap<(GraphId, NodeId), Pose>,
    moving: BTreeMap<GraphId, Moving>,
    /// The worlds you have come through, and by which globe, the last one last.
    outside: Vec<(GraphId, i32)>,
    mode: Mode,
    you: [Vec3; 2],
    /// Where you stand once you are out.
    free: [Vec3; 2],
    facing: f32,
    step: f32,
    yaw: f32,
    pitch: f32,
    eye: [Eye; 2],
    slip: f32,
    lever: f32,
    time: f32,
    turned: f32,
    mark: Option<(GraphId, Vec3, f32)>,
    /// A place to look at, for as long as something happens to it from above.
    watch: (Vec3, f32),
    /// How many times more to point that out.
    lessons: u32,
    /// What just happened, and until when to say so.
    news: (String, f32),
}

fn flat(p: Vec3) -> Vec2 {
    vec2(p.x, p.z)
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// From the frame of someone who is held to that of whoever holds them.
fn held_by() -> Mat4 {
    let mitten = vec3(0.82, 1.42, -0.62);
    Mat4::from_translation(mitten)
        * Mat4::from_rotation_y(0.9)
        * Mat4::from_scale(Vec3::splat(1.0 / K))
        * Mat4::from_translation(Vec3::Y * -GRIP)
}

impl Keepsake {
    pub fn new() -> Result<Self, Failure> {
        let world = World::new()?;
        let mut scene = Scene::default();
        let printer = Printer::new(Shapes::new(&mut scene));
        let at = world.you().at;
        let mut game = Self {
            world,
            scene,
            printer,
            poses: HashMap::new(),
            moving: BTreeMap::new(),
            outside: Vec::new(),
            mode: Mode::Walk,
            you: [at; 2],
            free: [Vec3::ZERO; 2],
            facing: 0.0,
            step: 0.0,
            yaw: 0.0,
            pitch: 0.36,
            eye: [Eye {
                at: Vec3::ZERO,
                target: Vec3::ZERO,
            }; 2],
            slip: 0.0,
            lever: 0.0,
            time: 0.0,
            turned: 0.0,
            mark: None,
            watch: (Vec3::ZERO, 0.0),
            lessons: 5,
            news: (String::new(), 0.0),
        };
        game.settle(0.0, None);
        game.eye = [game.wanted_eye(); 2];
        Ok(game)
    }

    /// Begins further on: with the rock gone, the canal bridged, one gate open or both.
    pub fn skip_to(&mut self, chapter: u32) {
        let chapter = chapter.clamp(1, 5);
        let here = self.world.here();
        let kind = |w: &World, k| {
            w.place()
                .things
                .iter()
                .find(|t| t.kind == k)
                .map(|t| t.body.node)
        };
        if chapter >= 2
            && let Some(rock) = kind(&self.world, Kind::Rock)
        {
            self.world.take_out(0, rock);
            self.world
                .apply_in(here, "Put", &[5.0.into(), 0.0.into(), 7.0.into()]);
        }
        if chapter >= 3
            && let Some(pencil) = kind(&self.world, Kind::Pencil)
        {
            self.world.apply_in(here, "Lift", &[pencil.into()]);
            self.world.apply_at("PutIn", 0, vec3(-1.4, 0.0, 0.0));
            let globe = self.world.place().globe(0).expect("it is there").body.node;
            self.world.apply_in(here, "Lift", &[globe.into()]);
            self.world
                .apply_in(here, "Put", &[(-3.8).into(), 0.0.into(), (-3.6).into()]);
        }
        let start = [
            vec3(1.2, 0.0, 9.4),
            vec3(1.0, 0.0, 6.6),
            vec3(-1.6, 0.0, -2.8),
            vec3(4.6, 0.0, -4.0),
            vec3(7.9, 0.0, -3.7),
        ];
        let twins = [None, None, None, Some(1), Some(2)];
        let at = |v: Vec2| {
            [
                Value::Double(v.x.into()),
                0.0.into(),
                Value::Double(v.y.into()),
            ]
        };
        if let Some(more) = twins[chapter as usize - 1] {
            self.world.apply_at("Print", 0, vec3(TRAY.x, 0.2, TRAY.y));
            for (which, plate) in [(0, 0), (1, 2)].into_iter().take(more) {
                let print = self.world.inside(1);
                let twin = self.world.places[&print]
                    .things
                    .iter()
                    .find(|t| t.kind == Kind::Twin);
                if which == 0
                    && let Some(twin) = twin.map(|t| t.body.node)
                {
                    self.world.apply_at("Enter", 1, Vec3::ZERO);
                    self.world.apply_in(print, "Lift", &[twin.into()]);
                    self.world.apply_at("Enter", 0, Vec3::ZERO);
                }
                if which == 1 {
                    let twin = kind(&self.world, Kind::Twin).expect("it was put down");
                    self.world.apply_in(here, "Lift", &[twin.into()]);
                    let p = PLATES[plate].0;
                    self.world.apply_at("PutIn", 0, vec3(p.x, 0.0, p.y));
                } else {
                    let p = PLATES[plate].0;
                    self.world.apply_in(here, "Put", &at(p));
                    self.world
                        .set_you(vec3(PLATES[1].0.x, 0.0, PLATES[1].0.y), 0.0);
                }
                self.world.apply("Turn", &[]);
            }
            let globe = self.world.place().globe(0).expect("it is there").body.node;
            self.world.apply_in(here, "Lift", &[globe.into()]);
            let to = if more == 2 {
                vec2(10.7, -5.0)
            } else {
                vec2(1.8, -3.9)
            };
            self.world.apply_in(here, "Put", &at(to));
        }
        let you = start[chapter as usize - 1];
        self.world.set_you(you, 0.0);
        self.you = [you; 2];
        self.poses.clear();
        self.settle(0.0, None);
        self.eye = [self.wanted_eye(); 2];
    }

    fn say(&mut self, text: &str) {
        self.news = (text.into(), self.time + 4.5);
    }

    // ---- Where things are

    /// A world as it is seen. Sheep take their time to get to where they are, and
    /// until then they are touched where they walk.
    fn seen(&self, id: GraphId) -> Place {
        let mut place = self.world.places[&id].clone();
        let sheep = |t: &&mut Thing| t.kind == Kind::Sheep && !t.held;
        for sheep in place.things.iter_mut().filter(sheep) {
            if let Some(pose) = self.poses.get(&(id, sheep.body.node)) {
                sheep.body.at = pose.at[1].with_y(sheep.body.at.y);
            }
        }
        place
    }

    fn globe_at(&self, place: GraphId, glass: i32) -> Option<Vec3> {
        let globe = self.world.places[&place].globe(glass)?;
        self.poses.get(&(place, globe.body.node)).map(|p| p.at[1])
    }

    /// The world this one is seen from, and the globe there that shows it, so many
    /// steps out.
    fn outside_of(&self, steps: usize) -> (GraphId, i32) {
        match self.outside.len().checked_sub(steps + 1) {
            Some(i) => self.outside[i],
            // The first world has only itself around it.
            None => (self.world.inside(0), 0),
        }
    }

    /// Where a hand in a globe is, in the world its owner stands in.
    fn hand(&self) -> Option<Vec3> {
        let (glass, inner) = match self.mode {
            Mode::Reach {
                glass, over, high, ..
            } => (glass, vec3(over.x, high, over.y)),
            Mode::Rise { .. } => (0, self.you[1] + Vec3::Y * GRIP),
            _ => return None,
        };
        let globe = self.globe_at(self.world.here(), glass)?;
        Some(into_globe(globe).transform_point3(inner))
    }

    fn figure(&self, blend: f32) -> Figure {
        let mut figure = Figure {
            place: self.world.here(),
            at: self.you[0].lerp(self.you[1], blend),
            yaw: self.facing,
            size: 1.0,
            run: self.world.you().run,
            step: self.step,
            hand: self.hand(),
            carries: self.world.place().held().is_some_and(|t| t.body.level == 0),
        };
        if let Mode::Fall {
            glass,
            from,
            to,
            time,
        } = self.mode
        {
            let t = smooth(time / FALL);
            let globe = self.globe_at(figure.place, glass).unwrap_or(from);
            let to = into_globe(globe).transform_point3(to);
            figure.size = K.powf(-t);
            // As fast as you shrink, so that it looks like falling all the way.
            let near = (1.0 - figure.size) / (1.0 - 1.0 / K);
            let over = globe + Vec3::Y * 3.1;
            let first = from.lerp(over, smooth(near * 1.6));
            figure.at = first.lerp(to, smooth(near * 2.0 - 1.0));
            figure.yaw += t * TAU;
        }
        figure
    }

    /// Lets every thing move on towards where it is. A new one starts from `seed`.
    fn settle(&mut self, seconds: f32, seed: Option<Pose>) {
        let figure = self.figure(1.0);
        let hand = self.hand();
        let mut thumps: f32 = 0.0;
        for (&id, place) in &self.world.places {
            for thing in &place.things {
                let body = thing.body;
                let mut goal = body.at;
                let mut level = body.level as f32;
                if thing.held {
                    level += figure.size.ln() / K.ln();
                    let turn = Quat::from_rotation_y(figure.yaw);
                    goal = match (hand, body.level) {
                        (Some(hand), _) => {
                            hand - Vec3::Y * (thing.kind.height() * K.powf(level) + 0.06)
                        }
                        (None, 0) if thing.kind == Kind::Pencil => {
                            figure.at + turn * vec3(0.0, 1.78, 0.0) * figure.size
                        }
                        (None, 0) => figure.at + Vec3::Y * 1.82 * figure.size,
                        _ => figure.at + turn * vec3(0.42, 0.66, -0.14) * figure.size,
                    };
                }
                let yaw = match thing.kind {
                    Kind::Pencil if thing.held => figure.yaw + 1.3,
                    Kind::Pencil if body.level == 1 => 0.0,
                    Kind::Twin if thing.held && body.level == 0 => figure.yaw,
                    _ => body.yaw,
                };
                let new = seed.unwrap_or(Pose {
                    at: [goal; 2],
                    level,
                    yaw,
                    fall: 0.0,
                    hold: 0.0,
                });
                let pose = self.poses.entry((id, body.node)).or_insert(new);
                pose.at[0] = pose.at[1];
                let at = &mut pose.at[1];
                let rate = |r: f32| 1.0 - (-r * seconds).exp();
                pose.level += (level - pose.level) * rate(14.0 + pose.hold * 60.0);
                let turn = (yaw - pose.yaw + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0;
                pose.yaw += turn * rate(9.0);
                if thing.held {
                    pose.hold += seconds;
                    pose.fall = 0.0;
                    *at = at.lerp(goal, rate(9.0 + pose.hold * 90.0));
                    continue;
                }
                pose.hold = 0.0;
                if thing.kind == Kind::Sheep {
                    let way = (goal - *at).with_y(0.0);
                    let far = 0.8 * grown(body.level) * seconds;
                    if way.length() > far.max(0.02) {
                        *at += way.normalize() * far;
                        pose.yaw = pose.yaw
                            + ((f32::atan2(-way.x, -way.z) - pose.yaw + TAU / 2.0).rem_euclid(TAU)
                                - TAU / 2.0)
                                * rate(4.0);
                    } else {
                        pose.yaw -= turn * rate(9.0);
                    }
                } else {
                    let across = at.lerp(goal, rate(12.0));
                    (at.x, at.z) = (across.x, across.z);
                }
                if at.y > goal.y + 0.001 {
                    pose.fall += 34.0 * seconds;
                    at.y -= pose.fall * seconds;
                    if at.y <= goal.y {
                        thumps = thumps.max(pose.fall * 0.035 * grown(body.level.max(-1)).sqrt());
                        pose.fall = 0.0;
                        at.y = goal.y;
                    }
                } else {
                    at.y += (goal.y - at.y) * rate(12.0);
                }
            }
        }
        if thumps > 0.15 {
            self.slip = self.slip.max(thumps.min(1.6));
        }
        let gone = |(id, node): &(GraphId, NodeId)| {
            let place = self.world.places.get(id);
            place.is_some_and(|p| p.things.iter().any(|t| t.body.node == *node))
        };
        self.poses.retain(|key, _| gone(key));
        for (&id, place) in &self.world.places {
            let moving = self.moving.entry(id).or_insert_with(|| Moving {
                gates: place.open.map(|o| f32::from(u8::from(o))),
                ..Moving::default()
            });
            let ease = |now: &mut f32, goal: bool, rate: f32| {
                let goal = f32::from(u8::from(goal));
                *now += (goal - *now) * (1.0 - (-rate * seconds).exp());
            };
            for (now, open) in moving.gates.iter_mut().zip(place.open) {
                ease(now, open, 3.0);
            }
            for (now, down) in moving.plates.iter_mut().zip(place.down) {
                ease(now, down, 14.0);
            }
        }
    }

    fn pose(&self, place: GraphId, thing: NodeId) -> Option<Pose> {
        self.poses.get(&(place, thing)).copied()
    }

    // ---- What your hands do

    /// The thing on the ground nearest to being in front of you.
    fn within_reach(&self) -> Option<Thing> {
        let front = self.you[1] + Quat::from_rotation_y(self.facing) * Vec3::NEG_Z * 0.5;
        let place = self.seen(self.world.here());
        let far = |t: &Thing| t.flat().distance(flat(front)) - t.radius();
        let all = place.things.iter().filter(|t| !t.held && far(t) < 1.0);
        // What can be lifted comes before what cannot.
        all.min_by(|a, b| {
            let key = |t: &Thing| far(t) + if t.can_be_lifted() { 0.0 } else { 5.0 };
            key(a).total_cmp(&key(b))
        })
        .copied()
    }

    fn near_globe(&self) -> Option<Thing> {
        let place = self.world.place();
        let far = |t: &Thing| t.flat().distance(flat(self.you[1])) - t.radius();
        let globes = place
            .things
            .iter()
            .filter(|t| t.kind == Kind::Globe && !t.held);
        let near = globes.filter(|t| far(t) < 1.5);
        near.min_by(|a, b| far(a).total_cmp(&far(b))).copied()
    }

    fn at_lever(&self) -> bool {
        // In a print your twin stands there, and is what you came for.
        let (place, you) = (self.world.place(), flat(self.you[1]));
        let twin = |t: &Thing| t.kind == Kind::Twin && t.flat().distance(you) < 2.5;
        place.held().is_none() && !place.things.iter().any(twin) && you.distance(LEVER) < 1.5
    }

    fn take_or_put(&mut self) {
        let here = self.world.here();
        if let Some(held) = self.world.place().held().copied() {
            let ahead = Quat::from_rotation_y(self.facing) * Vec3::NEG_Z;
            let mut at = flat(self.you[1] + ahead * (held.radius() + WIDE + 0.25));
            let mut high = 0.0;
            if held.kind == Kind::Globe {
                for (spot, y) in [(TABLE, 0.45), (BED, 0.21)] {
                    if spot.distance(at) < 1.9 {
                        (at, high) = (spot, y);
                    }
                }
            }
            if held.kind == Kind::Twin && held.body.level == 0 {
                let near = PLATES.iter().find(|p| p.2 == 0 && p.0.distance(at) < 1.6);
                at = near.map_or(at, |p| p.0);
            }
            // Small things fit anywhere, and a pencil can lie in the way.
            let wide = if held.body.level < 0 || held.kind == Kind::Pencil {
                0.1
            } else {
                held.radius() - 0.1
            };
            let (place, you) = (self.seen(here), flat(self.you[1]));
            let near = (0..70).map(|k| at + Vec2::from_angle(k as f32 * 2.4) * k as f32 * 0.025);
            let mut free =
                near.filter(|p| place.blocked(*p, wide) <= 0.0 && p.distance(you) > wide + WIDE);
            let Some(at) = free.next() else {
                self.say("THERE IS NO ROOM FOR IT HERE.");
                return;
            };
            let [x, z] = at.to_array().map(|v| Value::Double(v.into()));
            self.world.apply_in(here, "Put", &[x, high.into(), z]);
        } else if self.at_lever() {
            self.print();
        } else if let Some(thing) = self.within_reach() {
            if thing.can_be_lifted() {
                self.world.apply_in(here, "Lift", &[thing.body.node.into()]);
            } else {
                self.say(&format!(
                    "THIS {} IS FAR TOO BIG TO LIFT. THE ONE IN THE GLOBE IS NOT.",
                    thing.kind.name()
                ));
            }
        }
    }

    fn print(&mut self) {
        let place = self.seen(self.world.here());
        let globe = |at: Vec2| {
            let mut all = place.things.iter();
            all.find(|t| t.kind == Kind::Globe && !t.held && t.flat().distance(at) < 0.5)
        };
        let Some(original) = globe(BED).map(|t| t.glass) else {
            self.say("PUT A GLOBE ON THE BED OF THE PRESS FIRST.");
            return;
        };
        if place.blocked(TRAY, 1.3) > 0.0 {
            self.say("THE LAST PRINT IS STILL IN THE TRAY.");
        } else if !self.world.can_print() {
            self.say("THE PRESS HAS RUN OUT OF INK.");
        } else {
            self.world
                .apply_at("Print", original, vec3(TRAY.x, 0.21, TRAY.y));
            // All in it is just where it was in the first.
            let (from, print) = (
                self.world.inside(original),
                self.world.glasses.len() as i32 - 1,
            );
            let print = self.world.inside(print);
            let same = self.poses.iter().filter(|(key, _)| key.0 == from);
            let same: Vec<_> = same.map(|(key, pose)| ((print, key.1), *pose)).collect();
            self.poses.extend(same);
            let at = vec3(TRAY.x + 0.4, 1.3, TRAY.y - 2.6);
            self.settle(
                0.0,
                Some(Pose {
                    at: [at; 2],
                    level: 0.0,
                    yaw: 0.0,
                    fall: 0.0,
                    hold: 0.0,
                }),
            );
            (self.lever, self.slip) = (1.0, 1.8);
            self.say("A PRINT: THE SAME WORLD, BUT FROM NOW ON IT GOES ITS OWN WAY.");
        }
    }

    /// What a hand over a place in a globe would close on. No thing at the end is you.
    fn under(&self, glass: i32, over: Vec2) -> Option<(Vec3, f32, Option<Thing>)> {
        let place = self.seen(self.world.inside(glass));
        let far = |at: Vec2, r: f32| at.distance(over) - r * 0.7;
        let things = place
            .things
            .iter()
            .filter(|t| !t.held && t.kind != Kind::Globe && t.body.level >= 0);
        let things = things.map(|t| {
            (
                far(t.flat(), t.radius()),
                t.body.at,
                t.radius().max(0.7),
                Some(*t),
            )
        });
        let you = place.you.map(|y| (far(flat(y.at), 0.6), y.at, 0.7, None));
        let near = things.chain(you).filter(|t| t.0 < 1.1);
        let best = near.min_by(|a, b| a.0.total_cmp(&b.0));
        best.map(|(_, at, r, thing)| (at, r, thing))
    }

    /// Where something let go of over a place in a globe would come to rest.
    fn landing(&self, glass: i32, over: Vec2, held: &Thing) -> Result<Vec2, &'static str> {
        let place = self.seen(self.world.inside(glass));
        let level = held.body.level + 1;
        let r = held.kind.radius() * grown(level);
        let mut at = over;
        if held.kind == Kind::Twin {
            let near = PLATES
                .iter()
                .find(|p| p.2 == level && p.0.distance(at) < p.1 + 1.6);
            at = near.map_or(at, |p| p.0);
        }
        if held.kind == Kind::Pencil && level == 1 {
            if at.y.abs() < 3.4 {
                at.y = 0.0;
            }
        } else if at.y.abs() < CANAL + r.min(0.6) {
            return Err("IT WOULD FALL INTO THE CANAL.");
        }
        let clear = |p: Vec2, room: f32| p.distance(at) > r + room;
        let globes = place
            .things
            .iter()
            .filter(|t| t.kind == Kind::Globe && !t.held);
        if !globes.map(|t| t.flat()).all(|p| clear(p, 1.3)) {
            return Err("NOT ON THE GLOBE.");
        }
        if place.you.is_some_and(|y| !clear(flat(y.at), WIDE)) && held.kind != Kind::Pencil {
            return Err("NOT ON YOURSELF. LOOK UP.");
        }
        if at.length() > LAND - 1.0 || (level < 1 && place.blocked(at, 0.1) > 0.0) {
            return Err("THERE IS NO ROOM FOR IT THERE.");
        }
        Ok(at)
    }

    fn reach(&mut self, tick: &Tick, glass: i32, over: Vec2, high: f32, dip: f32) {
        if tick.input.pressed("reach") || tick.input.pressed("back") {
            self.mode = Mode::Walk;
            return;
        }
        // Your hand waits while you watch what it does out here.
        self.watch.1 -= tick.seconds;
        let way = if self.watch.1 > 0.0 {
            Vec2::ZERO
        } else {
            tick.input.axis("move")
        };
        let push = Quat::from_rotation_y(self.yaw) * vec3(way.x, 0.0, -way.y);
        let over = (over + flat(push) * HAND_SPEED * tick.seconds).clamp_length_max(LAND - 1.5);
        let held = self.world.place().held().copied();
        let under = self.under(glass, over);
        let id = self.world.inside(glass);
        self.mark = match held {
            Some(held) => self
                .landing(glass, over, &held)
                .ok()
                .map(|p| (id, vec3(p.x, 0.0, p.y), (held.radius() * K).clamp(0.6, 2.6))),
            None => under.map(|u| (id, u.0, u.1 + 0.35)),
        };
        let mut dip = (dip - tick.seconds).max(0.0);
        let mut goal = held.map_or(6.0, |t| (t.height() * K + 3.0).max(6.0));
        if dip > 0.0 {
            goal = 2.0;
        }
        if self.watch.1 > 0.0 {
            goal += 3.0;
        } else if tick.input.pressed("act") {
            let globe = self
                .globe_at(self.world.here(), glass)
                .expect("your arm is in it");
            let out = into_globe(globe);
            if let Some(held) = held {
                match self.landing(glass, over, &held) {
                    Err(why) => self.say(why),
                    Ok(at) => {
                        let pose = self
                            .pose(self.world.here(), held.body.node)
                            .expect("it is held");
                        let from = out.inverse().transform_point3(pose.at[1]);
                        self.world.apply_at("PutIn", glass, vec3(at.x, 0.0, at.y));
                        self.settle(
                            0.0,
                            Some(Pose {
                                at: [from; 2],
                                level: pose.level + 1.0,
                                // A little toss, so that there is time to look up.
                                fall: -11.0,
                                hold: 0.0,
                                ..pose
                            }),
                        );
                        self.point_out(id, at, held.height() * K);
                    }
                }
            } else {
                match under {
                    None => dip = 0.2,
                    Some((_, _, Some(thing))) => {
                        let pose = self.pose(id, thing.body.node).expect("it is there");
                        let from = out.transform_point3(pose.at[1]);
                        self.world.take_out(glass, thing.body.node);
                        self.settle(
                            0.0,
                            Some(Pose {
                                at: [from; 2],
                                level: pose.level - 1.0,
                                fall: 0.0,
                                hold: 0.0,
                                ..pose
                            }),
                        );
                        self.slip = self.slip.max(0.7);
                        self.point_out(id, thing.flat(), thing.height());
                    }
                    Some((_, _, None)) => {
                        // It is you down there. From here on it is you up there, too.
                        if self.world.lift_yourself(glass) {
                            self.outside.clear();
                            self.slip = 2.0;
                            self.mark = None;
                            self.mode = Mode::Rise {
                                from: self.you[1],
                                time: 0.0,
                            };
                            return;
                        }
                        self.slip = 1.0;
                        self.say("THAT IS YOU. YOU FEEL A HAND ON YOUR HAT. NOT HERE, NOT YET.");
                    }
                }
            }
        }
        let high = high + (goal - high) * (1.0 - (-9.0 * tick.seconds).exp());
        self.mode = Mode::Reach {
            glass,
            over,
            high,
            dip,
        };
    }

    /// Shows what a hand in a globe has just done to the world around you.
    fn point_out(&mut self, place: GraphId, at: Vec2, high: f32) {
        if place == self.world.here() && self.lessons > 0 {
            self.lessons -= 1;
            self.watch = (vec3(at.x, high * 0.35, at.y), 2.1);
        }
    }

    /// The nearest place to one where you can stand.
    fn footing(place: &Place, at: Vec3) -> Vec3 {
        let p = flat(at);
        let rings = (0..60).map(|k| p + Vec2::from_angle(k as f32 * 2.4) * k as f32 * 0.09);
        let mut free = rings.filter(|p| place.blocked(*p, WIDE) <= 0.0);
        let p = free.next().unwrap_or(p);
        vec3(p.x, place.floor(p), p.y)
    }

    fn walk(&mut self, tick: &Tick) {
        let way = tick.input.axis("move");
        let push = Quat::from_rotation_y(self.yaw) * vec3(way.x, 0.0, -way.y);
        let place = self.seen(self.world.here());
        let mut at = self.you[1];
        if push.length() > 0.1 {
            self.facing = f32::atan2(-push.x, -push.z);
            self.step += push.length() * tick.seconds * 13.0;
        } else {
            self.step = 0.0;
        }
        for part in [vec2(push.x, 0.0), vec2(0.0, push.z)] {
            let to = flat(at) + part * SPEED * tick.seconds;
            if place.blocked(to, WIDE) <= place.blocked(flat(at), WIDE).max(1e-5) {
                (at.x, at.z) = (to.x, to.y);
            }
        }
        let floor = place.floor(flat(at));
        at.y += (floor - at.y) * (1.0 - (-14.0 * tick.seconds).exp());
        self.you[1] = at;
        self.world.set_you(at, self.facing);
    }

    fn act(&mut self, tick: &Tick) {
        let held = self.world.place().held().copied();
        let near = self.near_globe();
        self.mark = None;
        if held.is_none()
            && !self.at_lever()
            && let Some(thing) = self.within_reach().filter(Thing::can_be_lifted)
        {
            self.mark = Some((
                self.world.here(),
                thing.body.at,
                thing.radius().max(0.25) + 0.15,
            ));
        }
        if tick.input.pressed("act") {
            self.take_or_put();
        } else if tick.input.pressed("reach") || tick.input.pressed("enter") {
            let full = held.is_some_and(|t| t.kind == Kind::Globe);
            let Some(globe) = near else {
                self.say(if full {
                    "PUT THE GLOBE DOWN FIRST."
                } else {
                    "THERE IS NO GLOBE HERE TO REACH INTO."
                });
                return;
            };
            let id = self.world.inside(globe.glass);
            if full {
                self.say("A GLOBE CANNOT GO INTO A GLOBE. PUT THIS ONE DOWN FIRST.");
            } else if tick.input.pressed("reach") {
                // From here on, all that matters is that this is where you are.
                if id == self.world.here() {
                    self.outside.clear();
                }
                let over = flat(self.you[1]).clamp_length_max(LAND - 1.5);
                self.watch.1 = 0.0;
                self.mode = Mode::Reach {
                    glass: globe.glass,
                    over,
                    high: 9.0,
                    dip: 0.0,
                };
            } else {
                let to = Self::footing(&self.seen(id), self.you[1]);
                self.mode = Mode::Fall {
                    glass: globe.glass,
                    from: self.you[1],
                    to,
                    time: 0.0,
                };
            }
        }
    }

    fn arrive(&mut self, glass: i32, to: Vec3) {
        let (old, was) = (self.world.here(), self.world.you());
        let globe = self.globe_at(old, glass).expect("you are in it");
        let inwards = into_globe(globe).inverse();
        let held = self
            .world
            .place()
            .held()
            .and_then(|t| self.pose(old, t.body.node));
        self.world.apply_at("Enter", glass, to);
        self.outside.push((old, glass));
        if self.outside.len() > 6 {
            self.outside.remove(0);
        }
        self.you = [to; 2];
        self.facing = was.yaw;
        self.world.set_you(to, self.facing);
        for eye in &mut self.eye {
            eye.at = inwards.transform_point3(eye.at);
            eye.target = inwards.transform_point3(eye.target);
        }
        self.mode = Mode::Walk;
        let seed = held.map(|p| Pose {
            at: [inwards.transform_point3(p.at[1]); 2],
            level: p.level + 1.0,
            ..p
        });
        self.settle(0.0, seed);
        self.slip = 1.0;
        self.news.1 = 0.0;
    }

    // ---- Where you look from

    fn way_back(yaw: f32, pitch: f32) -> Vec3 {
        Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch) * Vec3::Z
    }

    fn wanted_eye(&self) -> Eye {
        let f = self.figure(1.0);
        let around = |target: Vec3, pitch: f32, far: f32| Eye {
            target,
            at: target + Self::way_back(self.yaw, pitch) * far,
        };
        match self.mode {
            Mode::Reach { .. } if self.watch.1 > 0.0 => {
                let between = f.at.lerp(self.watch.0, 0.6);
                around(
                    between + Vec3::Y * 3.5,
                    0.10 - self.watch.0.y * 0.02,
                    13.0 + self.watch.0.y,
                )
            }
            Mode::Reach { glass, over, .. } => {
                let globe = self.globe_at(f.place, glass).unwrap_or(f.at);
                let look = vec3(over.x * 0.6, 2.6, over.y * 0.6);
                around(
                    into_globe(globe).transform_point3(look),
                    (self.pitch + 0.2).clamp(0.4, 1.2),
                    2.7,
                )
            }
            Mode::Rise { time, .. } => {
                let t = smooth(time / RISE);
                around(
                    f.at + Vec3::Y * (1.2 + t * 1.2),
                    0.30 - t * 0.62,
                    6.5 + t * 1.5,
                )
            }
            Mode::Out { time } => {
                // Up and back, until you see the whole sheet with its name on it.
                let t = smooth((time - 1.0) / 6.0);
                let sheet = vec3(0.0, 0.0, -2.9);
                around(
                    (self.free[1] + Vec3::Y * 1.1).lerp(self.free[1] * 0.35 + sheet, t),
                    self.pitch,
                    HELD_VIEW.2 + t * 10.4,
                )
            }
            _ => {
                let mut target = f.at + Vec3::Y * 1.5 * f.size;
                // Look a little ahead, so that there is less behind you.
                target += Quat::from_rotation_y(self.yaw) * Vec3::NEG_Z * 0.8 * f.size;
                around(target, self.pitch, 7.6 * f.size)
            }
        }
    }

    /// Those who hold each other: how far out you have come to look, the nearest of
    /// them, and an eye in the frame of that one. Going out by one leaves the picture
    /// as it was, so it could go on for ever.
    fn outwards(time: f32) -> (f32, i32, Eye) {
        let s = smooth(time / OUTWARDS) * SELVES as f32;
        let near = (s.floor() as i32).min(SELVES);
        let part = s - near as f32;
        let hold = held_by();
        // The one point that is in the same place for all of them.
        let still = (0..12).fold(Vec3::ZERO, |p, _| hold.transform_point3(p));
        let grow = K.powf(part);
        let turn = Quat::from_rotation_y(-0.9 * part);
        let (yaw, pitch, far) = HELD_VIEW;
        let target = Vec3::Y * 1.1 - still;
        let eye = target + Self::way_back(yaw, pitch) * far;
        let place = |v: Vec3| still + turn * v * grow;
        (
            s,
            near,
            Eye {
                at: place(eye),
                target: place(target),
            },
        )
    }

    // ---- What to say

    fn hint(&self) -> [&'static str; 2] {
        let place = self.world.place();
        let held = place.held();
        let holds = |k| held.is_some_and(|t| t.kind == k);
        let you = self.you[1];
        let near = self.near_globe().is_some();
        if self.world.here() != self.world.inside(0) {
            return if holds(Kind::Twin) {
                [
                    "NOW THE WAY HOME: THE GLOBE IN THIS PRINT STILL SHOWS YOUR OWN WORLD.",
                    "GO INTO IT WITH TRIANGLE OR F.",
                ]
            } else {
                [
                    "THIS IS THE PRINT. IT IS STILL THE MOMENT THE LEVER FELL, AND THERE YOU STAND.",
                    "PICK YOUR TWIN UP: CROSS OR E.",
                ]
            };
        }
        let rock = place.things.iter().any(|t| {
            t.kind == Kind::Rock
                && t.body.level == 0
                && !t.held
                && t.flat().distance(vec2(3.0, 4.3)) < 2.4
        });
        let bridge = place
            .things
            .iter()
            .any(|t| t.kind == Kind::Pencil && t.body.level == 1 && t.body.at.z.abs() < 1.0);
        let south = you.z > 0.0;
        if south && rock && !bridge {
            return if holds(Kind::Globe) {
                [
                    "THE GIANT OUTSIDE HOLDS A GLOBE TOO. YOU ARE IN IT.",
                    "PUT IT DOWN: CROSS OR E.",
                ]
            } else if near {
                [
                    "THE WORLD IN THIS GLOBE IS THE ONE YOU ARE IN. A ROCK IS IN THE WAY IN BOTH.",
                    "REACH IN: SQUARE OR Q.",
                ]
            } else {
                [
                    "YOU LIVE IN A SNOW GLOBE. FIND THE WAY OUT.",
                    "A GLOBE STANDS ON THE TABLE. GO AND LOOK.",
                ]
            };
        }
        if south && !bridge {
            return if holds(Kind::Pencil) {
                [
                    "PUT IT DOWN IN THE GLOBE, ACROSS THE CANAL, AND SEE WHAT COMES DOWN HERE.",
                    "REACH IN WITH SQUARE OR Q. IT GROWS NINE TIMES.",
                ]
            } else if held.is_some_and(|t| t.kind == Kind::Rock) {
                [
                    "THE ROCK IS A PEBBLE NOW, AND THE WAY IS OPEN.",
                    "PUT IT DOWN ANYWHERE WITH CROSS OR E. NOT IN THE GLOBE.",
                ]
            } else {
                [
                    "THE CANAL IS TOO WIDE. BEHIND THE HEDGE LIES A PENCIL.",
                    "BRING IT TO THE GLOBE.",
                ]
            };
        }
        if !place.open[0] && (south || you.x < GATES[0].x) {
            let globe = place.globe(0).is_some_and(|t| t.held || t.body.at.z < 0.0);
            return if !globe {
                [
                    "THE PENCIL IS A BRIDGE. TAKE THE GLOBE ACROSS WITH YOU.",
                    "LIFT IT WITH CROSS OR E, AND WATCH THE SKY.",
                ]
            } else if holds(Kind::Twin)
                || place
                    .things
                    .iter()
                    .any(|t| t.kind == Kind::Twin && t.body.level == 0)
            {
                [
                    "TWO OF YOU, TWO PLATES.",
                    "PUT YOUR TWIN ON ONE AND STAND ON THE OTHER.",
                ]
            } else if self.world.glasses.len() > 1 {
                [
                    "YOU WERE IN THAT WORLD WHEN IT WAS PRINTED. SO YOU ARE THERE, TOO.",
                    "GO INTO THE PRINT IN THE YELLOW TRAY: TRIANGLE OR F.",
                ]
            } else {
                [
                    "THIS GATE OPENS FOR TWO, AND THERE IS ONE OF YOU. THE PRESS COPIES GLOBES.",
                    "PUT THE GLOBE ON ITS BLUE BED, THEN PULL THE LEVER.",
                ]
            };
        }
        if !place.open[1] && (south || you.x < GATES[1].x) {
            return [
                "THIS PLATE WANTS SOMEONE WITH FAR BIGGER FEET.",
                "WHAT YOU PUT INTO THE GLOBE GROWS. BRING THE GLOBE, AND YOUR TWIN.",
            ];
        }
        if place
            .globe(0)
            .is_some_and(|t| t.held || t.flat().distance(EXIT) > 4.2)
        {
            return [
                "THE EXIT IS UP. IT IS A LONG WAY UP.",
                "BRING YOUR GLOBE HERE.",
            ];
        }
        match self.mode {
            _ if flat(you).distance(EXIT) > EXIT_REACH - 0.2 => [
                "THE EXIT IS UP. SOMEONE WOULD HAVE TO LIFT YOU OUT.",
                "PUT THE GLOBE BESIDE THE EXIT AND STAND ON THE STEPS.",
            ],
            Mode::Reach { .. } => ["THERE YOU ARE.", "PICK YOURSELF UP."],
            _ => [
                "WHO COULD LIFT YOU OUT OF HERE.",
                "SOMEONE OUTSIDE, WITH A HAND IN THIS GLOBE: SQUARE OR Q.",
            ],
        }
    }

    fn text(&self) -> Vec<String> {
        let lines = |all: &[&str]| all.iter().map(|l| l.to_string()).collect();
        match self.mode {
            Mode::Rise { .. } => return lines(&["YOU LIFT YOURSELF OUT."]),
            Mode::Fall { .. } => return lines(&["", "", ""]),
            Mode::Outwards { time } => {
                let said = [
                    "SO THAT WAS YOU.",
                    "AND WHO IS HOLDING YOU.",
                    "YOU ARE.",
                    "AND YOU.",
                    "ALL THE WAY OUT.",
                ];
                let (s, _, _) = Self::outwards(time);
                return lines(&[said[(s as usize).min(4)]]);
            }
            Mode::Out { time } => {
                return if time < 3.0 {
                    lines(&["YOU ARE OUT."])
                } else {
                    lines(&[
                        "YOU ARE OUT. KEEP THIS ONE SAFE.",
                        "START AGAIN: OPTIONS OR R.",
                    ])
                };
            }
            _ => {}
        }
        let mut all: Vec<String> = lines(&self.hint());
        if self.news.1 > self.time {
            all[0].clone_from(&self.news.0);
        }
        let held = self.world.place().held();
        all.push(match self.mode {
            Mode::Reach { .. } if held.is_some() => {
                "LET GO: CROSS OR E     TAKE YOUR ARM OUT: SQUARE OR Q".into()
            }
            Mode::Reach { .. } => "GRASP: CROSS OR E     TAKE YOUR ARM OUT: SQUARE OR Q".into(),
            _ => {
                let mut can = Vec::new();
                match held {
                    Some(t) => can.push(format!("PUT THE {} DOWN: CROSS OR E", t.kind.name())),
                    None if self.at_lever() => can.push("PULL THE LEVER: CROSS OR E".into()),
                    None => {
                        if let Some(t) = self.within_reach().filter(Thing::can_be_lifted) {
                            can.push(format!("LIFT THE {}: CROSS OR E", t.kind.name()));
                        }
                    }
                }
                if self.near_globe().is_some() && !held.is_some_and(|t| t.kind == Kind::Globe) {
                    can.push("REACH IN: SQUARE OR Q".into());
                    can.push("GO IN: TRIANGLE OR F".into());
                }
                can.join("     ")
            }
        });
        all
    }

    pub fn describe(&self) -> String {
        let place = self.world.place();
        let held = place.held().map(|t| (t.kind, t.body.level));
        format!(
            "{:.1} s, {:?}, at {:.1}, in print {}, holding {held:?}, {} worlds, gates {:?}, plates {:?}, lifted {}",
            self.time,
            self.mode,
            self.you[1],
            place.run,
            self.world.glasses.len(),
            place.open,
            place.down,
            place.lifted
        )
    }

    #[cfg(test)]
    fn is_out(&self) -> bool {
        matches!(self.mode, Mode::Out { .. })
    }
}

impl Game for Keepsake {
    fn bindings(&self) -> Bindings {
        bindings()
    }

    fn tick(&mut self, tick: &Tick) {
        if tick.input.pressed("again")
            && let Ok(new) = Self::new()
        {
            *self = new;
            return;
        }
        self.time += tick.seconds;
        self.slip *= (-4.2 * tick.seconds).exp();
        self.lever *= (-2.2 * tick.seconds).exp();
        let look = tick.input.motion("look");
        self.yaw -= look.x;
        self.pitch = (self.pitch - look.y).clamp(-0.15, 1.35);
        self.you[0] = self.you[1];
        self.free[0] = self.free[1];
        self.eye[0] = self.eye[1];
        match self.mode {
            Mode::Walk => {
                self.walk(tick);
                self.act(tick);
            }
            Mode::Reach {
                glass,
                over,
                high,
                dip,
            } => self.reach(tick, glass, over, high, dip),
            Mode::Fall {
                glass,
                from,
                to,
                time,
            } => {
                self.mark = None;
                let time = time + tick.seconds;
                self.mode = Mode::Fall {
                    glass,
                    from,
                    to,
                    time,
                };
                if time >= FALL {
                    self.settle(tick.seconds, None);
                    self.arrive(glass, to);
                }
            }
            Mode::Rise { from, time } => {
                let time = time + tick.seconds;
                self.mode = Mode::Rise { from, time };
                let t = (time - 0.5).max(0.0) / (RISE - 0.5);
                self.you[1] = from + Vec3::Y * 11.5 * t * t;
                self.world.set_you(self.you[1], self.facing);
                if time > RISE {
                    self.mode = Mode::Outwards { time: 0.0 };
                    self.slip = 3.0;
                }
            }
            Mode::Outwards { time } => {
                let time = time + tick.seconds;
                self.mode = Mode::Outwards { time };
                if time >= OUTWARDS {
                    self.mode = Mode::Out { time: 0.0 };
                    (self.yaw, self.pitch, _) = HELD_VIEW;
                    self.facing = 0.0;
                    self.free = [Vec3::ZERO; 2];
                    self.eye = [self.wanted_eye(); 2];
                }
            }
            Mode::Out { time } => {
                self.mode = Mode::Out {
                    time: time + tick.seconds,
                };
                if (1.0..7.0).contains(&time) {
                    let part = 1.0 - (-1.1 * tick.seconds).exp();
                    self.yaw -= self.yaw * part;
                    self.pitch += (0.68 - self.pitch) * part;
                }
                let way = tick.input.axis("move");
                let push = Quat::from_rotation_y(self.yaw) * vec3(way.x, 0.0, -way.y);
                self.step = if push.length() > 0.1 {
                    self.facing = f32::atan2(-push.x, -push.z);
                    self.step + push.length() * tick.seconds * 13.0
                } else {
                    0.0
                };
                let to = self.free[1] + push * SPEED * tick.seconds;
                let to = vec3(to.x.clamp(-12.8, 12.8), 0.0, to.z.clamp(-10.8, 8.8));
                let far = |p: Vec3| p.distance(ASIDE);
                if far(to) > 1.9 || far(to) > far(self.free[1]) {
                    self.free[1] = to;
                }
            }
        }
        self.turned += tick.seconds;
        if self.turned > TURN {
            self.turned -= TURN;
            let open = self.world.place().open;
            self.world.apply("Turn", &[]);
            if self.world.place().open != open {
                self.slip = 1.4;
                self.say("THE GATE IS OPEN.");
            }
        }
        self.settle(tick.seconds, None);
        let wanted = self.wanted_eye();
        let quick = match self.mode {
            Mode::Fall { .. } => 30.0,
            Mode::Reach { .. } | Mode::Rise { .. } => 5.0,
            _ => 9.0,
        };
        let part = 1.0 - (-quick * tick.seconds).exp();
        self.eye[1].at = self.eye[0].at.lerp(wanted.at, part);
        self.eye[1].target = self.eye[0].target.lerp(wanted.target, part);
    }

    fn view(&mut self, blend: f32) -> (&Scene, Camera) {
        let figure = self.figure(blend);
        let (a, b) = (self.eye[0], self.eye[1]);
        let mut eye = Eye {
            at: a.at.lerp(b.at, blend),
            target: a.target.lerp(b.target, blend),
        };
        let mut size = figure.size;
        let mut out = 0.0;
        if let Mode::Outwards { time } = self.mode {
            (out, _, eye) = Self::outwards(time);
            size = K.powf(out.fract());
        }
        // The page shakes when something heavy lands on it.
        let shake = self.slip * self.slip * 0.03 * size;
        let jolt = vec3(
            (self.time * 71.0).sin(),
            (self.time * 83.0).cos(),
            (self.time * 97.0).sin(),
        ) * shake;
        eye.at += jolt;
        eye.target += jolt * 0.7;
        let mut camera = Camera::new(eye.at, eye.target);
        camera.near = 0.03 * size;
        let sharp = 900.0 / (camera.fov * 0.5).tan() * 0.5;
        let spare = std::mem::take(&mut self.scene.instances);
        let mut brush = Brush::new(spare, eye.at, sharp, &self.printer.shapes);
        let alone = matches!(self.mode, Mode::Outwards { .. } | Mode::Out { .. });
        let now = Now {
            world: &self.world,
            poses: &self.poses,
            moving: &self.moving,
            figure: (!alone).then_some(figure),
            leaning: matches!(self.mode, Mode::Reach { .. }) && self.watch.1 <= 0.0,
            mark: self.mark,
            lever: self.lever,
            blend,
            time: self.time,
        };
        let here = self.world.here();
        let mut run = self.world.place().run;
        let shadows = match self.mode {
            Mode::Outwards { .. } => {
                let near = (out.floor() as i32).min(SELVES);
                run = near;
                self.draw_selves(&mut brush, &now, near);
                (Vec3::Y * 0.5, 4.0)
            }
            Mode::Out { .. } => {
                let you = self.free[0].lerp(self.free[1], blend);
                self.draw_free(&mut brush, &now, you);
                (vec3(0.0, 0.0, -1.0), 16.0)
            }
            _ => {
                self.printer
                    .world(&mut brush, &now, here, Mat4::IDENTITY, 3, None);
                let mut m = Mat4::IDENTITY;
                for steps in 0..2 {
                    let (place, glass) = self.outside_of(steps);
                    let Some(at) = self.globe_at(place, glass) else {
                        break;
                    };
                    m *= into_globe(at).inverse();
                    self.printer
                        .world(&mut brush, &now, place, m, 1, Some(glass));
                }
                match self.mode {
                    Mode::Reach { glass, .. } if self.watch.1 <= 0.0 => (
                        self.globe_at(here, glass).unwrap_or_default() + Vec3::Y,
                        2.6,
                    ),
                    _ => (vec3(0.0, 3.0, 0.0), 18.0),
                }
            }
        };
        let sky = |[p, t, y]: [f32; 3]| match run.rem_euclid(4) {
            0 => Vec4::new(p, t, y, 0.0),
            1 => Vec4::new(t, p, y, 0.0),
            2 => Vec4::new(y, t, p, 0.0),
            _ => Vec4::new(t, y, p, 0.0),
        };
        let text = self.text();
        let scene = &mut self.scene;
        scene.instances = brush.out;
        scene.light = vec3(-0.55, -0.85, -0.5);
        scene.time = self.time;
        scene.shadows = Some(shadows);
        scene.tune = [
            Vec4::new(self.slip, 1.0 / size, 0.0, 0.0),
            sky([0.62, 0.0, 0.42]),
            sky([0.0, 0.34, 0.0]),
            Vec4::ZERO,
        ];
        scene.text = text;
        scene.text_color = vec3(0.030, 0.040, 0.215);
        scene.text_box = vec3(0.89, 0.85, 0.75).extend(1.0);
        (&self.scene, camera)
    }
}

/// Where the globe you came out of stands, beside you.
const ASIDE: Vec3 = vec3(-2.6, 0.0, -0.9);

impl Keepsake {
    /// Each of them held by the next, and each beside the globe they lifted that one
    /// out of. All of those globes are one and the same.
    fn draw_selves(&self, b: &mut Brush, now: &Now, near: i32) {
        let hold = held_by();
        for k in -2..=3 {
            let which = near + k;
            if which > SELVES {
                break;
            }
            let m = if k >= 0 {
                (0..k).fold(Mat4::IDENTITY, |m, _| m * hold.inverse())
            } else {
                (0..-k).fold(Mat4::IDENTITY, |m, _| m * hold)
            };
            self.draw_self(
                b,
                now,
                m,
                SELVES - which,
                self.time * 1.7 + which as f32,
                which == SELVES,
            );
            if which == SELVES {
                self.printer.sheet(b, m);
            }
        }
    }

    fn draw_self(&self, b: &mut Brush, now: &Now, m: Mat4, run: i32, dangle: f32, stands: bool) {
        let hand = held_by().transform_point3(Vec3::Y * GRIP);
        let swing = if stands { 0.0 } else { dangle.sin() * 0.7 };
        self.printer
            .person(b, m, run, swing, [vec3(-0.5, 0.75, -0.1), hand], false);
        self.printer
            .globe(b, now, m * Mat4::from_translation(ASIDE), 0, 2, None);
    }

    fn draw_free(&self, b: &mut Brush, now: &Now, you: Vec3) {
        self.printer.sheet(b, Mat4::IDENTITY);
        let to = Mat4::from_translation(you) * Mat4::from_rotation_y(self.facing);
        let hand = held_by().transform_point3(Vec3::Y * GRIP);
        self.printer
            .person(b, to, 0, self.step, [vec3(-0.45, 0.68, 0.0), hand], false);
        let mut m = to;
        for k in 1..3 {
            m *= held_by();
            self.printer.person(
                b,
                m,
                k,
                self.time.sin(),
                [vec3(-0.5, 0.75, -0.1), hand],
                false,
            );
        }
        self.printer
            .globe(b, now, Mat4::from_translation(ASIDE), 0, 3, None);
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
        .motion(
            "look",
            &[MotionSource::Mouse(0.0025), MotionSource::RightStick(2.4)],
        )
        .action(
            "act",
            &[
                key(KeyCode::KeyE),
                key(KeyCode::Space),
                mouse(MouseButton::Left),
                pad(PadButton::South),
            ],
        )
        .action(
            "reach",
            &[
                key(KeyCode::KeyQ),
                mouse(MouseButton::Right),
                pad(PadButton::West),
            ],
        )
        .action("enter", &[key(KeyCode::KeyF), pad(PadButton::North)])
        .action("back", &[key(KeyCode::Backspace), pad(PadButton::East)])
        .action("again", &[key(KeyCode::KeyR), pad(PadButton::Start)])
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use winter::app::{Config, Script, run_script};

    use super::*;

    fn play(chapter: u32, script: &str) -> Keepsake {
        let mut game = Keepsake::new().unwrap();
        if chapter > 1 {
            game.skip_to(chapter);
        }
        let script = Script::parse(script, &bindings()).unwrap();
        run_script(&mut game, &script, Path::new("."), &Config::default()).unwrap();
        game
    }

    #[test]
    fn everything_can_be_done_with_a_gamepad() {
        assert!(bindings().beyond_gamepads().is_empty());
    }

    #[test]
    fn it_can_be_played_to_the_end() {
        let game = play(1, include_str!("../play.script"));
        assert!(game.is_out(), "{}", game.describe());
        assert!(game.world.place().lifted, "{}", game.describe());
        // It took a print: one world is not enough to be two people.
        assert!(game.world.glasses.len() > 1);
    }

    #[test]
    fn sheep_are_bumped_into_where_they_are_seen() {
        let mut game = Keepsake::new().unwrap();
        let sheep = |g: &Keepsake| {
            let all = &g.world.place().things;
            *all.iter().find(|t| t.kind == Kind::Sheep).unwrap()
        };
        let old = sheep(&game).flat();
        while sheep(&game).flat().distance(old) < 1.0 {
            game.world.apply("Turn", &[]);
        }
        // It has only just set off, and you walk at it from two steps away.
        game.you = [vec3(old.x, 0.0, old.y + 2.0); 2];
        let script = Script::parse("0 axis move 0 1\n48 end", &bindings()).unwrap();
        run_script(&mut game, &script, Path::new("."), &Config::default()).unwrap();
        let shown = game.pose(game.world.here(), sheep(&game).body.node);
        let gap = flat(shown.unwrap().at[1]).distance(flat(game.you[1]));
        assert!(gap > 0.7, "{gap} from the middle of a sheep");
    }

    /// Whoever only pushes buttons may get nowhere, but the game goes on.
    #[test]
    fn any_buttons_can_be_pressed() {
        let mut seed = 7u32;
        let mut chance = |n: u32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) % n
        };
        for round in 0..20 {
            let mut script = String::new();
            let mut at = 0;
            for _ in 0..250 {
                at += 5 + chance(50);
                let line = match chance(10) {
                    0..=3 => {
                        let (sin, cos) = (chance(63) as f32 / 10.0).sin_cos();
                        format!("axis move {sin} {cos}")
                    }
                    4..=6 => "tap act".into(),
                    7 | 8 => "tap reach".into(),
                    _ => "tap enter".into(),
                };
                script += &format!("{at} {line}\n");
            }
            script += &format!("{} end", at + 200);
            let game = play(round % 5 + 1, &script);
            let place = game.world.place();
            let at = flat(game.you[1]);
            assert!(at.is_finite() && at.length() < LAND, "{}", game.describe());
            assert!(!place.things.is_empty());
        }
    }
}
