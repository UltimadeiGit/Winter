//! Walking, painting, and what the scroll looks like meanwhile.

use std::collections::{HashMap, HashSet};

use glam::{Mat4, Vec2, Vec3, vec2, vec3};
use winter::{
    app::{
        AxisSource, Bindings, Button, Game, KeyCode, MotionSource, MouseButton, PadButton, Tick,
    },
    graph::{Job, NodeId},
    render::{Camera, Instance, Mesh, MeshId, Scene, Vertex},
};

use crate::{
    brush::{BLACK, Dab, Ink, PAPER, THIN, smoothstep},
    draw::{self, Layer, Pose},
    gesture::{self, Shape},
    letters,
    world::{BOTTOM, Class, END, Failure, HOME, Picture, Place, START, TOP, Thing, World},
};

const SPEED: f32 = 3.3;
/// Half of how much of the world is seen, from top to bottom.
const VIEW: f32 = 8.7;
/// Where the traveller sits down at last.
const REST: f32 = 127.6;
const MIDDLE: f32 = (TOP + BOTTOM) * 0.5;
/// How many ticks ahead the brush can feel.
const FORESIGHT: usize = 85;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Key {
    Group(NodeId, Layer),
    Text(String),
    Pale(String),
    Named(&'static str),
}

/// Where the traveller is: at a place, or part of the way to the next.
#[derive(Clone, Copy, Debug)]
struct Walker {
    from: NodeId,
    to: Option<(NodeId, f32)>,
    at: Vec2,
    facing: f32,
    stride: f32,
    pace: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Journey,
    /// Since the seal was set, in seconds.
    Sealed(f32),
}

/// What the brush feels coming: a stroke grown on a copy of the world.
#[derive(Default)]
struct Foresight {
    asked: Option<Shape>,
    job: Option<Job<Picture>>,
    seen: Option<Picture>,
}

pub struct Downstroke {
    pub world: World,
    scene: Scene,
    sheet: MeshId,
    roll: MeshId,
    meshes: HashMap<Key, MeshId>,
    spare: Vec<MeshId>,
    /// Groups that still change are painted again each frame, until then.
    busy: HashMap<Key, (u64, f32)>,
    walker: Walker,
    middle: f32,
    /// Where the brush is on the screen, from its middle.
    brush: Vec2,
    line: Vec<Vec2>,
    reads: Result<(Shape, f32), &'static str>,
    foresight: Foresight,
    /// Lines that have been planted and now soak in.
    soaking: Vec<(Vec<Vec2>, f32)>,
    news: (String, f32),
    hint: (Vec<String>, f32, f32),
    phase: Phase,
    seconds: f32,
    since: f32,
    again: f32,
    seed: u64,
    closing_lines: Vec<String>,
    /// Waits for what the brush foresees, so that scripts always look the same.
    pub patient: bool,
}

fn quad() -> Mesh {
    let mut mesh = Mesh::default();
    let corners = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)];
    mesh.face(&corners.map(|(x, y)| vec3(x, y, 0.0)), [255, 255, 255, 255]);
    mesh
}

/// A roll of paper seen from the side: lighter where it faces the light.
fn roll() -> Mesh {
    let mut mesh = Mesh::default();
    let columns = 12;
    for i in 0..=columns {
        let t = i as f32 / columns as f32;
        let round = (1.0 - (t * 2.0 - 1.0).powi(2)).max(0.0).sqrt();
        let light = 0.22 + 0.78 * round * (1.0 - 0.45 * t);
        let c = (light * 255.0) as u8;
        for y in [-0.5, 0.5] {
            mesh.vertices.push(Vertex {
                color: [c, c, c, 255],
                ..Vertex::new(vec3(t - 0.5, y, 0.0), Vec3::Z)
            });
        }
        if i > 0 {
            let a = i * 2 - 2;
            mesh.indices.extend([a, a + 2, a + 1, a + 1, a + 2, a + 3]);
        }
    }
    mesh.two_sided = true;
    mesh
}

impl Downstroke {
    pub fn new(seed: u64) -> Result<Self, Failure> {
        let world = World::new(seed)?;
        let mut scene = Scene::default();
        scene.outlines = false;
        scene.background = vec3(0.02, 0.015, 0.012);
        scene.shadows = Some((Vec3::ZERO, 1.0));
        let (sheet, roll) = (scene.add_mesh(quad()), scene.add_mesh(roll()));
        let start = (world.now.places.iter())
            .filter(|(_, p)| p.class == Class::Ground)
            .min_by(|a, b| (a.1.at.x - 1.0).abs().total_cmp(&(b.1.at.x - 1.0).abs()));
        let (&from, place) = start.expect("there is ground to begin on");
        let walker = Walker {
            from,
            to: None,
            at: place.at,
            facing: 1.0,
            stride: 0.0,
            pace: 0.0,
        };
        let mut game = Self {
            world,
            scene,
            sheet,
            roll,
            meshes: HashMap::new(),
            spare: Vec::new(),
            busy: HashMap::new(),
            walker,
            middle: START + 12.5,
            brush: vec2(-2.0, 0.0),
            line: Vec::new(),
            reads: Err(""),
            foresight: Foresight::default(),
            soaking: Vec::new(),
            news: (String::new(), 0.0),
            hint: (Vec::new(), 0.0, 0.0),
            phase: Phase::Journey,
            seconds: 0.0,
            since: 0.0,
            again: 0.0,
            seed,
            closing_lines: Vec::new(),
            patient: false,
        };
        let mut ink = Ink::new();
        let tufts: Vec<&Thing> = (game.world.now.things.iter())
            .filter(|t| t.class == Class::Tuft)
            .collect();
        draw::ground(&mut ink, &game.world.now.places, &tufts);
        draw::pavilion(&mut ink, vec2(REST, 0.35));
        game.set(Key::Named("ground"), ink);
        Ok(game)
    }

    /// Puts the traveller further along, to begin there.
    pub fn begin_at(&mut self, x: f32) {
        let places = self.world.now.places.iter();
        let near = places
            .filter(|(_, p)| matches!(p.class, Class::Ground | Class::Brink))
            .min_by(|a, b| (a.1.at.x - x).abs().total_cmp(&(b.1.at.x - x).abs()));
        let (&from, place) = near.expect("there is ground");
        (self.walker.from, self.walker.at, self.walker.to) = (from, place.at, None);
        self.world
            .apply("Stand", &[self.world.you.into(), from.into()]);
        self.middle = self.goal();
    }

