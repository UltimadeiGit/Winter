//! Walking about in what happened, and taking parts of it away.

use std::{
    collections::{HashMap, HashSet},
    f32::consts::{PI, TAU},
};

use glam::{Mat4, Quat, Vec3, Vec4, vec3};
use winter::{
    app::{
        AxisSource, Bindings, Button, Game, KeyCode, MotionSource, MouseButton, PadButton, Tick,
    },
    render::{Camera, Scene, Window},
};

use crate::{
    cases::{CASES, Case, Line, pages},
    draw::{DETECTIVE, Draw, INK, PAPER, RED, STAND, Shapes, WINDOW, placed},
    sets::{self, PICTURE_SIZE, PICTURES},
    sheet::{HIGH, Sheet, WIDE},
    story::{Failure, Key, Page, Story, Teller},
};

const EYES: f32 = 1.62;
const SPEED: f32 = 3.4;
const FOV: f32 = 1.08;
const LAST: usize = 3;
/// How long the first look at a page lasts, in seconds.
const OPENING: f32 = 6.5;

type Amounts = HashMap<Key, f32>;

/// One picture of what changes, and how long it takes.
#[derive(Clone, Copy, Debug)]
struct Shot {
    key: Key,
    /// Whether it happens, or is undone.
    happens: bool,
    /// The moment that a thread is cut, before anything has changed.
    cut: bool,
    lasts: f32,
}