    pub fn is_sealed(&self) -> bool {
        self.phase != Phase::Journey
    }

    /// Where the camera would like to be.
    fn goal(&self) -> f32 {
        let half = VIEW * 16.0 / 9.0;
        // The brush can push the view along a little, to see what is coming.
        let push = (-self.brush.x - 11.0).max(0.0) * 1.6 - (self.brush.x - 11.0).max(0.0) * 1.6;
        (self.walker.at.x + 4.5 + push).clamp(START - 3.4 + half, END + 3.4 - half)
    }

    /// The tip of the brush, on the scroll. The journey goes from right to left,
    /// as handscrolls do, so what lies ahead is to the left.
    fn tip(&self) -> Vec2 {
        vec2(self.middle - self.brush.x, MIDDLE + self.brush.y)
    }

    fn say(&mut self, what: &str) {
        if !what.is_empty() {
            self.news = (what.into(), self.seconds);
        }
    }

    fn walk(&mut self, along: f32, up: f32, seconds: f32) {
        let places = &self.world.now.places;
        let walker = &mut self.walker;
        let leads = |p: &Place| !p.onward.is_empty() || !p.back.is_empty();
        // Bamboo that has lost what it rested on bears nobody.
        let gone = |id: NodeId| match places.get(&id) {
            Some(p) => p.class == Class::Culm && !leads(p),
            None => true,
        };
        let mut arrived = None;
        if gone(walker.from) || walker.to.is_some_and(|t| gone(t.0)) {
            // What was underfoot has been washed away.
            let near = places.iter().filter(|(_, p)| leads(p)).min_by(|a, b| {
                a.1.at
                    .distance(walker.at)
                    .total_cmp(&b.1.at.distance(walker.at))
            });
            walker.from = *near.expect("there is ground").0;
            walker.to = None;
            arrived = Some(walker.from);
        }
        let moving = along.abs() > 0.2;
        if moving {
            walker.facing = along.signum();
            if walker.to.is_none() {
                let here = &places[&walker.from];
                let ahead = along > 0.0;
                let ways = if ahead { &here.onward } else { &here.back };
                // The way that leads furthest, unless told to go up or down.
                let worth = |id: &NodeId| {
                    let p = &places[id];
                    let rise = (p.at.y - here.at.y) / (p.at.x - here.at.x).abs().max(0.3);
                    let far = if ahead { p.ahead } else { 0.0 };
                    let steer = if up.abs() > 0.4 { up * 1000.0 } else { 0.0 };
                    far * 10.0 + rise * steer - rise.abs()
                };
                let ways = ways.iter().filter(|id| places.contains_key(id));
                let best = ways.max_by(|a, b| worth(a).total_cmp(&worth(b)));
                if let Some(&next) = best {
                    if ahead {
                        walker.to = Some((next, 0.0));
                    } else {
                        walker.to = Some((walker.from, 1.0));
                        walker.from = next;
                    }
                }
            }
        }
        let mut goes = false;
        if let Some((to, t)) = &mut walker.to {
            let (a, b) = (places[&walker.from].at, places[to].at);
            let slope = ((b.y - a.y) / (b.x - a.x).abs().max(0.05)).abs();
            let pace = SPEED * along / (1.0 + 0.22 * slope.min(4.0));
            *t += pace * seconds / a.distance(b).max(0.05);
            goes = moving;
            if *t >= 1.0 {
                arrived = Some(*to);
            } else if *t <= 0.0 {
                arrived = Some(walker.from);
            }
        }
        if let Some(place) = arrived {
            walker.from = place;
            walker.to = None;
            self.world
                .apply("Stand", &[self.world.you.into(), place.into()]);
        }
        let easing = (seconds * 10.0).min(1.0);
        walker.pace += (f32::from(u8::from(goes)) * along.abs() - walker.pace) * easing;
        walker.stride += walker.pace * seconds * 7.5;
        self.walker.at = self.feet(1.0);
    }

    fn feet(&self, blend: f32) -> Vec2 {
        let at = |id: NodeId| {
            self.world
                .now
                .places
                .get(&id)
                .map(|p| p.was.lerp(p.at, blend))
        };
        let from = at(self.walker.from).unwrap_or(self.walker.at);
        match self.walker.to {
            Some((to, t)) => from.lerp(at(to).unwrap_or(from), t.clamp(0.0, 1.0)),
            None => from,
        }
    }

    fn paint(&mut self, tick: &Tick) {
        let motion = tick.input.motion("brush");
        let edge = vec2(VIEW * 16.0 / 9.0 - 0.6, VIEW - 1.3);
        self.brush = (self.brush + motion).clamp(-edge, edge);
        let tip = self.tip();
        let have = self.world.ink();
        if tick.input.pressed("paint") {
            self.line = vec![tip];
            self.reads = Err("");
            self.foresight = Foresight::default();
        }
        if tick.input.held("paint")
            && let Some(last) = self.line.last()
            && last.distance(tip) > 0.12
        {
            // A dry brush leaves no mark.
            self.line.push(tip);
            let reads = gesture::read(&self.line, &self.world);
            if reads.as_ref().is_ok_and(|r| r.1 > have) || self.line.len() > 400 {
                self.line.pop();
                if have < 12.0 {
                    self.say("the brush is dry. ink comes back in a while");
                }
            } else {
                self.reads = reads;
            }
        }
        if tick.input.released("paint") && !self.line.is_empty() {
            let line = std::mem::take(&mut self.line);
            match gesture::read(&line, &self.world) {
                Ok((shape, cost)) if cost <= have => {
                    let had = self.world.count(Class::Moon) > 0;
                    if had && matches!(shape, Shape::Moon { .. }) {
                        self.say("there is only one moon. it moved");
                    }
                    self.world.plant(&shape, cost);
                    self.soaking.push((line, self.seconds));
                }
                Ok(_) => self.say("too little ink for that. it comes back in a while"),
                Err(why) => {
                    self.say(why);
                    self.soaking.push((line, self.seconds - 0.7));
                }
            }
            self.foresight = Foresight::default();
        }
        if tick.input.pressed("wash") && self.line.is_empty() {
            self.wash(tip);
        }
        self.foresee();
    }

    fn wash(&mut self, tip: Vec2) {
        let Some(stroke) = self.world.stroke_near(tip, 1.6) else {
            return self.say("hold the brush over a stroke to wash it away");
        };
        let places = &self.world.now.places;
        let on = [Some(self.walker.from), self.walker.to.map(|t| t.0)];
        let mut under = on.iter().flatten().filter_map(|id| places.get(id));
        if under.any(|p| p.root == Some(stroke)) || !self.world.wash(stroke) {
            self.say("not while you stand on it");
        } else {
            self.say("washed away. most of the ink came back");
        }
    }

    /// Grows the stroke on a copy of the world while it is still being drawn.
    fn foresee(&mut self) {
        let ready = |j: &mut Job<Picture>| self.patient || j.is_finished();
        if let Some(job) = self.foresight.job.take_if(ready) {
            self.foresight.seen = job.into_result().ok().map(|(_, picture)| picture);
        }
        if let Ok((shape, _)) = &self.reads
            && !self.line.is_empty()
            && self.foresight.job.is_none()
            && self.foresight.asked.as_ref() != Some(shape)
        {
            self.foresight.job = Some(self.world.look_ahead(shape, FORESIGHT));
            self.foresight.asked = Some(shape.clone());
        }
    }

    /// What to write on the paper for where the traveller is stuck.
    fn advice(&self) -> (Vec<String>, f32) {
        let places = &self.world.now.places;
        let ahead = places.get(&self.walker.from).map_or(0.0, |p| p.ahead);
        let short = (self.world.now.things.iter()).any(|t| {
            t.class == Class::Bamboo && !t.flag && t.more[0] >= 1.2 && t.at.x > ahead - 6.0
        });
        let lines = |a: &str, b: &str| vec![a.to_string(), b.to_string()];
        if self.missed(ahead) {
            return (
                lines("there is a way on,", "and it begins a few steps back"),
                ahead,
            );
        }
        let at = |x: f32| (ahead - x).abs() < 1.2;
        if short && ahead < 89.0 {
            let text = lines(
                "it fell short. longer strokes grow longer.",
                "square or the right button washes one away",
            );
            return (text, ahead);
        }
        if at(14.0) {
            let text = lines(
                "hold r2 or the left button, and paint upward",
                "from the edge. what you paint will grow",
            );
            (text, 12.0)
        } else if at(31.0) {
            (
                lines(
                    "a tall, jagged stroke is a mountain.",
                    "paint one up to the ledge",
                ),
                27.5,
            )
        } else if at(42.0) {
            (
                lines(
                    "bamboo that drinks grows longer.",
                    "paint a low wave for water, and bamboo by the edge",
                ),
                41.0,
            )
        } else if at(64.0) {
            (
                lines(
                    "close a circle in the sky,",
                    "and see what moonlight does to the lake",
                ),
                63.0,
            )
        } else if self.walker.at.x > 80.0 && ahead < 114.0 {
            let birds = self.world.birds();
            if birds >= 7 {
                let text = lines(
                    "seven birds have come to what you painted.",
                    "wait for them at the edge",
                );
                return (text, 92.0);
            }
            let so_far = number(birds);
            let mut text = lines(
                &format!("only seven birds could carry you over. {so_far} came so far"),
                "cranes like bamboo by water. magpies, a mountain pine.",
            );
            text.push("geese, the moon. swallows, a bridge of bamboo".into());
            (text, 92.0)
        } else if self.walker.at.x > HOME {
            (
                lines(
                    "the painting is done.",
                    "press r2 or the left button to set your seal",
                ),
                119.0,
            )
        } else {
            (Vec::new(), 0.0)
        }
    }

    /// Whether a way further on was passed by, on any of the ways that lead here.
    fn missed(&self, ahead: f32) -> bool {
        let places = &self.world.now.places;
        let mut seen = HashSet::from([self.walker.from]);
        let mut row = vec![self.walker.from];
        for _ in 1..14 {
            let back = row.iter().filter_map(|id| places.get(id));
            let back = back.flat_map(|p| p.back.iter().copied());
            row = back.filter(|id| seen.insert(*id)).collect();
        }
        let mut near = seen.iter().filter_map(|id| places.get(id));
        self.walker.at.x < HOME && near.any(|p| p.ahead > ahead + 1.5)
    }

    fn set_seal(&mut self) {
        self.phase = Phase::Sealed(0.0);
        let mut parts = Vec::new();
        for (class, one, many) in [
            (Class::Mountain, "mountain", "mountains"),
            (Class::River, "river", "rivers"),
            (Class::Bamboo, "stand of bamboo", "stands of bamboo"),
            (Class::Stone, "stone", "stones"),
        ] {
            let things = self.world.now.things.iter();
            match things
                .filter(|t| t.class == class && t.root.is_none())
                .count()
            {
                0 => {}
                1 => parts.push(format!("one {one}")),
                n => parts.push(format!("{} {many}", number(n))),
            }
        }
        if self.world.count(Class::Moon) > 0 {
            parts.push("one moon".into());
        }
        let birds = format!("and {} birds came", number(self.world.birds()));
        self.closing_lines = parts.chunks(2).map(|p| p.join(", ") + ",").collect();
        self.closing_lines.push(birds);
    }

    /// Sets the view for the end: the middle, half its height, and how far the
    /// scroll is open.
    fn ending(&self, t: f32) -> (f32, f32, f32) {
        let part = |from: f32, to: f32| smoothstep(from, to, t);
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let half = VIEW * 16.0 / 9.0;
        // It rolls shut, then opens again from the beginning.
        let shut = part(2.6, 6.0);
        let open = ((t - 6.6) / 21.0).clamp(0.0, 1.0);
        let open = open * open * (3.0 - 2.0 * open) * 0.4 + open * 0.6;
        let end = mix(mix(END, START + 1.0, shut), END, open);
        let first = START - 3.4 + half;
        let close = mix(self.middle, first, shut);
        let far = 1.0 + 0.32 * part(6.0, 9.0);
        let follow = (end - 9.0).clamp(first + 3.0, END - half);
        let near = mix(close, follow, part(6.6, 9.5));
        let whole = part(27.0, 33.0);
        let all = (START + END) * 0.5;
        (mix(near, all, whole), mix(VIEW * far, 43.0, whole), end)
    }

    pub fn describe(&self) -> String {
        let count = |c| self.world.count(c);
        format!(
            "at {:.1} {:.1}, ink {:.0}, {} birds, {} things, sealed {}, {}",
            self.walker.at.x,
            self.walker.at.y,
            self.world.ink(),
            count(Class::Bird),
            self.world.now.things.len(),
            self.is_sealed(),
            self.news.0
        )
    }

    // ---- Drawing