#[derive(Clone, Debug)]
enum Mode {
    /// The page is seen as a whole, with a few words.
    Opening(f32),
    Walking,
    /// What a pulled thread has changed, one event after another.
    Telling {
        shots: Vec<Shot>,
        number: usize,
        time: f32,
    },
    /// Everything goes back to how it was.
    PuttingBack,
    /// The next page slides over this one.
    Turning(f32),
    End(f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Target {
    Event(usize),
    Card,
    Out,
}

pub struct Because {
    teller: Teller,
    case: usize,
    /// What happened, and what happens without the thread that was pulled.
    first: Story,
    story: Story,
    /// What is drawn as having happened, which follows the story.
    shown: Amounts,
    /// The same for the three pages on the wall of the last one.
    rooms: [(Story, Amounts); 3],
    pulled: Option<Key>,
    /// What came of each thing already tried here.
    tried: HashMap<Key, &'static str>,
    cards: [bool; 3],
    pulls: u32,
    mode: Mode,
    target: Option<Target>,
    feet: [Vec3; 2],
    yaw: f32,
    pitch: f32,
    /// How far back the view has stepped, from 0 to 1.
    over: f32,
    /// Moves with the story, so what is frozen stays so.
    clock: f32,
    seconds: f32,
    scene: Scene,
    shapes: Shapes,
}

/// Brings what is shown a step nearer to a story: first what is no longer in it, last
/// to first, and then what is new, in order. Says whether there is more to do.
fn follow(shown: &mut Amounts, story: &Story, order: &[Line], by: f32) -> bool {
    let late = |key: &Key| order.iter().position(|l| l.key == *key);
    let gone = shown
        .iter()
        .filter(|(k, v)| **v > 0.0 && story.find(**k).is_none());
    if let Some(key) = gone.map(|(k, _)| *k).max_by_key(late) {
        let amount = shown.get_mut(&key).expect("just found");
        *amount = (*amount - by).max(0.0);
        return true;
    }
    for event in &story.events {
        let amount = shown.entry(event.key).or_insert(0.0);
        if *amount < 1.0 {
            *amount = (*amount + by).min(1.0);
            return true;
        }
    }
    false
}

fn all_of(story: &Story) -> Amounts {
    story.events.iter().map(|e| (e.key, 1.0)).collect()
}

fn line(case: &'static Case, key: Key) -> &'static Line {
    let found = case.lines.iter().find(|l| l.key == key);
    found.expect("every event has its line")
}

impl Because {
    pub fn new(page: usize) -> Result<Self, Failure> {
        let teller = Teller::new()?;
        let mut scene = Scene::default();
        let shapes = Shapes::new(&mut scene);
        scene.beyond = Some(Box::new(scene.clone()));
        let mut game = Self {
            teller,
            case: 0,
            first: Story::default(),
            story: Story::default(),
            shown: Amounts::new(),
            rooms: Default::default(),
            pulled: None,
            tried: HashMap::new(),
            cards: [true; 3],
            pulls: 0,
            mode: Mode::Opening(0.0),
            target: None,
            feet: [Vec3::ZERO; 2],
            yaw: 0.0,
            pitch: 0.0,
            over: 0.0,
            clock: 0.0,
            seconds: 0.0,
            scene,
            shapes,
        };
        game.open(page.min(LAST));
        Ok(game)
    }

    fn case(&self) -> &'static Case {
        &CASES[self.case]
    }

    /// Goes to a page, as it first happened.
    fn open(&mut self, case: usize) {
        self.case = case;
        self.first = self.tell(None);
        self.story = self.first.clone();
        self.shown = all_of(&self.first);
        for room in &mut self.rooms {
            room.1 = all_of(&room.0);
        }
        self.pulled = None;
        self.tried.clear();
        self.mode = Mode::Opening(0.0);
        self.target = None;
        let page = self.case();
        self.feet = [Vec3::from(page.start); 2];
        self.look_at(Vec3::from(page.look));
        self.over = 0.0;
    }

    /// Runs the page again, without one of its events.
    fn tell(&mut self, never: Option<Key>) -> Story {
        if self.case < LAST {
            return self.teller.tell(self.case(), never.as_slice(), &[]);
        }
        let all = pages(&self.teller, never, self.cards);
        let known: Vec<(&str, Page)> = all.iter().map(|p| (p.0, p.1)).collect();
        let story = self.teller.tell(self.case(), never.as_slice(), &known);
        for (room, page) in self.rooms.iter_mut().zip(all) {
            room.0 = page.2;
        }
        story
    }

    fn eye(&self) -> Vec3 {
        self.feet[1] + Vec3::Y * EYES
    }

    fn look_at(&mut self, at: Vec3) {
        let way = (at - self.eye()).normalize();
        self.yaw = f32::atan2(-way.x, -way.z);
        self.pitch = way.y.asin();
    }

    fn facing(&self) -> Vec3 {
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(self.pitch) * Vec3::NEG_Z
    }

    fn solved(&self) -> bool {
        self.pulled.is_some() && self.story.ends_well()
    }

    fn place_of(&self, target: Target) -> Vec3 {
        let case = self.case();
        match target {
            Target::Event(i) => line(case, self.story.events[i].key).at.into(),
            Target::Card => case.card.into(),
            Target::Out => case.out.into(),
        }
    }

    /// What is nearest to the middle of the view.
    fn aim(&self) -> Option<Target> {
        let (eye, facing) = (self.eye(), self.facing());
        let mut all: Vec<Target> = (0..self.story.events.len()).map(Target::Event).collect();
        if self.solved() {
            all.extend([Target::Card, Target::Out]);
        }
        let off = |t: &Target| {
            let way = (self.place_of(*t) - eye).normalize_or_zero();
            // Whoever is done here wants to leave, not to look around.
            let eager = if matches!(t, Target::Event(_)) {
                0.0
            } else {
                0.12
            };
            way.angle_between(facing) - eager
        };
        let nearest = all.into_iter().min_by(|a, b| off(a).total_cmp(&off(b)))?;
        (off(&nearest) < 0.15).then_some(nearest)
    }

    fn walk(&mut self, tick: &Tick) {
        self.feet[0] = self.feet[1];
        let look = tick.input.motion("look");
        self.yaw -= look.x;
        self.pitch = (self.pitch - look.y).clamp(-1.3, 1.3);
        let way = tick.input.axis("move");
        let push = Quat::from_rotation_y(self.yaw) * vec3(way.x, 0.0, -way.y);
        let mut feet = self.feet[1];
        // One axis at a time, so as to slide along what is in the way.
        for step in [Vec3::X * push.x, Vec3::Z * push.z] {
            let to = feet + step * SPEED * tick.seconds;
            if let Some(floor) = self.floor(to) {
                feet = to.with_y(floor);
            }
        }
        // Steps are taken smoothly.
        let old = self.feet[1].y;
        feet.y = old + (feet.y - old).clamp(-3.0 * tick.seconds, 3.0 * tick.seconds);
        self.feet[1] = feet;
    }

    /// The ground at a place, if one can stand there coming from about this height.
    fn floor(&self, at: Vec3) -> Option<f32> {
        let blocked = sets::blocks(self.case).iter().any(|block| {
            let there = block
                .1
                .iter()
                .all(|(key, wanted)| self.shown.get(key).is_some_and(|v| *v > 0.5) == *wanted);
            let [x0, z0, x1, z1] = block.0;
            let r = 0.22;
            let within = |p: Vec3| p.x > x0 - r && p.x < x1 + r && p.z > z0 - r && p.z < z1 + r;
            // Whoever a taxi was put back on top of may still walk out of it.
            there && within(at) && !within(self.feet[1])
        });
        // Only what is on the same floor is in the way.
        let upstairs = self.case == 2 && at.y > 2.0;
        if blocked && !upstairs {
            return None;
        }
        let floors = sets::floors(self.case, at).into_iter();
        floors
            .filter(|f| (f - at.y).abs() < 0.45)
            .max_by(f32::total_cmp)
    }

    /// Takes one event away, and sees what comes of it.
    fn pull(&mut self, key: Key) {
        self.pulls += 1;
        let story = self.tell(Some(key));
        let shot = |key, happens, lasts| Shot {
            key,
            happens,
            cut: false,
            lasts,
        };
        let mut shots = vec![Shot {
            cut: true,
            ..shot(key, false, 1.2)
        }];
        let gone = self.first.events.iter().rev().map(|e| e.key);
        let gone = gone.filter(|k| *k != key && story.find(*k).is_none());
        shots.extend(gone.map(|key| shot(key, false, 0.5)));
        shots.push(shot(key, false, 1.0));
        let new = story.events.iter().map(|e| e.key);
        let new = new.filter(|k| self.first.find(*k).is_none());
        shots.extend(new.map(|key| shot(key, true, 1.6)));
        // The end is always worth a look, even if it is the same as before.
        if let Some(end) = story.end() {
            let key = story.events[end].key;
            shots.retain(|s| s.key != key || !s.happens);
            shots.push(shot(key, true, 3.6));
            self.tried.insert(shots[0].key, line(self.case(), key).says);
        }
        self.pulled = Some(key);
        self.story = story;
        self.mode = Mode::Telling {
            shots,
            number: 0,
            time: 0.0,
        };
    }

    fn act(&mut self) {
        match self.target {
            Some(Target::Card) => {
                self.cards[self.case] = true;
                self.mode = Mode::Turning(0.0);
            }
            Some(Target::Out) => {
                self.cards[self.case] = false;
                self.mode = Mode::Turning(0.0);
            }
            _ if self.solved() => {}
            _ if self.pulled.is_some() => {
                self.pulled = None;
                self.story = self.tell(None);
                self.mode = Mode::PuttingBack;
            }
            Some(Target::Event(i)) if Some(i) != self.story.harm => {
                self.pull(self.story.events[i].key);
            }
            _ => {}
        }
    }

    fn tell_on(&mut self, seconds: f32, skip: bool) {
        let Mode::Telling {
            shots,
            number,
            time,
        } = &mut self.mode
        else {
            return;
        };
        let shot = shots[*number];
        *time += seconds;
        let part = (*time / (shot.lasts * 0.62).min(1.15)).min(1.0);
        let amount = self.shown.entry(shot.key).or_insert(0.0);
        // What was there all along is only looked at.
        *amount = if shot.cut {
            *amount
        } else if shot.happens {
            amount.max(part)
        } else {
            amount.min(1.0 - part)
        };
        if !shot.cut {
            self.clock += if shot.happens { seconds } else { -seconds };
        }
        if *time > shot.lasts || (skip && *time > 0.15) {
            if !shot.cut {
                *amount = if shot.happens { 1.0 } else { 0.0 };
            }
            *time = 0.0;
            *number += 1;
            if *number == shots.len() {
                self.shown = all_of(&self.story);
                let done = self.case == LAST && self.story.ends_well();
                self.mode = if done { Mode::End(0.0) } else { Mode::Walking };
                if self.solved() {
                    // Turned to whoever is saved, and a little to the way out, so that both
                    // choices are seen.
                    self.look_at(self.case().out.into());
                    let out = self.yaw;
                    self.look_at(self.case().card.into());
                    let way = (out - self.yaw + PI).rem_euclid(TAU) - PI;
                    self.yaw += way.clamp(-0.2, 0.2);
                }
            }
        }
    }
}

impl Game for Because {
    fn bindings(&self) -> Bindings {
        bindings()
    }

    fn tick(&mut self, tick: &Tick) {
        self.seconds += tick.seconds;
        let act = tick.input.pressed("pull");
        self.feet[0] = self.feet[1];
        if tick.input.pressed("again")
            && !matches!(
                self.mode,
                Mode::Opening(_) | Mode::Turning(_) | Mode::End(_)
            )
        {
            self.open(self.case);
            self.mode = Mode::Walking;
            return;
        }
        for (room, case) in self.rooms.iter_mut().zip(&CASES) {
            follow(&mut room.1, &room.0, case.lines, tick.seconds * 3.0);
        }
        let mut stepped_back = false;
        match &mut self.mode {
            Mode::Opening(time) => {
                *time += tick.seconds;
                if *time > OPENING || (act && *time > 0.3) {
                    // With no card left, nobody ever comes.
                    let quiet = self.case == LAST && self.story.ends_well();
                    self.mode = if quiet { Mode::End(0.0) } else { Mode::Walking };
                }
            }
            Mode::Walking => {
                stepped_back = tick.input.held("back");
                self.walk(tick);
                self.target = self.aim();
                if act {
                    self.act();
                }
            }
            Mode::Telling { .. } => self.tell_on(tick.seconds, act),
            Mode::PuttingBack => {
                self.walk(tick);
                self.target = None;
                self.clock -= tick.seconds;
                let lines = self.case().lines;
                if !follow(&mut self.shown, &self.story, lines, tick.seconds * 5.0) {
                    self.mode = Mode::Walking;
                }
            }
            Mode::Turning(time) => {
                *time += tick.seconds;
                if *time > 0.9 {
                    self.open(self.case + 1);
                }
            }
            Mode::End(time) => {
                *time += tick.seconds;
                self.clock += tick.seconds;
                if act && *time > 4.0 {
                    self.pulls = 0;
                    self.cards = [true; 3];
                    self.open(0);
                }
            }
        }
        let goal = f32::from(u8::from(stepped_back));
        self.over += (goal - self.over) * (tick.seconds * 9.0).min(1.0);
    }

    fn view(&mut self, blend: f32) -> (&Scene, Camera) {
        let camera = self.camera(blend);
        let mut scene = std::mem::take(&mut self.scene);
        let mut beyond = scene.beyond.take().expect("made at the start");
        let mut all = std::mem::take(&mut scene.instances);
        all.clear();
        self.draw_page(&mut all, &camera);
        let windows = self.draw_sheet(&mut all, &camera, &mut beyond);
        let shown = |kind, of| self.shown.get(&(kind, of)).copied().unwrap_or(0.0);
        light(&mut scene, sets::light(self.case, &shown));
        scene.tune[0] = self.rush();
        scene.instances = all;
        scene.windows = windows;
        scene.beyond = Some(beyond);
        self.scene = scene;
        (&self.scene, camera)
    }
}

fn light(scene: &mut Scene, light: sets::Light) {
    scene.light = light.way;
    scene.lamps = light.lamps;
    scene.background = Vec3::splat(light.sky);
    scene.shadows = Some(light.reach);
    scene.lamp_color = Vec3::splat(0.2);
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Because {
    /// The shot being shown, how long it has been, and its number.
    fn shot(&self) -> Option<(Shot, f32, usize)> {
        match &self.mode {
            Mode::Telling {
                shots,
                number,
                time,
            } => Some((shots[*number], *time, *number)),
            _ => None,
        }
    }

    fn camera(&self, blend: f32) -> Camera {
        let case = self.case();
        let [far_eye, far_target] = case.over.map(Vec3::from);
        let mut camera = Camera::new(far_eye, far_target);
        camera.fov = FOV;
        if let Some((shot, time, number)) = self.shot() {
            // Each picture leans its own way, and closes in.
            let line = line(case, shot.key);
            let (eye, at) = (Vec3::from(line.eye), Vec3::from(line.at));
            let close = if shot.happens { 0.04 * time } else { 0.0 };
            camera.eye = eye.lerp(at, close.min(0.16));
            camera.target = at - Vec3::Y * 0.35;
            let lean = [0.09, -0.07, 0.05, -0.10][number % 4];
            camera.up = vec3(lean, 1.0, 0.0);
            return camera;
        }
        match self.mode {
            Mode::Opening(time) => {
                camera.eye = far_eye.lerp(far_target, 0.02 * time);
            }
            Mode::End(time) => {
                camera.eye = far_eye.lerp(far_target, 0.12 - 0.012 * time.min(10.0));
            }
            _ => {
                let eye = self.feet[0].lerp(self.feet[1], blend) + Vec3::Y * EYES;
                let t = smooth(self.over);
                camera.eye = eye.lerp(far_eye, t);
                camera.target = (eye + self.facing() * 4.0).lerp(far_target, t);
            }
        }
        camera
    }

    /// Lines that rush in from the edges when something hits.
    fn rush(&self) -> Vec4 {
        let mut strength: f32 = 0.0;
        if let Some((shot, time, _)) = self.shot()
            && shot.happens
            && shot.lasts > 1.0
        {
            strength = smooth(time * 5.0) * (1.0 - 0.4 * smooth(time - 1.2));
            if self.story.fine == self.story.find(shot.key) {
                strength = 0.0;
            }
        }
        Vec4::new(0.5, 0.47, strength, (self.seconds * 9.0).floor() % 64.0)
    }

    fn draw_set(&self, draw: &mut Draw) {
        let shown = |kind, of| self.shown.get(&(kind, of)).copied().unwrap_or(0.0);
        sets::draw(self.case, draw, &shown, self.clock);
    }

    fn draw_you(&self, draw: &mut Draw) {
        let (feet, yaw) = (self.feet[1], self.yaw);
        draw.person(placed(feet, yaw), STAND, DETECTIVE);
    }

    fn draw_page(&self, all: &mut Vec<winter::render::Instance>, camera: &Camera) {
        let mut draw = Draw::new(&self.shapes, all);
        self.draw_set(&mut draw);
        let outside = !matches!(self.mode, Mode::Walking | Mode::PuttingBack) || self.over > 0.3;
        if outside && camera.eye.distance(self.eye()) > 1.6 {
            self.draw_you(&mut draw);
        }
        if !matches!(self.mode, Mode::Opening(_) | Mode::End(_)) {
            self.draw_threads(&mut draw, camera);
        }
        if let Some((shot, time, _)) = self.shot()
            && shot.happens
        {
            let line = line(self.case(), shot.key);
            sound(&mut draw, line, camera.eye, smooth(time * 6.0));
        }
    }

    /// Everything that led to an event.
    fn ancestry(&self, of: usize) -> HashSet<usize> {
        let mut all = HashSet::from([of]);
        let mut next = vec![of];
        while let Some(event) = next.pop() {
            for cause in &self.story.events[event].causes {
                if all.insert(*cause) {
                    next.push(*cause);
                }
            }
        }
        all
    }

    fn draw_threads(&self, draw: &mut Draw, camera: &Camera) {
        let case = self.case();
        let there = |key: &Key| self.shown.get(key).copied().unwrap_or(0.0);
        let aimed = match self.target {
            Some(Target::Event(i)) if self.shot().is_none() => Some(i),
            _ => None,
        };
        let led = aimed.map(|i| self.ancestry(i)).unwrap_or_default();
        // While something is being undone, it is still the old story.
        let undoing = self.shot().is_some_and(|s| !s.0.happens);
        let story = if undoing { &self.first } else { &self.story };
        for (i, event) in story.events.iter().enumerate() {
            let amount = there(&event.key);
            if amount <= 0.0 {
                continue;
            }
            let to = Vec3::from(line(case, event.key).at);
            for &cause in &event.causes {
                let cause_key = story.events[cause].key;
                if there(&cause_key) <= 0.5 {
                    continue;
                }
                let from = Vec3::from(line(case, cause_key).at);
                let hot = led.contains(&i) && aimed.is_some();
                let leads = aimed == Some(cause);
                let thick = match (aimed, hot || leads) {
                    (Some(_), true) => 2.6,
                    (Some(_), false) => 0.8,
                    _ => 1.6,
                };
                self.thread(draw, from, to, thick, amount, camera);
            }
            // The first thread of all comes from somewhere else.
            if self.case < LAST && event.key == case.lines[0].key {
                let away = to + vec3(-1.2, 7.5, 3.0);
                self.thread(draw, away, to, 1.6, amount, camera);
            }
            self.number(draw, i, story, to, aimed == Some(i), camera);
        }
        if self.solved() && self.shot().is_none() {
            for target in [Target::Card, Target::Out] {
                let at = self.place_of(target);
                let grow = if self.target == Some(target) {
                    1.5
                } else {
                    1.1
                };
                let size = at.distance(camera.eye).clamp(1.5, 8.0) * 0.035 * grow;
                let to = towards(at, camera.eye) * Mat4::from_scale(Vec3::splat(size));
                let hop = Mat4::from_rotation_z((self.seconds * 3.0).sin() * 0.06);
                let shape = |z: f32, w: f32, h: f32| {
                    Mat4::from_translation(Vec3::Z * z) * Mat4::from_scale(vec3(w, h, 1.0))
                };
                draw.next().card(to * hop * shape(0.0, 4.3, 2.7), INK);
                draw.card(to * hop * shape(0.05, 4.0, 2.4), PAPER);
                let word = if target == Target::Card {
                    "CARD"
                } else {
                    "OUT"
                };
                let up = to * hop * Mat4::from_translation(Vec3::Z * 0.1);
                draw.sign(word, up, 1.0, INK, None);
            }
        }
    }

    /// A string that hangs a little, with arrows that run from cause to effect. `thick` is
    /// about in pixels, however far away it is.
    fn thread(&self, draw: &mut Draw, a: Vec3, b: Vec3, thick: f32, amount: f32, camera: &Camera) {
        const PARTS: usize = 14;
        let sag = 0.06 * a.distance(b).min(3.0);
        let at = |t: f32| a.lerp(b, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t);
        // Not yet pulled tight, or cut and falling away.
        let end = amount.clamp(0.0, 1.0);
        // They stop short of the numbers, which are the size `number` makes them.
        let edge =
            |p: Vec3| (p.distance(camera.eye).clamp(1.2, 9.0) * 0.03 / a.distance(b)).min(0.4);
        let (first, last) = (edge(a), 1.0 - edge(b));
        let at = |t: f32| at(first + (last - first) * t);
        for k in 0..PARTS {
            let (s, t) = (k as f32 / PARTS as f32, (k + 1) as f32 / PARTS as f32);
            if s < end {
                let thick = thick * at(s).distance(camera.eye).max(0.8) * 0.0011;
                draw.next().thread(at(s), at(t.min(end)), thick, RED);
            }
        }
        for k in 0..2 {
            let t = (self.seconds * 0.35 + k as f32 * 0.5).fract();
            if t < end - 0.05 && t > 0.06 {
                let way = (at(t + 0.03) - at(t)).normalize_or(Vec3::Y);
                let size = at(t).distance(camera.eye).max(0.8) * 0.0034;
                draw.next()
                    .arrow(at(t), way, size * (1.0 + thick * 0.4), RED);
            }
        }
    }

    fn number(
        &self,
        draw: &mut Draw,
        i: usize,
        story: &Story,
        at: Vec3,
        aimed: bool,
        camera: &Camera,
    ) {
        let key = story.events[i].key;
        let grow = if aimed { 1.5 } else { 1.0 };
        // Nearer than it seems, so that it lies over the threads.
        let at = at.lerp(camera.eye, 0.07);
        let size = at.distance(camera.eye).clamp(1.2, 9.0) * 0.026 * grow;
        let to = towards(at, camera.eye) * Mat4::from_scale(Vec3::splat(size));
        let disc =
            |z: f32, r: f32| Mat4::from_translation(Vec3::Z * z) * Mat4::from_scale(Vec3::splat(r));
        let end = Some(i) == story.harm;
        let tried = self.tried.contains_key(&key) || end;
        let (back, front) = if tried { (INK, PAPER) } else { (PAPER, INK) };
        let pulled = self.shot().is_some_and(|s| s.2 == 0 && s.0.key == key);
        draw.next();
        draw.disc(
            to * disc(0.0, 1.32),
            if aimed || pulled { RED } else { front },
        );
        draw.disc(to * disc(0.04, 1.12), back);
        let text = if end { "X".into() } else { (i + 1).to_string() };
        let up = to * Mat4::from_translation(Vec3::Z * 0.08);
        draw.sign(&text, up, 1.15, front, None);
    }

    /// The page in front of the scene. Returns the windows that its panels need.
    fn draw_sheet(
        &self,
        all: &mut Vec<winter::render::Instance>,
        camera: &Camera,
        beyond: &mut Scene,
    ) -> Vec<Window> {
        let case = self.case();
        let mut draw = Draw::new(&self.shapes, all);
        for _ in 0..4000 {
            // Well clear of everything in the scene.
            draw.next();
        }
        let mut sheet = Sheet::new(&mut draw, camera);
        let mut windows = Vec::new();
        // The panels that are wanted, which event each shows, and what it is called.
        let mut panels: Vec<([f32; 4], Key, String)> = Vec::new();
        let edge = 18.0;
        match &self.mode {
            Mode::Opening(time) => {
                sheet.frame([edge; 4]);
                let mut lines = vec![(case.name.to_string(), RED)];
                for (i, text) in case.intro.iter().filter(|t| !t.is_empty()).enumerate() {
                    if *time > 0.8 + i as f32 * 1.4 {
                        let quiet = self.case == LAST && self.story.ends_well();
                        let text = match i {
                            _ if !quiet => text,
                            0 => "MY OFFICE. MY DESK. MY HAT. IT IS LATE.",
                            _ => "I LEFT NO CARDS. NOBODY KNOCKS.",
                        };
                        lines.push((text.to_string(), INK));
                    }
                }
                sheet.caption(&lines, 48.0, 744.0 - lines.len() as f32 * 6.0, 22.0);
                if self.case == 0 {
                    title(&mut sheet, 1130.0, smooth(*time * 0.9));
                }
            }
            Mode::Telling { shots, number, .. } => {
                sheet.turn([0.006, -0.008, 0.009, -0.005][number % 4]);
                sheet.frame([edge + 6.0; 4]);
                sheet.turn(0.0);
                self.tell_sheet(&mut sheet, shots, *number, &mut panels);
            }
            Mode::End(time) => {
                sheet.frame([edge; 4]);
                self.end_sheet(&mut sheet, *time);
            }
            Mode::Turning(time) => {
                let x = WIDE * (1.0 - smooth(*time / 0.8));
                sheet.frame([edge; 4]);
                sheet.fill(x - 8.0, -900.0, 4000.0, 2700.0, INK);
                sheet.fill(x, -900.0, 4000.0, 2700.0, PAPER);
            }
            Mode::Walking | Mode::PuttingBack => {
                sheet.frame([edge; 4]);
                self.walk_sheet(&mut sheet, &mut panels);
            }
        }
        for (i, (rect, key, name)) in panels.iter().take(3).enumerate() {
            let line = line(case, *key);
            let (eye, at) = (Vec3::from(line.eye), Vec3::from(line.at));
            let look = at - Vec3::Y * 0.3;
            if self.case < LAST {
                windows.push(sheet.panel(i, *rect, eye, look));
            }
            let color = if name.starts_with("BECAUSE") {
                RED
            } else {
                INK
            };
            sheet.caption(
                &[(name.clone(), color)],
                rect[0] - 8.0,
                rect[1] - 20.0,
                17.0,
            );
            let says = sheet.wrap(line.says, 13.0, rect[2] - 34.0);
            let says: Vec<_> = says.into_iter().map(|l| (l, INK)).collect();
            let tall = 13.0 * (1.62 * says.len() as f32 + 0.95);
            sheet.caption(&says, rect[0] + 6.0, rect[1] + rect[3] - tall - 6.0, 13.0);
        }

        // What the panels look at.
        beyond.instances.clear();
        let mut draw = Draw::new(&self.shapes, &mut beyond.instances);
        let shown = |kind, of| self.shown.get(&(kind, of)).copied().unwrap_or(0.0);
        if self.case == LAST {
            windows.clear();
            windows.extend(self.pictures(&mut draw, all));
            light(beyond, self.picture_light());
        } else if !windows.is_empty() {
            self.draw_set(&mut draw);
            self.draw_you(&mut draw);
            for (_, key, _) in panels.iter().take(3) {
                let line = line(case, *key);
                let at = Vec3::from(line.at);
                let i = self.story.find(*key);
                if let Some(i) = i {
                    let eye = Camera::new(line.eye.into(), at);
                    self.number(&mut draw, i, &self.story, at, false, &eye);
                }
            }
            light(beyond, sets::light(self.case, &shown));
        }
        windows
    }

    fn picture_light(&self) -> sets::Light {
        let mut light = sets::light(0, &|_, _| 0.0);
        light.lamps.truncate(3);
        let street = sets::light(1, &|_, _| 0.0).lamps;
        let hotel = sets::light(2, &|_, _| 0.0).lamps;
        for (i, lamps) in [(1, &street[..2]), (2, &hotel[2..])] {
            for lamp in lamps {
                let mut lamp = *lamp;
                lamp.position += OFFSETS[i];
                lamp.reach *= 1.4;
                light.lamps.push(lamp);
            }
        }
        light.lamps.truncate(8);
        light.sky = 0.0;
        light.reach = (vec3(0.0, 4.0, 0.0), 46.0);
        light
    }

    /// The other three pages, small and whole behind the wall of the office, as each now
    /// ends.
    fn pictures(&self, draw: &mut Draw, all: &mut Vec<winter::render::Instance>) -> Vec<Window> {
        let mut windows = Vec::new();
        for (i, room) in self.rooms.iter().enumerate() {
            draw.origin = Mat4::from_translation(OFFSETS[i]);
            let shown = |kind, of| room.1.get(&(kind, of)).copied().unwrap_or(0.0);
            sets::draw(i, draw, &shown, self.clock);
            let (front, middle, wide) = [(3.5, 1.5, 10.6), (5.2, 2.2, 13.0), (5.0, 2.8, 13.6)][i];
            let small = PICTURE_SIZE[0] / wide;
            let focus = OFFSETS[i] + vec3(-0.2, middle, front);
            let through = Mat4::from_translation(PICTURES[i])
                * Mat4::from_rotation_x(0.30)
                * Mat4::from_scale(Vec3::splat(small))
                * Mat4::from_translation(-focus);
            windows.push(Window {
                through,
                clip: Vec3::ZERO.extend(1.0),
                beyond: true,
                strength: 1.0,
                ripple: 0.0,
            });
            let mut here = Draw::new(&self.shapes, all);
            let size = vec3(PICTURE_SIZE[0], PICTURE_SIZE[1], 1.0);
            let to = Mat4::from_translation(PICTURES[i]) * Mat4::from_scale(size);
            here.next().card(to, PAPER).window = Some(i as u8);
            here.all.last_mut().expect("just added").surface = WINDOW;
        }
        windows
    }

    fn walk_sheet(&self, sheet: &mut Sheet, panels: &mut Vec<([f32; 4], Key, String)>) {
        let case = self.case();
        // A dot to aim with.
        if self.over < 0.3 && !matches!(self.target, Some(Target::Event(_))) {
            sheet.fill(WIDE * 0.5 - 5.0, HIGH * 0.5 - 5.0, 10.0, 10.0, INK);
            sheet.fill(WIDE * 0.5 - 3.0, HIGH * 0.5 - 3.0, 6.0, 6.0, PAPER);
        }
        let failed = self.tried.len();
        let mut told: Vec<(String, Vec3)> = Vec::new();
        let mut say = |text: &str, color| told.push((text.to_string(), color));
        if self.solved() {
            say("NOBODY DIES. THAT IS THE ONE.", RED);
            say("LEAVE YOUR CARD, OR JUST LEAVE.", INK);
        } else if self.pulled.is_some() {
            say("NOT THAT ONE. THIS IS WHAT HAPPENS INSTEAD.", INK);
            say("E / SQUARE: PUT IT BACK", RED);
        } else if matches!(self.mode, Mode::PuttingBack) {
            say("AS IT WAS.", INK);
        } else if failed >= 3 {
            for part in sheet.wrap(case.hint, 17.0, 900.0) {
                say(&part, INK);
            }
        } else if failed == 0 {
            match self.case {
                0 => {
                    say(
                        "AIM AT A NUMBER. THE RED THREADS SAY WHAT LED TO WHAT.",
                        INK,
                    );
                    say("TAKE ONE THING AWAY SO THAT NOBODY DIES.", RED);
                }
                1 => say("TAKE ONE THING AWAY SO THAT NOBODY IS HURT.", RED),
                2 => say("TAKE ONE THING AWAY SO THAT EVERYBODY LIVES.", RED),
                _ => say("THAT IS YOU, AT THE DESK. TAKE ONE THING AWAY.", RED),
            }
        }
        if !told.is_empty() {
            sheet.caption(&told, 40.0, 40.0, 17.0);
        }
        if self.over < 0.3 && self.pulls < 3 {
            let hint = "HOLD Q / L2: SEE IT ALL";
            let wide = sheet.width(hint, 13.0) + 20.0;
            sheet.caption(&[(hint.into(), INK)], WIDE - 44.0 - wide, 40.0, 13.0);
        }
        if self.over > 0.3 {
            return;
        }

        let act = "E / SQUARE: ";
        let mut lines: Vec<(String, Vec3)> = Vec::new();
        let mut because = Vec::new();
        let mut so = None;
        match self.target {
            None => return,
            Some(Target::Card) => {
                lines.push(("THEY SHOULD KNOW WHO DID THIS FOR THEM.".into(), INK));
                lines.push((format!("{act}LEAVE YOUR CARD"), RED));
            }
            Some(Target::Out) => {
                lines.push(("NOBODY NEEDS TO KNOW.".into(), INK));
                lines.push((format!("{act}WALK AWAY"), RED));
            }
            Some(Target::Event(i)) => {
                let event = &self.story.events[i];
                let own = line(case, event.key);
                let end = Some(i) == self.story.harm;
                let number = if end { "X".into() } else { (i + 1).to_string() };
                lines.extend(
                    sheet
                        .wrap(&format!("{number}. {}", own.says), 19.0, 620.0)
                        .into_iter()
                        .map(|l| (l, INK)),
                );
                because = event.causes.clone();
                let text = |i: &usize| line(case, self.story.events[*i].key).says;
                if because.is_empty() || self.case == LAST {
                    let causes: Vec<&str> = because.iter().map(text).collect();
                    let why = match causes[..] {
                        [] if own.why.is_empty() => "THAT IS JUST HOW IT IS",
                        [] => own.why,
                        _ => &causes.join(", AND "),
                    };
                    let why = format!("BECAUSE {why}.");
                    lines.extend(sheet.wrap(&why, 14.0, 460.0).into_iter().map(|l| (l, RED)));
                }
                let events = self.story.events.iter();
                so = events
                    .enumerate()
                    .filter(|(_, e)| e.causes.contains(&i))
                    .map(|(i, _)| i)
                    .next();
                if let Some(result) = self.tried.get(&event.key) {
                    let text = format!("TRIED THAT: {result}.");
                    lines.extend(sheet.wrap(&text, 14.0, 460.0).into_iter().map(|l| (l, INK)));
                }
                if self.solved() || self.pulled.is_some() {
                } else if end {
                    lines.push(("THIS CANNOT BE PULLED. ONLY WHAT LED TO IT.".into(), INK));
                } else {
                    lines.push((format!("{act}PULL THIS THREAD"), RED));
                }
            }
        }
        let high = 17.0;
        let widths = lines.iter().map(|l| sheet.width(&l.0, high));
        let wide = widths.fold(0.0, f32::max) + 26.0;
        let tall = high * (1.62 * lines.len() as f32 + 0.95);
        sheet.caption(&lines, (WIDE - wide) * 0.5, 856.0 - tall, high);

        // The strip along the bottom: what it came from on the left, and what came of it
        // on the right.
        if self.case == LAST {
            return;
        }
        let (w, h) = (330.0, 206.0);
        let y = 856.0 - h - 8.0;
        let key = |i: usize| self.story.events[i].key;
        let many = because.len();
        for (n, cause) in because.into_iter().enumerate().take(3) {
            // The last of three goes where the effect would.
            let rect = match n {
                0 => [52.0, y, w, h],
                1 => [52.0, y - h - 40.0, w, h],
                _ => [WIDE - 52.0 - w, y, w, h],
            };
            let name = if n == 0 { "BECAUSE" } else { "BECAUSE ALSO" };
            panels.push((rect, key(cause), name.into()));
        }
        if let Some(so) = so
            && many < 3
        {
            panels.push(([WIDE - 52.0 - w, y, w, h], key(so), "AND SO".into()));
        }
    }

    fn tell_sheet(
        &self,
        sheet: &mut Sheet,
        shots: &[Shot],
        number: usize,
        panels: &mut Vec<([f32; 4], Key, String)>,
    ) {
        let case = self.case();
        let shot = shots[number];
        let own = line(case, shot.key);
        let last = number + 1 == shots.len();
        if !shot.happens {
            let high = if shot.cut { 26.0 } else { 20.0 };
            let lines = [(own.says.to_string(), INK)];
            sheet.caption(&lines, 60.0, 60.0, high);
            sheet.strike(
                54.0,
                60.0 + high * 1.2,
                sheet.width(own.says, high) + high * 1.9,
            );
            if shot.cut {
                sheet.shout("SNIP", 1330.0, 770.0, 110.0, RED, INK);
            }
            return;
        }
        let mut lines = vec![(format!("{}.", own.says), INK)];
        let event = self.story.find(shot.key).map(|i| &self.story.events[i]);
        let causes = event.map(|e| e.causes.clone()).unwrap_or_default();
        let because: Vec<&str> = causes
            .iter()
            .map(|c| line(case, self.story.events[*c].key).says)
            .collect();
        if !because.is_empty() {
            let text = format!("BECAUSE {}.", because.join(", AND "));
            let wrapped = sheet.wrap(&text, 19.0, 1240.0);
            lines.extend(wrapped.into_iter().map(|l| (l, RED)));
        }
        if !own.why.is_empty() {
            lines.push((format!("{}.", own.why), INK));
        }
        sheet.caption(&lines, 60.0, 60.0, 19.0);
        if last {
            let same = self.first.harm.map(|h| self.first.events[h].key) == Some(shot.key);
            let (text, color) = match self.story.ends_well() {
                true => ("ALL IS WELL", PAPER),
                false if same => ("NO DIFFERENCE", PAPER),
                false => ("NO BETTER", PAPER),
            };
            let wide = sheet.width(text, 74.0);
            sheet.shout(text, 1530.0 - wide * 0.5, 790.0, 74.0, color, INK);
        }
        // The page fills up with what has just happened. The last one has pictures already.
        if self.case == LAST {
            return;
        }
        let before = shots[..number].iter().filter(|s| s.happens);
        let recent: Vec<Key> = before.map(|s| s.key).collect();
        for (n, key) in recent.iter().rev().take(3).rev().enumerate() {
            let rect = [56.0 + n as f32 * 252.0, 690.0, 216.0, 146.0];
            panels.push((rect, *key, format!("{}", n + 1)));
        }
        for panel in panels.iter_mut() {
            panel.2 = self.story.find(panel.1).map_or(0, |i| i + 1).to_string();
        }
    }

    fn end_sheet(&self, sheet: &mut Sheet, time: f32) {
        let quiet = self.pulled.is_none();
        let first = if quiet {
            "NOBODY CAME. THREE PEOPLE WENT ON LIVING, AND NEVER WONDERED WHY."
        } else {
            "NO CARDS. NO NAME. HE NEVER FOUND ME. THEY NEVER THANKED ME."
        };
        let pulls = match self.pulls {
            1 => "ONE THREAD PULLED.".into(),
            n => format!("{n} THREADS PULLED."),
        };
        let all = [
            (first.to_string(), INK),
            (pulls, INK),
            ("ALL OF IT HAPPENED BECAUSE OF YOU.".into(), RED),
            ("E / SQUARE: FROM THE BEGINNING".into(), INK),
        ];
        let count = ((time - 0.6) / 1.1).clamp(0.0, 4.0) as usize;
        if count > 0 {
            sheet.caption(&all[..count], 60.0, 690.0, 22.0);
        }
        if time > 3.4 {
            title(sheet, WIDE * 0.5, smooth(time - 3.6));
        }
    }

    pub fn describe(&self) -> String {
        let end = self.story.end().map(|e| self.story.events[e].key);
        format!(
            "page {}, at {:?}, aimed at {:?}, without {:?}: {end:?}, {} pulled, cards {:?}, {:?}",
            self.case + 1,
            self.feet[1],
            self.target,
            self.pulled,
            self.pulls,
            self.cards,
            self.mode
        )
    }
}

fn title(sheet: &mut Sheet, x: f32, underlined: f32) {
    let wide = sheet.width("BECAUSE", 110.0);
    sheet.fill(
        x - wide * 0.5 - 20.0,
        192.0,
        (wide + 40.0) * underlined,
        12.0,
        RED,
    );
    sheet.shout("BECAUSE", x, 118.0, 110.0, PAPER, INK);
}

/// Where each of the three pages stands, so that all fit in one scene.
const OFFSETS: [Vec3; 3] = [
    vec3(0.0, 0.0, 26.0),
    vec3(-14.0, 0.0, -18.0),
    vec3(18.0, 0.0, -14.0),
];

/// Faces a camera, upright.
fn towards(at: Vec3, eye: Vec3) -> Mat4 {
    let way = eye - at;
    let yaw = f32::atan2(way.x, way.z);
    let pitch = -way.y.atan2(way.with_y(0.0).length());
    Mat4::from_translation(at) * Mat4::from_rotation_y(yaw) * Mat4::from_rotation_x(pitch)
}

/// The noise something makes, drawn in the air next to it.
fn sound(draw: &mut Draw, line: &Line, eye: Vec3, grown: f32) {
    let at = Vec3::from(line.at);
    let far = at.distance(eye);
    let lean = (line.at[0] * 7.0 + line.at[2] * 3.0).sin() * 0.16;
    let side = towards(at, eye);
    let size = far * 0.088 * grown.max(0.01);
    let up = Mat4::from_translation(vec3(far * 0.14, far * 0.13, far * 0.05));
    let to = side * up * Mat4::from_rotation_z(lean + 0.08);
    draw.next().sign(line.sound, to, size, PAPER, Some(INK));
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
            &[MotionSource::Mouse(0.0022), MotionSource::RightStick(2.2)],
        )
        .action(
            "pull",
            &[
                key(KeyCode::KeyE),
                mouse(MouseButton::Left),
                pad(PadButton::West),
                pad(PadButton::South),
                pad(PadButton::RightTrigger2),
            ],
        )
        .action(
            "back",
            &[
                key(KeyCode::KeyQ),
                mouse(MouseButton::Right),
                pad(PadButton::LeftTrigger),
                pad(PadButton::LeftTrigger2),
            ],
        )
        .action("again", &[key(KeyCode::KeyR), pad(PadButton::Start)])
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use winter::app::{Script, run_script};

    use super::*;

    /// Writes a script for somebody who knows where everything is.
    struct Player {
        script: String,
        now: u32,
        at: Vec3,
        /// Yaw and pitch.
        facing: [f32; 2],
    }

    impl Player {
        fn new() -> Self {
            let mut player = Self {
                script: String::new(),
                now: 0,
                at: Vec3::ZERO,
                facing: [0.0; 2],
            };
            player.begin(0);
            player
        }

        fn after(&mut self, ticks: u32, what: &str) {
            self.now += ticks;
            self.script += &format!("{} {what}\n", self.now);
        }

        /// A page opens, and its first look is skipped.
        fn begin(&mut self, page: usize) {
            self.at = Vec3::from(CASES[page].start) + Vec3::Y * EYES;
            self.facing = self.angles(CASES[page].look.into());
            self.after(60, "tap pull");
        }

        fn angles(&self, to: Vec3) -> [f32; 2] {
            let way = (to - self.at).normalize();
            [f32::atan2(-way.x, -way.z), way.y.asin()]
        }

        fn face(&mut self, to: Vec3) {
            let next = self.angles(to);
            let [yaw, pitch] = [0, 1].map(|i| self.facing[i] - next[i]);
            self.after(10, &format!("motion look {yaw} {pitch}"));
            self.facing = next;
        }

        fn walk(&mut self, to: Vec3) {
            let to = to.with_y(self.at.y);
            self.face(to);
            self.after(1, "axis move 0 1");
            let ticks = to.distance(self.at) / SPEED * 120.0;
            self.after(ticks as u32, "axis move 0 0");
            self.at = to;
        }

        /// Pulls a thread, and waits for all that comes of it.
        fn pull(&mut self, page: usize, key: Key) {
            self.face(line(&CASES[page], key).at.into());
            self.after(10, "tap pull");
            self.now += 2400;
        }

        /// Goes through a page the best way, leaving a card or none.
        fn solve(&mut self, page: usize, card: bool) {
            let case = &CASES[page];
            self.pull(page, case.answer);
            if page == LAST {
                return;
            }
            if !card {
                // The view has turned to the card, and a little to the way out.
                let (card, out) = (self.angles(case.card.into()), self.angles(case.out.into()));
                let way = (out[0] - card[0] + PI).rem_euclid(TAU) - PI;
                self.facing = [card[0] + way.clamp(-0.2, 0.2), card[1]];
                self.face(case.out.into());
            }
            self.after(10, "tap pull");
            self.now += 110;
            self.begin(page + 1);
        }

        fn play(mut self) -> Because {
            self.after(700, "end");
            let mut game = Because::new(0).unwrap();
            let script = Script::parse(&self.script, &bindings()).unwrap();
            run_script(&mut game, &script, Path::new("."), &crate::config()).unwrap();
            game
        }
    }

    #[test]
    fn everything_can_be_done_with_a_gamepad() {
        assert!(bindings().beyond_gamepads().is_empty());
    }

    #[test]
    fn plays_from_start_to_finish() {
        let mut player = Player::new();
        // The wrong thread first, which has to be put back.
        player.pull(0, ("Rang", "phone"));
        player.after(10, "tap pull");
        player.now += 400;
        for page in 0..=LAST {
            player.solve(page, true);
        }
        let game = player.play();
        assert!(matches!(game.mode, Mode::End(_)), "{}", game.describe());
        assert_eq!((game.case, game.pulls, game.cards), (LAST, 5, [true; 3]));
        assert_eq!(game.pulled, Some(CASES[LAST].answer));
    }

    #[test]
    fn nobody_comes_for_somebody_who_leaves_no_card() {
        let mut player = Player::new();
        for page in 0..LAST {
            player.solve(page, false);
        }
        let game = player.play();
        assert!(matches!(game.mode, Mode::End(_)), "{}", game.describe());
        assert_eq!((game.case, game.pulls, game.cards), (LAST, 3, [false; 3]));
    }

    #[test]
    fn what_came_to_rest_in_the_street_is_in_the_way() {
        let mut game = Because::new(1).unwrap();
        // The taxi by the hydrant, on the pavement, on the crossing and over the dog,
        // the piano, and the sign.
        let places = [
            [-3.8, -1.8],
            [0.6, -3.5],
            [3.1, 0.4],
            [-1.0, 0.7],
            [2.8, -3.6],
            [3.2, -4.1],
        ];
        for (pulled, solid) in [
            (None, vec![0, 4]),
            (Some(("Opened", "umbrella")), vec![0, 4]),
            (Some(("Struck", "hydrant")), vec![1]),
            (Some(("Blew", "hat")), vec![2]),
            (Some(("Swerved", "taxi")), vec![3]),
            (Some(("Dropped", "piano")), vec![0, 5]),
        ] {
            game.story = game.tell(pulled);
            game.shown = all_of(&game.story);
            let blocked = |i: &usize| {
                let [x, z] = places[*i];
                let ground = if z < -2.6 { 0.15 } else { 0.0 };
                game.floor(vec3(x, ground, z)).is_none()
            };
            let found: Vec<usize> = (0..places.len()).filter(blocked).collect();
            assert_eq!(found, solid, "without {pulled:?}");
        }
    }

    #[test]
    fn the_stairs_can_be_climbed() {
        let mut player = Player::new();
        player.walk(vec3(3.2, 0.0, 0.4));
        player.walk(vec3(-0.6, 0.0, 0.4));
        let game = player.play();
        assert!(game.feet[1].y > 1.4, "{}", game.describe());
    }
}