    fn set(&mut self, key: Key, ink: Ink) -> MeshId {
        let mesh = ink.finish();
        if let Some(&id) = self.meshes.get(&key) {
            self.scene.set_mesh(id, mesh);
            return id;
        }
        let id = match self.spare.pop() {
            Some(id) => {
                self.scene.set_mesh(id, mesh);
                id
            }
            None => self.scene.add_mesh(mesh),
        };
        self.meshes.insert(key, id);
        id
    }

    /// Text that stays as it is written.
    fn text(&mut self, text: &str) -> MeshId {
        let key = Key::Text(text.into());
        if let Some(&id) = self.meshes.get(&key) {
            return id;
        }
        let mut ink = Ink::new();
        letters::write(&mut ink, text, Vec2::ZERO, 0.066, BLACK);
        self.set(key, ink)
    }

    /// Light on dark, to be written on the table.
    fn pale(&mut self, text: &str) -> MeshId {
        let key = Key::Pale(text.into());
        if let Some(&id) = self.meshes.get(&key) {
            return id;
        }
        let mut ink = Ink::new();
        letters::write(&mut ink, text, Vec2::ZERO, 0.066, PAPER);
        self.set(key, ink)
    }

    /// Paints every group that is in sight and has changed, and lists them all.
    fn groups(
        &mut self,
        picture: &Picture,
        now: f32,
        blend: f32,
        sight: (f32, f32),
        all: &mut Vec<Instance>,
    ) {
        let class: HashMap<NodeId, Class> =
            picture.things.iter().map(|t| (t.id, t.class)).collect();
        let mut groups: HashMap<(NodeId, Layer), Vec<&Thing>> = HashMap::new();
        for thing in &picture.things {
            let root = thing.root.unwrap_or(thing.id);
            let layer = draw::layer(thing, class.get(&root).copied().unwrap_or(thing.class));
            if layer != Layer::Ground {
                groups.entry((root, layer)).or_default().push(thing);
            }
        }
        // Meshes of what has gone can be used again.
        let gone: Vec<Key> = (self.meshes.keys())
            .filter(|k| matches!(k, Key::Group(id, layer) if !groups.contains_key(&(*id, *layer))))
            .cloned()
            .collect();
        for key in gone {
            self.busy.remove(&key);
            self.spare.extend(self.meshes.remove(&key));
        }
        let mut order: Vec<_> = groups.into_iter().collect();
        let first = |things: &[&Thing]| things.iter().map(|t| t.born).fold(f32::MAX, f32::min);
        order.sort_by(|((i, a), x), ((j, b), y)| {
            let age = first(x).total_cmp(&first(y));
            a.cmp(b).then(age).then(i.cmp(j))
        });
        let mut ground = false;
        for ((root, layer), things) in order {
            if layer > Layer::Ground && !ground {
                ground = true;
                self.land(picture, now, sight, all);
            }
            let (mut lo, mut hi, mut stamp) = (f32::MAX, f32::MIN, things.len() as u64);
            let mut latest = 0.0f32;
            for t in &things {
                lo = lo.min(t.at.x);
                hi = hi.max(t.at.x);
                latest = latest.max(t.born);
                let bits = [t.at.x, t.at.y, t.more[0]].map(|v| u64::from(v.to_bits()));
                let mixed = bits[0] ^ bits[1].rotate_left(17) ^ bits[2].rotate_left(31);
                stamp = stamp.wrapping_add(mixed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            }
            if hi < sight.0 - 5.0 || lo > sight.1 + 5.0 {
                continue;
            }
            let key = Key::Group(root, layer);
            let (last, until) = self.busy.get(&key).copied().unwrap_or((0, 0.0));
            let until = if last == stamp {
                until
            } else {
                now.max(latest) + 4.5
            };
            self.busy.insert(key.clone(), (stamp, until));
            // Leaves, water, clouds and mist never quite rest. What is painted once does.
            let moves = !matches!(
                layer,
                Layer::Sky | Layer::Farthest | Layer::Far | Layer::Stone
            ) || things.iter().any(|t| t.class == Class::Cloud);
            let id = match self.meshes.get(&key) {
                Some(&id) if now > until && !moves => id,
                _ => {
                    let mut ink = Ink::new();
                    draw::group(&mut ink, &things, layer, now, blend);
                    self.set(key, ink)
                }
            };
            all.push(world_wash(id));
        }
        if !ground {
            self.land(picture, now, sight, all);
        }
    }

    fn land(&mut self, picture: &Picture, now: f32, sight: (f32, f32), all: &mut Vec<Instance>) {
        let (from, to, _) = crate::world::LAKE;
        if to + 3.0 > sight.0 && from - 3.0 < sight.1 {
            let mut ink = Ink::new();
            let moon = picture.things.iter().find(|t| t.class == Class::Moon);
            draw::lake(&mut ink, moon, now);
            let id = self.set(Key::Named("lake"), ink);
            all.push(world_wash(id));
        }
        all.push(world_wash(self.meshes[&Key::Named("ground")]));
    }

    /// The table, the scroll and its rollers.
    fn scroll(&self, end: f32, all: &mut Vec<Instance>) {
        let (sheet, roll) = (self.sheet, self.roll);
        let mut put = |mesh, from: Vec2, to: Vec2, z: f32, color: Vec3, surface| {
            let (middle, size) = ((from + to) * 0.5, to - from);
            let place = Mat4::from_translation(vec3(-middle.x, middle.y, z))
                * Mat4::from_scale(size.extend(1.0));
            all.push(Instance {
                color,
                surface,
                glow: 1.0,
                shadow: false,
                ..Instance::new(mesh, place, 1 + u32::from(surface))
            });
        };
        let table = vec3(0.030, 0.019, 0.013);
        let silk = vec3(0.115, 0.130, 0.105);
        let trim = vec3(0.34, 0.27, 0.14);
        let (low, high) = (BOTTOM - 1.0, TOP + 1.0);
        put(
            sheet,
            vec2(START - 90.0, -90.0),
            vec2(END + 90.0, 90.0),
            -0.02,
            table,
            4,
        );
        put(
            sheet,
            vec2(START, BOTTOM),
            vec2(END, TOP),
            0.0,
            Vec3::ONE,
            1,
        );
        // The mount lies over the edges, so that no ink runs past the paper.
        for (wide, z, color) in [(0.0, 0.003, trim), (0.12, 0.004, silk)] {
            let (a, b) = (START - wide, END + wide);
            put(sheet, vec2(START - 3.0, low), vec2(a, high), z, color, 2);
            put(sheet, vec2(b, low), vec2(END + 3.0, high), z, color, 2);
            put(sheet, vec2(a, TOP + wide), vec2(b, high), z, color, 2);
            put(sheet, vec2(a, low), vec2(b, BOTTOM - wide), z, color, 2);
        }
        // The part that is still rolled up is not there to be seen.
        let edge = if end >= END { END + 3.0 } else { end };
        put(
            sheet,
            vec2(edge, low - 0.1),
            vec2(END + 90.0, high + 0.1),
            0.01,
            table,
            4,
        );
        put(
            sheet,
            vec2(START - 90.0, low),
            vec2(START - 3.0, high),
            0.01,
            table,
            4,
        );
        let left = (END - end) / (END - START);
        for (x, wide) in [(START - 3.0, 0.7), (edge, 0.8 + 1.5 * left.max(0.0).sqrt())] {
            let half = wide * 0.5;
            put(
                roll,
                vec2(x - half * 0.55, low - 0.7),
                vec2(x + half * 0.55, high + 0.7),
                0.012,
                vec3(0.10, 0.045, 0.025),
                3,
            );
            put(
                roll,
                vec2(x - half, low - 0.06),
                vec2(x + half, high + 0.06),
                0.014,
                silk * 1.25,
                3,
            );
        }
    }
}

/// Something painted on the scroll. Along the journey is to the left.
fn world_wash(mesh: MeshId) -> Instance {
    placed(mesh, Mat4::from_scale(vec3(-1.0, 1.0, 1.0)))
}

fn placed(mesh: MeshId, place: Mat4) -> Instance {
    Instance {
        wash: Some(1.0),
        shadow: false,
        ..Instance::new(mesh, place, 1)
    }
}

fn number(n: usize) -> &'static str {
    const NAMES: [&str; 13] = [
        "none", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve",
    ];
    NAMES.get(n).unwrap_or(&"many")
}

impl Game for Downstroke {
    fn bindings(&self) -> Bindings {
        bindings()
    }

    fn tick(&mut self, tick: &Tick) {
        self.seconds += tick.seconds;
        self.since += tick.seconds;
        self.again = if tick.input.held("again") {
            self.again + tick.seconds
        } else {
            0.0
        };
        if self.again > 0.7
            && let Ok(new) = Self::new(self.seed + 1)
        {
            let patient = self.patient;
            *self = new;
            self.patient = patient;
            return;
        }
        if self.since >= 0.1 {
            self.since -= 0.1;
            self.world.tick();
        }
        if let Phase::Sealed(t) = &mut self.phase {
            *t += tick.seconds;
            // Pressed again, it goes straight to the whole scroll.
            if tick.input.pressed("paint") && *t > 3.0 && *t < 27.0 {
                *t = 27.0;
            }
            self.walker.pace = 0.0;
            return;
        }
        let stick = tick.input.axis("walk");
        // The pavilion is as far as it goes.
        let stop = self.walker.at.x > REST && stick.x < 0.0;
        self.walk(if stop { 0.0 } else { -stick.x }, stick.y, tick.seconds);
        if self.walker.at.x > HOME && tick.input.pressed("paint") {
            self.set_seal();
            return;
        }
        self.paint(tick);
        let dews = self
            .world
            .now
            .things
            .iter()
            .filter(|t| t.class == Class::Dew);
        let feet = self.walker.at;
        let near = |t: &&Thing| (t.at.x - feet.x).abs() < 0.8 && (t.at.y - feet.y).abs() < 3.4;
        if let Some(dew) = dews.map(|t| t as &Thing).find(near).map(|t| t.id)
            && self
                .world
                .apply("Sip", &[self.world.you.into(), dew.into()])
        {
            self.world.now.things.retain(|t| t.id != dew);
            self.say("ink, given back");
        }
        self.middle += (self.goal() - self.middle) * (tick.seconds * 2.2).min(1.0);
        // Advice fades out before other advice fades in.
        let (lines, x) = self.advice();
        if lines == self.hint.0 {
            self.hint.2 = (self.hint.2 + tick.seconds * 0.9).min(1.0);
        } else {
            self.hint.2 -= tick.seconds * 1.6;
            if self.hint.2 <= 0.0 {
                self.hint = (lines, x, 0.0);
            }
        }
        self.soaking.retain(|(_, at)| self.seconds - at < 1.6);
    }

    fn view(&mut self, blend: f32) -> (&Scene, Camera) {
        let blend = ((self.since + blend / 120.0) * 10.0).clamp(0.0, 1.0);
        let now = self.world.now.seconds + blend * 0.1;
        let playing = self.phase == Phase::Journey;
        let (middle, half, end) = match self.phase {
            Phase::Sealed(t) => self.ending(t),
            Phase::Journey => {
                let open = smoothstep(0.15, 2.4, self.seconds);
                let end = if open < 1.0 {
                    START + 1.5 + open * 36.0
                } else {
                    END
                };
                (self.middle, VIEW, end)
            }
        };
        let mut all = Vec::new();
        self.scroll(end, &mut all);
        let wide = half * 16.0 / 9.0;
        let picture = std::mem::take(&mut self.world.now);
        self.groups(
            &picture,
            now,
            blend,
            (middle - wide, middle + wide),
            &mut all,
        );
        self.world.now = picture;

        let mut ink = Ink::new();
        let sits = match self.phase {
            Phase::Sealed(t) => smoothstep(0.0, 1.0, t),
            Phase::Journey => 0.0,
        };
        let pose = Pose {
            at: self.feet(blend),
            facing: self.walker.facing,
            stride: self.walker.stride,
            pace: self.walker.pace,
            sits,
        };
        draw::traveller(&mut ink, &pose);
        if let Phase::Sealed(t) = self.phase {
            // It comes down large, and presses in.
            let down = smoothstep(0.3, 0.75, t);
            if down > 0.0 {
                let mut red = Ink::new();
                draw::seal(&mut red, vec2(-131.6, 5.2), 0.66 + 0.5 * (1.0 - down), down);
                // Written the right way round, and not as the journey goes.
                all.push(placed(self.set(Key::Named("seal"), red), Mat4::IDENTITY));
            }
        }
        all.push(world_wash(self.set(Key::Named("traveller"), ink)));

        if playing {
            self.draw_hand(&mut all);
        }
        self.write(playing, middle, &mut all);
        self.scene.instances = all;
        self.scene.time = self.seconds;
        self.scene.tune[0] = vec3(-middle, MIDDLE, half * 2.0).extend(0.0);
        let far = half / 25f32.to_radians().tan();
        let eye = vec3(-middle, MIDDLE, far);
        let camera = Camera::new(eye, eye - Vec3::Z);
        (&self.scene, camera)
    }
}

impl Downstroke {
    /// The brush, what it paints, and what that would become.
    fn draw_hand(&mut self, all: &mut Vec<Instance>) {
        let mut ink = Ink::new();
        if let (Some(seen), Ok(_)) = (&self.foresight.seen, &self.reads)
            && !self.line.is_empty()
        {
            // As faint as a thought.
            ink.strength = 0.30;
            let class: HashMap<NodeId, Class> =
                seen.things.iter().map(|t| (t.id, t.class)).collect();
            let mut layers: HashMap<Layer, Vec<&Thing>> = HashMap::new();
            for t in &seen.things {
                let root = class[&t.root.unwrap_or(t.id)];
                layers.entry(draw::layer(t, root)).or_default().push(t);
            }
            let mut layers: Vec<_> = layers.into_iter().collect();
            layers.sort_by_key(|l| l.0);
            for (layer, things) in layers {
                draw::group(&mut ink, &things, layer, seen.seconds, 1.0);
            }
            ink.strength = 1.0;
        }
        let soaking = self
            .soaking
            .iter()
            .map(|(line, at)| (line, 1.0 - (self.seconds - at) / 1.6));
        for (line, left) in soaking.chain([(&self.line, 1.0)]) {
            if line.len() < 2 {
                continue;
            }
            let last = (line.len() - 1) as f32;
            let dabs = line.iter().enumerate().map(|(i, p)| {
                let t = i as f32 / last;
                let press = smoothstep(0.0, 0.08, t) * 0.5 + 0.5;
                Dab(
                    *p,
                    0.17 * press * (1.0 - 0.25 * t),
                    0.92 * left.clamp(0.0, 1.0),
                )
            });
            let dabs: Vec<Dab> = dabs.collect();
            let dry = (gesture::length(line) * 0.05).min(0.8);
            ink.stroke(&dabs, dry, line[0].x, BLACK);
        }
        all.push(world_wash(self.set(Key::Named("line"), ink)));

        // The ink that is left, as a pool, and what the stroke would take of it.
        let mut ink = Ink::new();
        let have = self.world.ink() / 100.0;
        let cost = self.reads.as_ref().map_or(0.0, |r| r.1) / 100.0;
        let cost = if self.line.is_empty() { 0.0 } else { cost };
        let at = vec2(self.middle + VIEW * 16.0 / 9.0 - 2.0, BOTTOM + 1.25);
        let size = |part: f32| vec2(1.25, 0.62) * part.max(0.0).sqrt();
        ink.patch(
            at,
            size(1.0) * 1.12,
            &[(0.0, 0.07), (0.9, 0.12), (0.97, 0.4), (1.04, 0.0)],
            0.03,
            1.0,
            THIN,
        );
        ink.blot(at, size(have), 0.38, 2.0, BLACK);
        ink.blot(at, size(have - cost), 0.95, 2.0, BLACK);
        ink.cloud(
            at + vec2(0.25, 0.14) * have,
            size(have) * 0.3,
            0.35,
            1.0,
            PAPER,
        );
        draw::brush(
            &mut ink,
            self.tip(),
            have - cost,
            f32::from(u8::from(!self.line.is_empty())),
        );
        all.push(world_wash(self.set(Key::Named("hand"), ink)));
    }

    fn write(&mut self, playing: bool, middle: f32, all: &mut Vec<Instance>) {
        let mut put = |game: &mut Self, text: &str, at: Vec2, size: f32, amount: f32| {
            if amount <= 0.0 || text.is_empty() {
                return;
            }
            let place = Mat4::from_translation(vec3(-at.x, at.y, 0.001))
                * Mat4::from_scale(Vec3::splat(size));
            all.push(Instance {
                wash: Some(amount),
                ..placed(game.text(text), place)
            });
        };
        if playing {
            let title =
                smoothstep(0.8, 2.4, self.seconds) * (1.0 - smoothstep(5.0, 6.5, self.seconds));
            put(self, "downstroke", vec2(2.0, 5.9), 2.3, title);
            let (lines, x, amount) = self.hint.clone();
            let amount = amount * smoothstep(6.0, 7.2, self.seconds);
            let half = VIEW * 16.0 / 9.0;
            for (i, line) in lines.iter().enumerate() {
                let wide = letters::width(line) * 0.066 * 0.5 + 0.8;
                let x = x.min(middle + half - wide - 3.2).max(middle - half + wide);
                put(self, line, vec2(x, -4.2 - i as f32 * 0.93), 0.95, amount);
            }
            let (news, at) = self.news.clone();
            let left = 1.0 - smoothstep(2.6, 3.4, self.seconds - at);
            put(self, &news, vec2(middle, TOP - 0.95), 0.9, left);
            if let Ok((shape, _)) = &self.reads
                && !self.line.is_empty()
            {
                let wide = letters::width(shape.name()) * 0.066 * 0.5;
                let at = self.tip() + vec2(-0.7 - wide, -0.4);
                put(self, shape.name(), at, 0.95, 1.0);
            }
            return;
        }
        let Phase::Sealed(t) = self.phase else { return };
        let written = smoothstep(1.0, 2.2, t);
        for (i, line) in self.closing_lines.clone().iter().enumerate() {
            put(self, line, vec2(112.6, 6.3 - i as f32 * 0.95), 1.0, written);
        }
        // Written on the table, once all of the scroll is in sight.
        let centre = (START + END) * 0.5;
        let whole = self.closing_lines.join(" ");
        for (text, y, size, from) in [
            (whole.as_str(), -21.0, 3.4, 32.0),
            ("hold options or r for a new scroll", -31.0, 2.7, 34.0),
        ] {
            let place = Mat4::from_translation(vec3(-centre, y, 0.001))
                * Mat4::from_scale(Vec3::splat(size));
            let amount = smoothstep(from, from + 2.0, t) * 0.7;
            if amount > 0.0 {
                all.push(Instance {
                    wash: Some(amount),
                    ..placed(self.pale(text), place)
                });
            }
        }
    }
}

pub fn bindings() -> Bindings {
    let keys = AxisSource::Keys {
        up: KeyCode::KeyW,
        down: KeyCode::KeyS,
        left: KeyCode::KeyA,
        right: KeyCode::KeyD,
    };
    let arrows = AxisSource::Keys {
        up: KeyCode::ArrowUp,
        down: KeyCode::ArrowDown,
        left: KeyCode::ArrowLeft,
        right: KeyCode::ArrowRight,
    };
    let (key, pad, mouse) = (Button::Key, Button::Pad, Button::Mouse);
    Bindings::default()
        .axis("walk", &[keys, arrows, AxisSource::LeftStick])
        .motion(
            "brush",
            &[MotionSource::Mouse(0.021), MotionSource::RightStick(13.0)],
        )
        .action(
            "paint",
            &[
                mouse(MouseButton::Left),
                key(KeyCode::Space),
                pad(PadButton::RightTrigger2),
                pad(PadButton::RightTrigger),
                pad(PadButton::South),
            ],
        )
        .action(
            "wash",
            &[
                mouse(MouseButton::Right),
                key(KeyCode::KeyQ),
                pad(PadButton::West),
            ],
        )
        .action("again", &[key(KeyCode::KeyR), pad(PadButton::Start)])
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use winter::app::{Config, Script, run_script};

    use super::*;

    fn play(x: Option<f32>, script: &str) -> Downstroke {
        let mut game = Downstroke::new(1).unwrap();
        game.patient = true;
        if let Some(x) = x {
            game.begin_at(x);
        }
        // Pictures need a graphics card, and are for people.
        let lines = script.lines().filter(|l| !l.contains(" shot "));
        let script: Vec<&str> = lines.collect();
        let script = Script::parse(&script.join("\n"), &bindings()).unwrap();
        run_script(&mut game, &script, Path::new("."), &Config::default()).unwrap();
        game
    }

    /// Paints bamboo by the edge, as long as it gets, waits for it and walks on.
    fn bamboo(ground: f32) -> String {
        let up: String = (0..10)
            .map(|i| format!("{} motion brush 0 0.45\n", 132 + i * 12))
            .collect();
        let y = ground - MIDDLE;
        format!(
            "0 motion brush 7.1 {y}\n120 press paint\n{up}270 release paint\n\
             1500 axis walk -1 0\n2600 end\n"
        )
    }

    #[test]
    fn everything_can_be_done_with_a_gamepad() {
        assert!(bindings().beyond_gamepads().is_empty());
    }

    #[test]
    fn it_can_be_played_from_beginning_to_end() {
        let game = play(None, include_str!("../play.script"));
        assert!(game.is_sealed(), "{}", game.describe());
        assert!(game.world.birds() >= 7, "{}", game.describe());
        assert_eq!(game.ending(40.0).2, END);
    }

    #[test]
    fn dry_bamboo_crosses_the_first_gap_but_not_the_wide_one() {
        let first = play(Some(14.0), &bamboo(-1.2));
        assert!(first.walker.at.x > 21.0, "{}", first.describe());
        let wide = play(Some(42.0), &bamboo(2.5));
        assert_eq!(wide.world.count(Class::Bamboo), 1);
        assert!(wide.walker.at.x < 51.0, "{}", wide.describe());
    }

    #[test]
    fn nobody_crosses_the_gulf_alone() {
        let game = play(Some(88.0), "0 axis walk -1 0\n1500 end");
        assert!(game.walker.at.x < 91.0, "{}", game.describe());
        assert!(!game.is_sealed());
    }

    #[test]
    fn washing_a_stroke_away_gives_ink_back() {
        let mut game = play(Some(14.0), "0 end");
        let line: Vec<Vec2> = (0..12).map(|i| vec2(13.4, -1.2 + i as f32 * 0.4)).collect();
        let (shape, cost) = gesture::read(&line, &game.world).unwrap();
        let stroke = game.world.plant(&shape, cost);
        (0..20).for_each(|_| game.world.tick());
        let before = game.world.ink();
        assert!(game.world.wash(stroke));
        game.world.tick();
        assert!(game.world.ink() > before + cost * 0.5);
        (0..60).for_each(|_| game.world.tick());
        assert_eq!(game.world.count(Class::Bamboo), 0);
    }

    /// A river that runs onward from a place.
    fn river(game: &mut Downstroke, x: f32) -> NodeId {
        let (_, y) = game.world.floor(vec2(x, 0.0)).unwrap();
        let line = vec![vec2(x, y)];
        game.world.plant(&Shape::River { line, way: 1.0 }, 9.0)
    }

    fn stand_of_bamboo(game: &mut Downstroke, x: f32, want: i32) -> NodeId {
        let shape = bamboo_at(game, x, want);
        game.world.plant(&shape, 20.0)
    }

    fn bamboo_at(game: &Downstroke, x: f32, want: i32) -> Shape {
        let (place, y) = game.world.floor(vec2(x, 0.0)).unwrap();
        Shape::Bamboo {
            place,
            at: vec2(x, y),
            want,
            toward: 0.0,
        }
    }

    /// How many culms a stand of bamboo is to have, and whether it is held.
    fn bamboo_is(game: &Downstroke, stroke: NodeId) -> (i32, bool) {
        let mut things = game.world.now.things.iter();
        let bamboo = things.find(|t| t.id == stroke).unwrap();
        (bamboo.n, bamboo.flag)
    }

    #[test]
    fn what_was_foreseen_comes_true_if_planted_at_once() {
        for seed in 1..=12 {
            let mut game = Downstroke::new(seed).unwrap();
            (0..seed * 7).for_each(|_| game.world.tick());
            let shape = bamboo_at(&game, 13.4, 9);
            let job = game.world.look_ahead(&shape, FORESIGHT);
            let (_, seen) = job.into_result().unwrap();
            let stroke = game.world.plant(&shape, 20.0);
            (0..FORESIGHT).for_each(|_| game.world.tick());
            let culms = |things: &[Thing], root| -> Vec<Vec2> {
                let of = |t: &&Thing| t.class == Class::Culm && t.root == Some(root);
                things.iter().filter(of).map(|t| t.at).collect()
            };
            assert_eq!(
                culms(&seen.things, stroke),
                culms(&game.world.now.things, stroke),
                "scroll {seed}"
            );
        }
    }

    #[test]
    fn bamboo_grows_from_drinking_only_once() {
        let mut game = play(Some(42.0), "0 end");
        let bamboo = stand_of_bamboo(&mut game, 38.0, 8);
        for _ in 0..3 {
            let river = river(&mut game, 36.0);
            (0..30).for_each(|_| game.world.tick());
            assert_eq!(bamboo_is(&game, bamboo), (15, false));
            assert!(game.world.wash(river));
            game.world.tick();
        }
    }

    #[test]
    fn bamboo_does_not_rest_on_what_leads_nowhere() {
        let mut game = play(Some(14.0), "0 end");
        let (ground, y) = game.world.floor(vec2(20.5, -1.5)).unwrap();
        let (at, on) = (vec2(20.5, y), Some(ground));
        game.world.plant(&Shape::Stone { at, size: 1.0, on }, 9.0);
        let bamboo = stand_of_bamboo(&mut game, 13.4, 9);
        (0..120).for_each(|_| game.world.tick());
        assert!(bamboo_is(&game, bamboo).1);
        let here = &game.world.now.places[&game.walker.from];
        assert!(here.ahead > 30.0, "it leads to {}", here.ahead);
    }

    #[test]
    fn nobody_walks_on_bamboo_that_hangs_in_the_air() {
        let mut game = play(Some(14.0), "0 end");
        // A mountain that reaches out over the gap from the other side.
        let line = [(16.8, -0.6), (18.5, 1.0), (21.0, -1.6)].map(|(x, y)| vec2(x, y));
        let rest = game.world.plant(&Shape::Mountain(line.to_vec()), 20.0);
        let bamboo = stand_of_bamboo(&mut game, 13.4, 9);
        (0..120).for_each(|_| game.world.tick());
        assert!(bamboo_is(&game, bamboo).1, "it rests on the mountain");
        // Out onto it, and then what it rests on is gone.
        (0..60).for_each(|_| game.walk(1.0, 0.0, 1.0 / 120.0));
        let under = &game.world.now.places[&game.walker.from];
        assert_eq!(under.class, Class::Culm, "{}", game.describe());
        assert!(game.world.wash(rest));
        game.world.tick();
        assert!(!bamboo_is(&game, bamboo).1);
        let culms = |p: &&Place| p.class == Class::Culm;
        for culm in game.world.now.places.values().filter(culms) {
            assert!(culm.onward.is_empty() && culm.back.is_empty());
        }
        game.walk(0.0, 0.0, 1.0 / 120.0);
        let under = &game.world.now.places[&game.walker.from];
        assert_ne!(under.class, Class::Culm);
        assert!(!under.back.is_empty());
        assert!(game.world.wash(bamboo), "nobody stands on it");
    }

    #[test]
    fn bamboo_goes_with_the_mountain_it_grew_on() {
        let mut game = play(Some(14.0), "0 end");
        let line = [
            (20.5, -1.5),
            (23.0, 2.5),
            (25.0, 1.5),
            (28.0, 4.5),
            (31.0, 2.6),
        ];
        let line = line.map(|(x, y)| vec2(x, y)).to_vec();
        let mountain = game.world.plant(&Shape::Mountain(line), 20.0);
        (0..40).for_each(|_| game.world.tick());
        let (place, y) = game.world.floor(vec2(25.0, 9.0)).unwrap();
        assert_eq!(game.world.now.places[&place].class, Class::Ridge);
        let (at, want, toward) = (vec2(25.0, y), 8, 0.0);
        let shape = Shape::Bamboo {
            place,
            at,
            want,
            toward,
        };
        game.world.plant(&shape, 20.0);
        (0..20).for_each(|_| game.world.tick());
        // Not while you are up on it.
        let mut places = game.world.now.places.iter();
        let culm = places.find(|(_, p)| p.class == Class::Culm).unwrap();
        let (you, culm, ground) = (game.world.you, *culm.0, game.walker.from);
        game.world.apply("Stand", &[you.into(), culm.into()]);
        assert!(!game.world.wash(mountain));
        game.world.apply("Stand", &[you.into(), ground.into()]);
        let before = game.world.ink();
        assert!(game.world.wash(mountain));
        assert_eq!(game.world.count(Class::Bamboo), 0);
        assert_eq!(game.world.count(Class::Culm), 0);
        assert!((game.world.ink() - before - 32.0).abs() < 0.01);
    }

    #[test]
    fn reeds_keep_their_distance() {
        for seed in 1..=12 {
            let mut game = Downstroke::new(seed).unwrap();
            river(&mut game, 36.0);
            (0..600).for_each(|_| game.world.tick());
            let all = |class| {
                let things = game.world.now.things.iter();
                things.filter(move |t| t.class == class).map(|t| t.at.x)
            };
            // Each with the water it grew by.
            let nearest = |x: f32| {
                let by = |a: &f32, b: &f32| (a - x).abs().total_cmp(&(b - x).abs());
                all(Class::Water).min_by(by).unwrap()
            };
            let reeds: Vec<_> = all(Class::Reed).map(|x| (x, nearest(x))).collect();
            assert!(reeds.len() > 1, "scroll {seed}");
            for (i, a) in reeds.iter().enumerate() {
                for b in &reeds[..i] {
                    // The later one kept clear of the one that was there.
                    let far = (a.0 - b.1).abs().max((b.0 - a.1).abs());
                    assert!(far >= 0.8, "scroll {seed}: {a:?} and {b:?}");
                }
            }
        }
    }

    #[test]
    fn a_way_passed_by_is_found_on_any_way_back() {
        let mut game = play(Some(14.0), "0 end");
        let here = game.walker.from;
        let before = game.world.now.places[&here].back[0];
        let far = |a: &NodeId, b: &NodeId| {
            let x = |id| game.world.now.places[id].at.x;
            x(a).total_cmp(&x(b))
        };
        let first = *game
            .world
            .now
            .places
            .keys()
            .min_by(|a, b| far(a, b))
            .unwrap();
        let places = &mut game.world.now.places;
        let ahead = places[&here].ahead;
        // One way back leads to nothing, and the other to where a bridge begins.
        places.get_mut(&here).unwrap().back.insert(0, first);
        assert!(!game.missed(ahead));
        game.world.now.places.get_mut(&before).unwrap().ahead = 31.0;
        assert!(game.missed(ahead));
    }

    #[test]
    fn leaves_lie_over_each_other_in_the_same_order_in_every_picture() {
        let mut game = play(Some(64.0), "0 end");
        let (at, size) = (vec2(70.0, 5.0), 1.2);
        game.world.plant(&Shape::Moon { at, size }, 22.0);
        (0..100).for_each(|_| game.world.tick());
        let mut order = || -> Vec<NodeId> {
            game.view(0.0);
            let leaf = |mesh: MeshId| {
                game.meshes.iter().find_map(|(key, &of)| match key {
                    Key::Group(id, Layer::Small) if of == mesh => Some(*id),
                    _ => None,
                })
            };
            let all = game.scene.instances.iter();
            all.filter_map(|i| leaf(i.mesh)).collect()
        };
        let first = order();
        assert_eq!(first.len(), 10);
        (0..20).for_each(|_| assert_eq!(order(), first));
    }
}
