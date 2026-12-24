//! A sheep in a knitted land: walking, pulling, knitting, and drawing it all.

use std::{collections::VecDeque, time::Instant};

use glam::{Quat, Vec3, vec2, vec3};
use winter::{
    app::{
        AxisSource, Bindings, Button, Game, KeyCode, MotionSource, MouseButton, PadButton, Tick,
    },
    render::{Camera, Instance, Scene},
};

use crate::{
    label::{self, Corner},
    land::{self, BUTTONS, END, HIGH, MUSTARD, SEA, SWATCHES, dye},
    look::{self, HALF, Look, Part, Sheep, cost, moved, size_of_ball, stitch_of, tune},
    world::{Face, Failure, GAUGE, Kind, Owner, PATTERNS, Pattern, Place, World},
};

const GRAVITY: f32 = 22.0;
const SPEED: f32 = 4.8;
/// A sheep hops about as high as its own knees.
const HOP: f32 = 4.7;
/// What it can step up onto.
const STEP: f32 = 0.5;
/// The most that the moth can eat.
const FULL: usize = 40;
/// The top of the window sill, under everything.
const SILL: f32 = -4.2;

/// Something you have knitted, and where it goes.
struct Work {
    cloth: usize,
    pattern: Pattern,
    way: Vec3,
    /// The middle of each row, and which way the next lies.
    rows: Vec<(Vec3, Vec3)>,
    /// What it was cast on to.
    from: usize,
    edge: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Errand {
    Away(f32),
    Eating(usize),
    Full,
    Fleeing(f32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Land,
    /// The last great pull.
    Pull,
    Knit,
    Done,
}

pub struct Selvedge {
    world: World,
    scene: Scene,
    look: Look,
    works: Vec<Work>,
    feet: [Vec3; 2],
    speed: f32,
    hopping: bool,
    facing: f32,
    steps: f32,
    pace: f32,
    call: f32,
    /// How far the view is turned aside, and tipped.
    aside: [f32; 2],
    eye: [(Vec3, Vec3); 2],
    dry: Vec3,
    seconds: f32,
    known: usize,
    chosen: usize,
    /// What is being pulled, and for how long it has been.
    pulling: Option<usize>,
    effort: f32,
    owed: f32,
    /// Whether the button was let go since something was last finished.
    fresh: bool,
    /// Where yarn is on its way to or from, and when it last was.
    strand: (Vec3, f32),
    passing: VecDeque<u8>,
    moth: Vec3,
    errand: Errand,
    grown: Vec<f32>,
    buttons: [bool; 3],
    stage: Stage,
    since: f32,
    /// What is still to be pulled at the end, the next one last.
    order: Vec<usize>,
    picture: (usize, Vec<Vec<u8>>),
    left: [usize; 17],
    news: (Vec<String>, f32),
    shown: (Vec<String>, f32),
    pub timed: bool,
    /// Whether the end plays by itself.
    pub alone: bool,
    frames: Vec<f32>,
    last: Option<Instant>,
}

impl Selvedge {
    pub fn new(along: Option<f32>) -> Result<Self, Failure> {
        let mut world = World::new()?;
        let mut scene = Scene::default();
        let look = Look::new(&mut scene);
        let along = along.unwrap_or(land::START.x);
        // What would have been found on the way.
        for c in 0..world.cloths.len() {
            let cloth = &world.cloths[c];
            if cloth.loose && cloth.middle.x < along - 4.0 {
                while world.pull(c, false).is_some() {}
            }
        }
        let known = 1 + SWATCHES.iter().filter(|s| s.1.x < along).count();
        let mut feet = land::START.with_x(along);
        feet.y = world.floor(feet, 9.0).unwrap_or(0.0);
        let mut dyes = [0; 17];
        for s in &world.stitches {
            dyes[usize::from(s.dye)] += 1;
        }
        let mut game = Self {
            grown: vec![0.0; world.flowers.len()],
            world,
            scene,
            look,
            works: Vec::new(),
            feet: [feet; 2],
            speed: 0.0,
            hopping: false,
            facing: -1.2,
            steps: 0.0,
            pace: 0.0,
            call: 0.0,
            aside: [0.0; 2],
            eye: [(Vec3::ZERO, Vec3::ZERO); 2],
            dry: feet,
            seconds: 0.0,
            known,
            chosen: known - 1,
            pulling: None,
            effort: 0.0,
            owed: 0.0,
            fresh: true,
            strand: (Vec3::ZERO, -9.0),
            passing: VecDeque::new(),
            moth: feet + vec3(12.0, 9.0, -8.0),
            errand: Errand::Away(6.0),
            buttons: [false; 3],
            stage: Stage::Land,
            since: 0.0,
            order: Vec::new(),
            picture: land::blanket(dyes),
            left: [0; 17],
            news: (Vec::new(), -9.0),
            shown: (Vec::new(), 0.0),
            timed: false,
            alone: false,
            frames: Vec::new(),
            last: None,
        };
        let goal = game.view_from(feet);
        game.eye = [goal; 2];
        Ok(game)
    }

    fn say(&mut self, lines: &[&str]) {
        self.news = (lines.iter().map(|l| l.to_string()).collect(), self.seconds);
    }

    fn pattern(&self) -> Pattern {
        PATTERNS[self.chosen].0
    }

    /// Where the middle of the fleece is, which yarn goes to and comes from.
    fn fleece(&self, feet: Vec3) -> Vec3 {
        let r = size_of_ball(self.world.yours.len());
        feet + Vec3::Y * (0.3 + r)
    }

    // ---- Walking

    fn walk(&mut self, tick: &Tick) {
        self.feet[0] = self.feet[1];
        let mut feet = self.feet[1];
        let way = tick.input.axis("move");
        let push = vec3(way.x, 0.0, -way.y);
        self.pace += (push.length() - self.pace) * (tick.seconds * 12.0).min(1.0);
        self.steps += push.length() * tick.seconds;
        if push.length() > 0.1 {
            let goal = f32::atan2(-push.x, -push.z);
            let turn = (goal - self.facing + std::f32::consts::PI)
                .rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            self.facing += turn * (tick.seconds * 14.0).min(1.0);
        }
        let under = self.world.floor(feet, feet.y + STEP);
        let resting = under.is_some_and(|f| feet.y <= f + 0.1);
        // Ribs are a ladder.
        let climbing = push.length() > 0.1
            && self
                .world
                .near(feet + push.normalize() * 0.3, 0.42)
                .any(|n| {
                    let rib = matches!(
                        self.world.stitches[n].owner,
                        Owner::Cloth(c) if self.world.cloths[c].kind == Kind::Made(Pattern::Rib)
                    );
                    let up = self.world.stitches[n].place.at.y - feet.y;
                    rib && up > 0.15 && up < 0.9
                });
        for step in [Vec3::X * push.x, Vec3::Z * push.z] {
            if step.length() < 0.02 {
                continue;
            }
            let to = feet + step * SPEED * tick.seconds;
            let ahead = to + step.normalize() * 0.25;
            // The ground ahead, seen from high above.
            let wall = |p: Vec3| {
                let high = self.world.floor(p, feet.y + 2.4);
                high.is_some_and(|f| f > feet.y + STEP)
            };
            // It will not walk off an edge, only hop.
            let falls = |p: Vec3, far: f32| {
                let floor = self.world.floor(p, feet.y + STEP);
                floor.is_none_or(|f| f < feet.y - far)
            };
            let edge = under.is_some()
                && !self.hopping
                && falls(ahead, 0.35)
                && falls(to + step.normalize() * 0.9, 1.3);
            if !wall(to) && !wall(to + step.normalize() * 0.45) && !edge {
                feet = to;
            }
        }
        if climbing {
            self.speed = 2.7;
        } else if resting && tick.input.pressed("hop") {
            self.speed = HOP;
            self.hopping = true;
        } else {
            self.speed -= GRAVITY * tick.seconds;
        }
        feet.y += self.speed * tick.seconds;
        if let Some(floor) = self.world.floor(feet, feet.y + STEP)
            && feet.y <= floor
        {
            // Lifted gently, over bumps.
            feet.y += (floor - feet.y).min(5.0 * tick.seconds);
            self.speed = self.speed.max(0.0);
            self.hopping &= self.speed > 0.0;
            let near = self.world.near(feet, 0.4).next();
            if let Some(Owner::Cloth(c)) = near.map(|n| self.world.stitches[n].owner)
                && self.world.cloths[c].kind == Kind::Land
            {
                self.dry = feet;
            }
        }
        self.feet[1] = feet;
        if feet.y < SEA - 0.6 {
            self.feet = [self.dry + Vec3::Y * 1.5; 2];
            self.speed = 0.0;
            self.say(&["WOOL AND WATER DO NOT MIX."]);
        }
    }

    // ---- Pulling

    /// Moves the working end of the yarn, for drawing.
    fn pass(&mut self, at: Vec3, dye: u8) {
        self.strand = (at, self.seconds);
        self.passing.push_front(dye);
        self.passing.truncate(40);
    }

    fn end_of(&self, cloth: usize) -> Option<Vec3> {
        let last = self.world.cloths[cloth].stitches.last()?;
        Some(self.world.stitches[*last].place.at)
    }

    /// The loose end closest by, or else that of what you knitted last, as you still
    /// hold the other end of it.
    fn loose_end(&self) -> Option<usize> {
        let feet = self.feet[1];
        let cloths = self.world.cloths.iter().enumerate();
        let near = cloths.filter(|(_, c)| c.loose).filter_map(|(i, c)| {
            let end = self.end_of(i)?;
            let far = match c.kind {
                Kind::Made(_) => (end - feet).length(),
                _ => vec2(c.middle.x - feet.x, c.middle.z - feet.z).length() + 0.3,
            };
            (far < 3.7).then_some((i, far))
        });
        let nearest = near.min_by(|a, b| a.1.total_cmp(&b.1)).map(|n| n.0);
        nearest.or_else(|| {
            let mut mine = self.works.iter().rev().map(|w| w.cloth);
            mine.find(|&c| !self.world.cloths[c].stitches.is_empty())
        })
    }

    fn pull(&mut self, tick: &Tick) {
        if tick.input.pressed("pull") {
            if self.feet[1].distance(END) < 3.4 {
                self.begin_the_end();
                return;
            }
            self.pulling = self.loose_end();
            (self.effort, self.owed) = (0.0, 1.0);
            if self.pulling.is_none() {
                self.say(&["THERE IS NO LOOSE END HERE."]);
            }
        }
        let Some(cloth) = self.pulling.filter(|_| tick.input.held("pull")) else {
            self.pulling = None;
            return;
        };
        self.effort += tick.seconds;
        self.owed += tick.seconds * (28.0 + 110.0 * self.effort).min(210.0);
        while self.owed >= 1.0 {
            self.owed -= 1.0;
            let Some(n) = self.world.pull(cloth, false) else {
                if !self.world.cloths[cloth].stitches.is_empty() {
                    self.say(&["SOMETHING STILL HANGS FROM THIS."]);
                }
                self.pulling = None;
                break;
            };
            let s = self.world.stitches[n];
            self.pass(s.place.at, s.dye);
        }
    }

    // ---- Knitting

    /// Looks ahead for an edge, or for ribs a wall. Gives where to begin, which way,
    /// and a stitch of the edge.
    fn edge(&self, pattern: Pattern) -> Option<(Vec3, Vec3, usize)> {
        let feet = self.feet[1];
        let turned = Quat::from_rotation_y(self.facing) * Vec3::NEG_Z;
        let way = if turned.x.abs() > turned.z.abs() * 0.8 {
            Vec3::X * turned.x.signum()
        } else {
            Vec3::Z * turned.z.signum()
        };
        let mut from = None;
        for k in 0..18 {
            let at = feet + way * k as f32 * 0.1;
            let wall = self
                .world
                .floor(at, feet.y + 2.4)
                .is_some_and(|f| f > feet.y + 0.8);
            if wall {
                if pattern == Pattern::Rib {
                    from = Some(at - way * 0.35);
                }
                break;
            }
            let floor = self.world.floor(at, feet.y + STEP);
            if floor.is_none_or(|f| f < feet.y - 0.6) {
                from = Some(at - way * 0.3);
                break;
            }
        }
        if pattern == Pattern::Rib {
            from = from.or(Some(feet + way * 0.5));
        }
        let from = from?.with_y(feet.y);
        let gap = |&n: &usize| self.world.stitches[n].place.at.distance_squared(from);
        let near = self.world.near(from, 0.6);
        let edge = near.min_by(|a, b| gap(a).total_cmp(&gap(b)))?;
        Some((from, way, edge))
    }

    /// Whether there is land at a place that something can be joined to.
    fn lands(&self, work: &Work, at: Vec3) -> Option<f32> {
        let others = self.world.near(at, 0.32).filter(|&n| {
            let owner = self.world.stitches[n].owner;
            owner != Owner::Cloth(work.cloth) && owner != Owner::Cloth(work.from)
        });
        let heights = others.map(|n| self.world.stitches[n].place.at.y);
        heights.max_by(f32::total_cmp)
    }

    /// Where the next row of something goes.
    fn row_after(&self, work: &Work) -> (Vec3, Vec3) {
        let n = work.rows.len();
        let (last, _) = *work.rows.last().expect("there is a first row");
        if work.pattern != Pattern::Rib {
            let droop = if work.pattern == Pattern::Plain {
                0.0026
            } else {
                0.0
            };
            let low = droop * (2 * n) as f32;
            return (last + work.way * GAUGE - Vec3::Y * low, work.way);
        }
        let top = self.lands(work, last + work.way * 0.4);
        if top.is_some_and(|top| top > last.y + 0.12) {
            return (last + Vec3::Y * GAUGE, Vec3::Y);
        }
        // Up a wall already, and now over its top. The first row always faces up.
        if work.rows[1..].iter().any(|r| r.1 == Vec3::Y) {
            return (last + work.way * GAUGE, work.way);
        }
        let step = work.way * 0.12 + Vec3::Y * 0.25;
        (last + step, step.normalize())
    }

    fn knit(&mut self, tick: &Tick) {
        if tick.input.pressed("knit") {
            self.fresh = true;
            (self.effort, self.owed) = (0.0, 1.0);
            if self.world.yours.is_empty() {
                self.say(&["YOU HAVE NO YARN. PULL A LOOSE END FIRST."]);
            }
        }
        if !tick.input.held("knit") || self.pulling.is_some() || !self.fresh {
            return;
        }
        self.effort += tick.seconds;
        self.owed += tick.seconds * (34.0 + 40.0 * self.effort).min(105.0);
        while self.owed >= 1.0 && self.fresh {
            self.owed -= 1.0;
            self.knit_one();
        }
    }

    fn knit_one(&mut self) {
        if self.world.yours.is_empty() {
            self.fresh = false;
            return;
        }
        let (feet, pattern) = (self.feet[1], self.pattern());
        let under_way = self.works.iter().rposition(|w| {
            let cloth = &self.world.cloths[w.cloth];
            let near = self.end_of(w.cloth).is_some_and(|e| e.distance(feet) < 3.9);
            near && w.pattern == pattern && !cloth.bound
        });
        let work = match under_way {
            Some(work) => work,
            None => {
                let Some((from, way, edge)) = self.edge(pattern) else {
                    // It may only be far ahead, and waiting to be caught up with.
                    let mine = self.works.iter().rev().find(|w| {
                        !self.world.cloths[w.cloth].stitches.is_empty()
                            && w.rows.iter().any(|r| r.0.distance(feet) < 2.0)
                    });
                    let bound = |w: &Work| self.world.cloths[w.cloth].bound;
                    self.fresh = mine.is_some_and(|w| w.pattern == pattern && !bound(w));
                    self.owed = self.owed.min(1.0);
                    if mine.is_none() {
                        self.say(&["GO TO AN EDGE, AND FACE OUTWARDS TO KNIT."]);
                    }
                    return;
                };
                let Some(cloth) = self.world.cast_on(edge, pattern) else {
                    self.too_far(pattern);
                    return;
                };
                let Owner::Cloth(on) = self.world.stitches[edge].owner else {
                    unreachable!("only cloth can be stood on");
                };
                let up = if pattern == Pattern::Rib {
                    Vec3::Y
                } else {
                    way
                };
                self.works.push(Work {
                    cloth,
                    pattern,
                    way,
                    rows: vec![(from + way * 0.14 + Vec3::Y * 0.02, up)],
                    from: on,
                    edge,
                });
                self.works.len() - 1
            }
        };
        let (cloth, each) = (self.works[work].cloth, cost(pattern));
        let made = self.world.cloths[cloth].stitches.len();
        let (n, k) = (made / each, made % each);
        if k == 0 && n > 0 {
            self.works[work].rows.truncate(n);
            if !self.world.next_row(cloth, pattern) {
                self.too_far(pattern);
                return;
            }
            let row = self.row_after(&self.works[work]);
            self.works[work].rows.push(row);
        }
        let w = &self.works[work];
        let (at, up) = w.rows[n];
        let place = stitch_of(pattern, n, k, at, up, w.way.cross(Vec3::Y), GAUGE);
        let under = if n == 0 {
            w.edge
        } else {
            self.world.cloths[cloth].stitches[n * each - 1 - k]
        };
        self.world.knit(cloth, place, Some(under), self.seconds);
        let n_dye = self.world.cloths[cloth]
            .stitches
            .last()
            .map(|&s| self.world.stitches[s].dye);
        self.pass(place.at, n_dye.unwrap_or(0));
        if k + 1 == each {
            self.finish_row(work);
        }
    }

    fn too_far(&mut self, pattern: Pattern) {
        self.fresh = false;
        match pattern {
            Pattern::Plain => {
                self.say(&["PLAIN KNITTING SAGS.", "IT CAN REACH NO FURTHER THAN THIS."])
            }
            Pattern::Lace => {
                self.say(&["LACE IS WEAK ON ITS OWN.", "ONLY FLOWERS CAN HOLD IT UP."])
            }
            _ => self.say(&["THIS CAN REACH NO FURTHER."]),
        }
    }

    /// What a whole row can lead to: flowers, or land on the other side.
    fn finish_row(&mut self, work: usize) {
        let w = &self.works[work];
        let (cloth, (at, _), way) = (w.cloth, *w.rows.last().expect("one was made"), w.way);
        for f in 0..self.world.flowers.len() {
            let (_, root, held) = self.world.flowers[f];
            let off = root - at;
            let along = off.dot(way).abs();
            let across = off.dot(way.cross(Vec3::Y)).abs();
            if held.is_none() && along < 0.5 && across < HALF + 0.9 {
                self.world.bloom(f, cloth, at.y);
            }
        }
        let w = &self.works[work];
        let top = self.lands(w, at + way * 0.35);
        // Ribs go on until they are level with the top.
        let above = if w.pattern == Pattern::Rib {
            0.12
        } else {
            0.45
        };
        if w.rows.len() > 2 && top.is_some_and(|top| top < at.y + above && top > at.y - 0.45) {
            self.world.bind(cloth);
            self.fresh = false;
        }
    }

    // ---- The moth

    fn fly(&mut self, tick: &Tick) {
        let feet = self.feet[1];
        if tick.input.pressed("baa") {
            self.call = 1.0;
            if self.moth.distance(feet) < 10.0 && !matches!(self.errand, Errand::Fleeing(_)) {
                if !self.world.eaten.is_empty() {
                    self.say(&["IT DROPPED EVERY STITCH IT ATE."]);
                }
                self.errand = Errand::Fleeing(self.seconds + 2.5);
            }
        }
        self.call = (self.call - tick.seconds * 1.6).max(0.0);
        let mine = self.works.iter().rev().map(|w| w.cloth);
        let food = mine
            .filter(|&c| self.end_of(c).is_some_and(|e| e.distance(feet) < 15.0))
            .find(|&c| self.world.cloths[c].stitches.len() > 12);
        let flutter = vec3(
            (self.seconds * 5.1).sin() * 0.25,
            (self.seconds * 7.3).sin() * 0.2,
            (self.seconds * 4.3).cos() * 0.15,
        );
        let away = feet + vec3(9.0, 9.0, -9.0);
        let (goal, speed) = match self.errand {
            Errand::Away(until) => {
                // It comes once there is lace to like.
                if self.seconds > until
                    && self.known > 2
                    && let Some(cloth) = food
                {
                    self.errand = Errand::Eating(cloth);
                }
                (away, 6.0)
            }
            Errand::Eating(cloth) => match self.end_of(cloth) {
                Some(end) if self.world.eaten.len() < FULL => {
                    let goal = end + Vec3::Y * 0.55;
                    if self.moth.distance(goal) < 0.7 {
                        self.owed_to_moth(tick, cloth);
                    }
                    (goal, 5.0)
                }
                _ => {
                    self.errand = Errand::Full;
                    (away, 3.0)
                }
            },
            Errand::Full => {
                if self.world.eaten.is_empty() {
                    self.errand = Errand::Away(self.seconds + 8.0);
                }
                let high = 2.0 + 1.7 * size_of_ball(self.world.yours.len());
                (feet + vec3(1.7, high, 0.8), 3.0)
            }
            Errand::Fleeing(until) => {
                for _ in 0..2 {
                    if let Some(n) = self.world.give_back() {
                        self.pass(self.moth, self.world.stitches[n].dye);
                    }
                }
                if self.seconds > until {
                    self.errand = Errand::Away(self.seconds + 13.0);
                }
                (away, 9.0)
            }
        };
        let way = goal + flutter - self.moth;
        self.moth += way.clamp_length_max(1.0) * speed * tick.seconds;
    }

    fn owed_to_moth(&mut self, tick: &Tick, cloth: usize) {
        // Six stitches a second.
        if tick.number.is_multiple_of(20) && self.world.pull(cloth, true).is_none() {
            self.errand = Errand::Full;
        }
    }

    fn find(&mut self) {
        let feet = self.feet[1];
        for (i, at) in BUTTONS.iter().enumerate() {
            if !self.buttons[i] && at.distance(feet) < 1.0 {
                self.buttons[i] = true;
                let found = self.buttons.iter().filter(|b| **b).count();
                let line = format!("BUTTON {found} OF 3. IT WILL BE SEWN ON.");
                self.say(&[&line]);
            }
        }
        if let Some((pattern, at)) = SWATCHES.get(self.known - 1).copied()
            && vec2(at.x - feet.x, at.z - feet.z).length() < 1.9
            && (at.y - feet.y).abs() < 1.5
        {
            self.known += 1;
            self.chosen = pattern as usize;
            match pattern {
                Pattern::Rib => self.say(&[
                    "YOU LEARNT RIB. IT CLIMBS.",
                    "TAB OR R1 CHANGES THE PATTERN.",
                ]),
                Pattern::Lace => self.say(&[
                    "YOU LEARNT LACE. LIGHT FALLS THROUGH IT,",
                    "AND IT TAKES LITTLE YARN.",
                ]),
                _ => self.say(&["YOU LEARNT CABLE. IT REACHES FAR,", "BUT TAKES MORE YARN."]),
            }
        }
        for (i, (_, _, held)) in self.world.flowers.iter().enumerate() {
            let goal = f32::from(u8::from(held.is_some()));
            self.grown[i] += (goal - self.grown[i]) * 0.035;
        }
    }

    // ---- The end

    pub fn begin_the_end(&mut self) {
        self.stage = Stage::Pull;
        self.since = self.seconds;
        self.effort = 0.0;
        while self.world.give_back().is_some() {}
        self.world.loosen();
        let cloths = &self.world.cloths;
        let mut order: Vec<usize> = (0..cloths.len()).collect();
        // What you made goes first, the newest before what it hangs from. After that
        // the world goes from west to east, and what you stand on goes last.
        let key = |c: usize| match cloths[c].kind {
            Kind::Made(_) => -1000.0 - c as f32,
            Kind::Land if cloths[c].middle.distance(END) < 8.0 => 1000.0,
            Kind::Sky => cloths[c].middle.x + 5.0,
            _ => cloths[c].middle.x,
        };
        order.sort_by(|&a, &b| key(b).total_cmp(&key(a)));
        self.order = order;
    }

    fn end(&mut self, tick: &Tick) {
        let held = match self.stage {
            Stage::Pull => tick.input.held("pull"),
            _ => tick.input.held("knit"),
        };
        let held = held || self.alone;
        self.effort = if held {
            self.effort + tick.seconds
        } else {
            0.0
        };
        let rate = (200.0 + self.effort * 550.0).min(2900.0);
        self.owed = if held {
            self.owed + rate * tick.seconds
        } else {
            0.0
        };
        self.call = (self.call - tick.seconds * 1.6).max(0.0);
        if tick.input.pressed("baa") {
            self.call = 1.0;
        }
        while self.owed >= 1.0 {
            self.owed -= 1.0;
            match self.stage {
                Stage::Pull => {
                    let Some(&cloth) = self.order.last() else {
                        self.stage = Stage::Knit;
                        self.since = self.seconds;
                        self.effort = 0.0;
                        self.owed = 0.0;
                        self.left = [0; 17];
                        for &n in &self.world.yours {
                            self.left[usize::from(self.world.stitches[n].dye)] += 1;
                        }
                        let whole = self.world.begin();
                        self.order = vec![whole];
                        break;
                    };
                    match self.world.pull(cloth, false) {
                        Some(n) => {
                            let s = self.world.stitches[n];
                            self.pass(s.place.at, s.dye);
                        }
                        None => _ = self.order.pop(),
                    }
                }
                Stage::Knit => {
                    if !self.knit_whole() {
                        self.stage = Stage::Done;
                        self.since = self.seconds;
                        break;
                    }
                }
                _ => break,
            }
        }
        // Down onto the sill, once there is no land.
        self.feet[0] = self.feet[1];
        let feet = &mut self.feet[1];
        let floor = self.world.floor(*feet, feet.y + STEP);
        let floor = floor.filter(|_| self.stage == Stage::Pull).unwrap_or(SILL);
        self.speed -= GRAVITY * tick.seconds;
        feet.y += self.speed * tick.seconds;
        if feet.y <= floor {
            feet.y = floor;
            // Glad of it.
            self.speed = if self.stage == Stage::Done && (self.seconds * 0.4).fract() < 0.4 {
                4.0
            } else {
                0.0
            };
        }
        self.pace = 0.0;
        let goal = if self.stage == Stage::Pull { 1.4 } else { 2.6 };
        self.facing += (goal - self.facing) * (tick.seconds * 2.0).min(1.0);
        let goal = match self.stage {
            Stage::Done => vec3(END.x - 9.0, SILL + 3.4, 6.5),
            _ => *feet + vec3(-3.0, 8.0, -2.0),
        };
        let flutter = vec3((self.seconds * 5.1).sin(), (self.seconds * 7.3).sin(), 0.0) * 0.3;
        self.moth += (goal + flutter - self.moth) * (tick.seconds * 1.5).min(1.0);
    }

    /// Knits one stitch of the picture that everything becomes.
    fn knit_whole(&mut self) -> bool {
        let cloth = self.order[0];
        let made = self.world.cloths[cloth].stitches.len();
        let (wide, rows) = &self.picture;
        let (wide, n, k) = (*wide, made / *wide, made % *wide);
        if self.world.yours.is_empty() {
            return false;
        }
        let column = if n % 2 == 1 { wide - 1 - k } else { k };
        // The dye that is wanted, or the closest there is any of.
        let wanted = rows[n][column];
        let gap = |d: &u8| dye(*d).distance_squared(dye(wanted));
        let there = (0..17).filter(|&d| self.left[usize::from(d)] > 0);
        let best = there.min_by(|a, b| gap(a).total_cmp(&gap(b)));
        let best = best.expect("there is yarn left");
        self.left[usize::from(best)] -= 1;
        let place = self
            .world
            .yours
            .iter()
            .rposition(|&s| self.world.stitches[s].dye == best)
            .expect("it was counted");
        self.world.splice(place);
        if n > 0 && k == 0 {
            self.world.next_row(cloth, Pattern::Whole);
        }
        let under = (n > 0).then(|| self.world.cloths[cloth].stitches[n * wide - 1 - k]);
        let at = whole_middle()
            + vec3(
                (column as f32 + 0.5 - wide as f32 * 0.5) * GAUGE,
                (n as f32 + 0.5) * GAUGE,
                0.0,
            );
        let place = Place {
            at,
            right: Vec3::X * GAUGE,
            up: Vec3::Y * GAUGE,
            out: Vec3::Z * GAUGE,
            face: Face::Knit,
        };
        self.world.knit(cloth, place, under, self.seconds);
        self.pass(at, best);
        true
    }

    // ---- What is seen

    /// Where the view should be from, and at what.
    fn view_from(&self, feet: Vec3) -> (Vec3, Vec3) {
        match self.stage {
            Stage::Land => {
                let r = size_of_ball(self.world.yours.len());
                let target = feet + vec3(0.9, 1.35 + r * 0.3, -0.6);
                // From wherever nothing is in the way.
                let from = |(yaw, pitch): (f32, f32)| {
                    let turn = Quat::from_rotation_y(yaw + self.aside[0])
                        * Quat::from_rotation_x(pitch + self.aside[1]);
                    target + turn * Vec3::Z * (9.6 + r)
                };
                let clear = |eye: &Vec3| {
                    (1..=10).all(|k| {
                        let p = target.lerp(*eye, k as f32 * 0.09);
                        self.world.floor(p, 99.0).is_none_or(|f| f < p.y - 0.1)
                    })
                };
                const WAYS: [(f32, f32); 5] = [
                    (0.0, -0.27),
                    (-0.45, -0.30),
                    (0.45, -0.30),
                    (-0.5, -0.55),
                    (0.0, -0.8),
                ];
                let eye = WAYS.iter().map(|w| from(*w)).find(clear);
                (eye.unwrap_or(from(WAYS[4])), target)
            }
            Stage::Pull => {
                let done = self.world.yours.len() as f32 / self.world.count() as f32;
                let target = vec3(52.0, 6.0, -8.0).lerp(vec3(END.x - 8.0, 3.0, -4.0), done * done);
                let far = 74.0 + (34.0 - 74.0) * done * done;
                (target + vec3(8.0 * (1.0 - done), 7.0, far), target)
            }
            _ => {
                // All of it, and after a while the sheep before it, and back again.
                let since = (self.seconds - self.since) % 22.0;
                if self.stage == Stage::Done && since > 7.0 && since < 17.0 {
                    let target = feet.with_y(SILL) + vec3(-1.2, 1.5, -1.0);
                    return (target + vec3(1.5, 0.6, 8.5), target);
                }
                let high = self.picture.1.len() as f32 * GAUGE;
                let target = whole_middle() + vec3(-1.0, high * 0.5 - 2.6, 0.0);
                (target + vec3(-4.0, 2.0, high * 1.72 + 5.0), target)
            }
        }
    }

    /// What to say, unless something has just happened.
    fn hint(&self) -> Vec<&'static str> {
        let (x, yarn) = (self.feet[1].x, self.world.yours.len());
        match self.stage {
            Stage::Pull => return vec!["DO NOT LET GO!"],
            Stage::Knit => return vec!["NOW KNIT IT ALL. HOLD E OR R2."],
            Stage::Done => return Vec::new(),
            Stage::Land => {}
        }
        let mine = |c: &usize| !self.world.cloths[*c].stitches.is_empty();
        let bridge = self.works.iter().map(|w| w.cloth).any(|c| mine(&c));
        if matches!(self.errand, Errand::Eating(_) | Errand::Full)
            && self.moth.distance(self.feet[1]) < 9.0
        {
            return vec!["A MOTH IS EATING YOUR LAND.", "BAA AT IT! F OR CIRCLE."];
        }
        if yarn == 0 && !bridge {
            return vec![
                "YOU ARE SHORN, AND THE LAND IS WOOL.",
                "BY A LOOSE END, HOLD Q OR SQUARE.",
            ];
        }
        if x < 13.2 {
            if x > 9.0 && yarn > 0 {
                return vec!["FACE THE EDGE. HOLD E OR R2 TO KNIT."];
            }
            return vec!["ALL THAT YARN IS YOURS. GO EAST."];
        }
        if x > 15.6 && x < 23.0 && yarn < 160 && bridge {
            return vec![
                "YOUR BRIDGE IS STILL YOUR YARN.",
                "HOLD Q OR SQUARE TO TAKE IT BACK.",
            ];
        }
        if self.known == 2 && x > 33.0 && x < 36.5 {
            return vec!["KNIT RIB AT THE FOOT OF THE CLIFF,", "THEN WALK UP IT."];
        }
        if self.known == 3 && x > 43.5 && x < 48.0 {
            return vec!["LET THE FLOWERS HAVE SOME LIGHT."];
        }
        if self.known >= 3 && x > 53.0 && x < 72.0 && yarn < 500 {
            return vec!["THE NEXT GAP IS WIDE. YOU WILL NEED 500."];
        }
        if x > 82.0 {
            return vec![
                "THE LAST LOOSE END. IT HOLDS EVERYTHING.",
                "HOLD Q OR SQUARE.",
            ];
        }
        Vec::new()
    }

    fn draw_cloth(&self, camera: &Camera, feet: Vec3, into: &mut Vec<Instance>) {
        let eye = camera.eye;
        let ahead = (camera.target - eye).normalize();
        let side = ahead.cross(Vec3::Y).normalize();
        let up = side.cross(ahead);
        // As wide as the view, and a little more for shadows and large stitches.
        let seen = |p: Vec3| {
            let way = p - eye;
            let far = way.dot(ahead);
            far > 0.0
                && way.dot(side).abs() < far * 0.70 + 2.0
                && way.dot(up).abs() < far * 0.40 + 2.0
        };
        let time = self.seconds;
        let press = 0.10 + 0.05 * size_of_ball(self.world.yours.len());
        for (c, cloth) in self.world.cloths.iter().enumerate() {
            let (few, lift) = match self.stage {
                Stage::Pull => (170, 3.5),
                _ => (26, 1.0),
            };
            let running = match self.stage {
                Stage::Land => self.pulling == Some(c),
                Stage::Pull => self.order.last() == Some(&c),
                _ => false,
            };
            let made = matches!(cloth.kind, Kind::Made(_));
            let (sea, all) = (cloth.kind == Kind::Sea, cloth.stitches.len());
            for (i, &n) in cloth.stitches.iter().enumerate() {
                let s = &self.world.stitches[n];
                let p = &s.place;
                let to = eye - p.at;
                if !seen(p.at) {
                    continue;
                }
                if !made && !sea && cloth.kind != Kind::Tree && p.out.dot(to) < -0.08 {
                    continue;
                }
                let mut by = Vec3::ZERO;
                let mut scale = 1.0;
                if sea {
                    let (x, z) = (p.at.x, p.at.z);
                    by.y = (x * 0.55 + time * 1.1).sin() * 0.22
                        + (z * 0.8 - x * 0.2 + time * 0.8).sin() * 0.2;
                } else if cloth.kind == Kind::Made(Pattern::Whole) {
                    by.z = (p.at.x * 0.22 + time * 0.9).sin() * (p.at.y * 0.13).cos() * 0.55;
                } else {
                    let (dx, dz) = (p.at.x - feet.x, p.at.z - feet.z);
                    let near = 1.0 - (dx * dx + dz * dz).sqrt() / 1.35;
                    if near > 0.0 && (p.at.y - feet.y).abs() < 0.6 {
                        // Wool gives under a foot.
                        by.y = -press * near * near * (3.0 - 2.0 * near);
                    }
                    if cloth.kind == Kind::Tree {
                        let high = p.at.y - cloth.middle.y + 1.2;
                        by.x = (time * 1.2 + cloth.middle.x).sin() * 0.03 * high;
                    }
                }
                if made {
                    let age = (time - s.born) / 0.22;
                    if age < 1.0 && self.stage == Stage::Land {
                        scale = age * (1.0 + (1.0 - age) * 1.6);
                        by.y += (1.0 - age) * 0.35;
                    }
                }
                if running && all - i < few {
                    // The last few stitches know what is coming.
                    let soon = 1.0 - (all - i) as f32 / few as f32;
                    let shake = (time * 60.0 + i as f32 * 1.7).sin();
                    by += p.out * soon * soon * (0.45 + 0.3 * shake) * lift;
                }
                let place = moved(p, by, scale);
                self.look.stitch(&place, dye(s.dye), to.length(), into);
            }
        }
    }

    /// Yarn on its way, still crinkled from being knitted.
    fn draw_strand(&self, feet: Vec3, into: &mut Vec<Instance>) {
        if self.seconds - self.strand.1 > 0.12 {
            return;
        }
        let (a, b) = (self.strand.0, self.fleece(feet));
        let far = a.distance(b);
        let slack = (1.2 - far * 0.05).max(0.15);
        let count = 34;
        let points: Vec<Vec3> = (0..=count)
            .map(|k| {
                let t = k as f32 / count as f32;
                let kink = (k as f32 * 2.1 - self.seconds * 38.0).sin() * 0.055;
                let hang = (t * (1.0 - t)) * 4.0;
                let whip = (t * 9.0 - self.seconds * 17.0).sin() * 0.16 * hang;
                a.lerp(b, t) + vec3(kink, hang * slack + kink, whip)
            })
            .collect();
        let thick = if far > 14.0 { 0.12 } else { 0.05 };
        let color = |k: usize| {
            let from_end = if self.passing.is_empty() {
                0
            } else {
                k % self.passing.len()
            };
            dye(self.passing.get(from_end).copied().unwrap_or(0))
        };
        self.look.strand(&points, thick, color, into);
    }

    fn draw_things(&self, feet: Vec3, into: &mut Vec<Instance>) {
        let (look, time) = (&self.look, self.seconds);
        // The needles that hold up trees, and wave about at work.
        for (i, cloth) in self.world.cloths.iter().enumerate() {
            let near = (cloth.middle.x - feet.x).abs() < 24.0;
            if !near || self.stage != Stage::Land {
                continue;
            }
            if cloth.kind == Kind::Tree {
                let root = cloth
                    .middle
                    .with_y(self.world.floor(cloth.middle, 5.0).unwrap_or(0.0));
                let part = cloth.stitches.len() as f32 / 100.0;
                let high = land::TRUNK + land::HAT;
                look.needle(
                    root - Vec3::Y * 0.3,
                    root + Vec3::Y * (high - 0.5),
                    0.075,
                    into,
                );
                // The bobble drops down the needle as the hat goes.
                let end = self.end_of(i).map_or(root.y + 0.35, |e| e.y + 0.16);
                let sway = (time * 1.2 + cloth.middle.x).sin() * 0.09 * part.min(1.0);
                let at = vec3(root.x + sway, end.min(root.y + high + 0.1), root.z);
                look.pompom(at, 0.36, dye(land::CREAM), into);
            }
            let held = self
                .works
                .iter()
                .rev()
                .find(|w| !self.world.cloths[w.cloth].stitches.is_empty());
            let mine = held.is_some_and(|w| w.cloth == i) && self.pulling.is_none();
            if cloth.loose
                && (!matches!(cloth.kind, Kind::Made(_)) || mine)
                && let Some(end) = self.end_of(i)
            {
                // A loose end, asking to be pulled.
                let tail: Vec<Vec3> = (0..=9)
                    .map(|k| {
                        let t = k as f32 / 9.0;
                        let wave = (time * 4.0 + t * 7.0).sin() * 0.14 * t;
                        end + vec3(
                            0.30 * t + wave,
                            0.12 + 0.75 * t - 0.45 * t * t,
                            0.2 * t + wave,
                        )
                    })
                    .collect();
                look.strand(&tail, 0.05, |_| dye(MUSTARD) * 1.5, into);
                look.pompom(tail[9], 0.13, dye(MUSTARD) * 1.5, into);
            }
        }
        let knitting = self.pulling.is_none() && time - self.strand.1 < 0.2;
        if knitting && self.stage == Stage::Land && !matches!(self.errand, Errand::Fleeing(_)) {
            let at = self.strand.0 + Vec3::Y * 0.12;
            let click = (time * 24.0).sin() * 0.09;
            let one = at + vec3(-0.6, 1.0 + click, 1.1);
            let other = at + vec3(-0.6, 1.0 - click, -1.1);
            look.needle(at + vec3(0.12, 0.0, -0.2), one, 0.05, into);
            look.needle(at + vec3(0.12, 0.0, 0.2), other, 0.05, into);
        }
        for (i, (pattern, at)) in SWATCHES.iter().enumerate() {
            if i + 1 >= self.known && self.stage == Stage::Land && (at.x - feet.x).abs() < 20.0 {
                look.swatch(*pattern, *at, time, into);
            }
        }
        for (i, at) in BUTTONS.iter().enumerate() {
            let sewn = self.stage == Stage::Done && self.buttons[i];
            if !sewn && (self.buttons[i] || self.stage != Stage::Land) {
                continue;
            }
            let color = [
                vec3(0.75, 0.16, 0.10),
                vec3(0.85, 0.52, 0.10),
                vec3(0.10, 0.38, 0.42),
            ][i];
            let part = if sewn {
                let high = self.picture.1.len() as f32 * GAUGE;
                Part {
                    at: whole_middle() + vec3((i as f32 - 1.0) * 14.0, high - 1.6, 0.9),
                    turn: Quat::IDENTITY,
                }
            } else {
                Part {
                    at: *at + Vec3::Y * (0.95 + (time * 2.0).sin() * 0.08),
                    turn: Quat::from_rotation_y((time * 0.9).sin() * 0.8),
                }
            };
            look.button(part, if sewn { 1.3 } else { 0.5 }, color, into);
        }
        if (feet.x - 50.0).abs() < 26.0 && self.stage == Stage::Land {
            for (i, (_, root, held)) in self.world.flowers.iter().enumerate() {
                let open = self.grown[i];
                let low = SEA + 0.75 + (time * 0.9 + i as f32).sin() * 0.12;
                let high = held.unwrap_or(HIGH) + 0.34 + land::hash(i as i32, 9) * 0.3;
                look.flower(
                    *root - Vec3::Y * 0.5,
                    low + (high - low) * open,
                    open,
                    i,
                    into,
                );
            }
        }
        if self.stage == Stage::Land && (feet.x - END.x).abs() < 26.0 {
            // Two needles stuck in the land, and the end of everything between them.
            let up = Vec3::Y;
            look.needle(
                END + vec3(-1.3, -0.5, -0.4),
                END + vec3(1.5, 5.6, -0.8),
                0.13,
                into,
            );
            look.needle(
                END + vec3(1.3, -0.5, -0.8),
                END + vec3(-1.5, 5.6, -0.4),
                0.13,
                into,
            );
            let rope: Vec<Vec3> = (0..=30)
                .map(|k| {
                    let t = k as f32 / 30.0;
                    let a = t * 19.0;
                    let wide = 0.55 * (1.0 - t) + 0.1;
                    let sway = (time * 2.0 + t * 6.0).sin() * 0.1 * t;
                    END + up * (0.1 + t * 3.1) + vec3(a.cos() * wide + sway, 0.0, a.sin() * wide)
                })
                .collect();
            look.strand(&rope, 0.10, |_| vec3(1.5, 0.85, 0.12), into);
            look.pompom(rope[30], 0.34, vec3(1.5, 0.85, 0.12), into);
        }
        if self.known > 2 || self.stage != Stage::Land {
            let full = self.world.eaten.len() as f32 / FULL as f32;
            look.moth(self.moth, time, full, into);
        }
    }

    pub fn describe(&self) -> String {
        let feet = self.feet[1];
        let made: Vec<_> = self
            .works
            .iter()
            .map(|w| (w.pattern, w.rows.len(), self.world.cloths[w.cloth].bound))
            .collect();
        format!(
            "at {:.1} {:.1} {:.1}, {:?}, yarn {}, eaten {}, all {}, knows {}, buttons {:?}, made {made:?}, {:?}",
            feet.x,
            feet.y,
            feet.z,
            self.stage,
            self.world.yours.len(),
            self.world.eaten.len(),
            self.world.count(),
            self.known,
            self.buttons,
            self.news.0,
        )
    }
}

/// The middle of the lower edge of the last picture.
fn whole_middle() -> Vec3 {
    vec3(END.x + 6.0, SILL + 0.6, -10.0)
}

impl Game for Selvedge {
    fn bindings(&self) -> Bindings {
        bindings()
    }

    fn tick(&mut self, tick: &Tick) {
        self.seconds += tick.seconds;
        if tick.input.pressed("again")
            && let Ok(mut new) = Self::new(None)
        {
            new.timed = self.timed;
            *self = new;
            return;
        }
        let look = tick.input.motion("look");
        let back = 1.0 - tick.seconds * 0.6;
        self.aside[0] = (self.aside[0] * back - look.x).clamp(-0.6, 0.6);
        self.aside[1] = (self.aside[1] * back + look.y).clamp(-0.45, 0.17);
        if self.stage == Stage::Land {
            let turn =
                i32::from(tick.input.pressed("next")) - i32::from(tick.input.pressed("back"));
            if turn != 0 {
                let next = (self.chosen as i32 + turn).rem_euclid(self.known as i32);
                self.chosen = next as usize;
                self.fresh = false;
            }
            self.walk(tick);
            self.pull(tick);
        }
        if self.stage == Stage::Land {
            self.knit(tick);
            self.fly(tick);
            self.find();
        } else {
            self.end(tick);
        }
        self.eye[0] = self.eye[1];
        let goal = self.view_from(self.feet[1]);
        let speed = if self.stage == Stage::Land { 5.0 } else { 1.1 };
        let part = (tick.seconds * speed).min(1.0);
        let eye = &mut self.eye[1];
        *eye = (eye.0.lerp(goal.0, part), eye.1.lerp(goal.1, part));

        let lines: Vec<String> = if self.stage == Stage::Done {
            // First a look at all of it.
            let since = (self.seconds - self.since) % 22.0;
            if !(7.0..17.0).contains(&since) {
                Vec::new()
            } else {
                vec![
                    format!("{} STITCHES. NOT ONE LOST.", self.world.count()),
                    "SELVEDGE: THE EDGE THAT HOLDS THE REST.".into(),
                ]
            }
        } else if self.stage == Stage::Land && self.seconds - self.news.1 < 3.6 {
            self.news.0.clone()
        } else {
            self.hint().iter().map(|l| l.to_string()).collect()
        };
        if lines != self.shown.0 {
            self.shown = (lines, self.seconds);
        }
    }

    fn view(&mut self, blend: f32) -> (&Scene, Camera) {
        if self.timed {
            let now = Instant::now();
            if let Some(last) = self.last {
                self.frames.push((now - last).as_secs_f32() * 1000.0);
            }
            self.last = Some(now);
        }
        let mut feet = self.feet[0].lerp(self.feet[1], blend);
        let (from, to) = (self.eye[0], self.eye[1]);
        let camera = Camera {
            fov: 42f32.to_radians(),
            near: 0.1,
            ..Camera::new(from.0.lerp(to.0, blend), from.1.lerp(to.1, blend))
        };
        let mut scene = std::mem::take(&mut self.scene);
        let mut all = std::mem::take(&mut scene.instances);
        all.clear();
        self.draw_cloth(&camera, feet, &mut all);
        self.draw_strand(feet, &mut all);
        self.draw_things(feet, &mut all);
        if self.stage == Stage::Land {
            feet.y -= 0.07;
        }
        let sheep = Sheep {
            feet,
            facing: self.facing,
            yarn: self.world.yours.len(),
            steps: self.steps,
            pace: self.pace,
            time: self.seconds,
            call: self.call,
        };
        let yours = &self.world.yours;
        let yarn = |k: usize| {
            let n = yours[yours.len() - 1 - k.min(yours.len() - 1)];
            dye(self.world.stitches[n].dye)
        };
        self.look.sheep(&sheep, yarn, &mut all);
        let late = match self.stage {
            Stage::Land => ((feet.x - 22.0) / 66.0).clamp(0.0, 0.85),
            Stage::Pull => 0.45,
            _ => 0.08,
        };
        if self.stage != Stage::Land {
            let light = vec3(1.0, 0.86, 0.66).lerp(vec3(0.60, 0.72, 1.0), late);
            self.look.window(84.0, light, &mut all);
        }
        let lines: Vec<&str> = self.shown.0.iter().map(String::as_str).collect();
        if !lines.is_empty() {
            let made = (self.seconds - self.shown.1) * 70.0;
            label::draw(&self.look, &lines, Corner::Bottom, &camera, made, &mut all);
        }
        if self.stage == Stage::Land && (self.world.yours.len() > 1 || !self.works.is_empty()) {
            let line = format!("{} {}", PATTERNS[self.chosen].1, self.world.yours.len());
            label::draw(
                &self.look,
                &[&line],
                Corner::TopLeft,
                &camera,
                99.0,
                &mut all,
            );
        }
        scene.instances = all;
        let to_light = match self.stage {
            Stage::Land | Stage::Pull => vec3(-0.62, 0.68, 0.45).normalize(),
            _ => vec3(-0.50, 0.52, 0.72).normalize(),
        };
        scene.light = -to_light;
        scene.time = self.seconds;
        let ahead = (camera.target - camera.eye).normalize();
        let sharp = match self.stage {
            Stage::Land => camera.eye.distance(feet),
            _ => camera.eye.distance(camera.target).max(1.0),
        };
        // Nothing is far enough away to blur, from there.
        let (blur, shape, haze) = match self.stage {
            Stage::Land => (52.0, 0.92, 75.0),
            _ => (52.0, 0.7, 400.0),
        };
        scene.tune = [
            tune(camera.eye, (camera.fov * 0.5).tan()),
            tune(ahead, sharp),
            tune(to_light, late),
            look::tune(vec3(blur, shape, haze), 1.0),
        ];
        scene.shadows = Some(match self.stage {
            Stage::Land => ((camera.target / 3.0).round() * 3.0, 19.0),
            _ => (camera.target, 75.0),
        });
        self.scene = scene;
        (&self.scene, camera)
    }
}

impl Drop for Selvedge {
    fn drop(&mut self) {
        // The first few frames also build everything.
        if self.timed && self.frames.len() > 20 {
            let mut all = self.frames.split_off(10);
            all.sort_by(f32::total_cmp);
            let at = |part: f32| all[((all.len() - 1) as f32 * part) as usize];
            println!(
                "frame ms: median {:.1}, slowest in 20 {:.1}",
                at(0.5),
                at(0.95)
            );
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
    let (key, pad, mouse) = (Button::Key, Button::Pad, Button::Mouse);
    Bindings::default()
        .axis("move", &[keys, AxisSource::LeftStick])
        .motion(
            "look",
            &[MotionSource::Mouse(0.0018), MotionSource::RightStick(1.6)],
        )
        .action("hop", &[key(KeyCode::Space), pad(PadButton::South)])
        .action(
            "pull",
            &[
                key(KeyCode::KeyQ),
                mouse(MouseButton::Left),
                pad(PadButton::West),
                pad(PadButton::LeftTrigger2),
            ],
        )
        .action(
            "knit",
            &[
                key(KeyCode::KeyE),
                mouse(MouseButton::Right),
                pad(PadButton::North),
                pad(PadButton::RightTrigger2),
            ],
        )
        .action(
            "next",
            &[
                key(KeyCode::Tab),
                pad(PadButton::RightTrigger),
                pad(PadButton::DPadRight),
            ],
        )
        .action(
            "back",
            &[
                key(KeyCode::ShiftLeft),
                pad(PadButton::LeftTrigger),
                pad(PadButton::DPadLeft),
            ],
        )
        .action("baa", &[key(KeyCode::KeyF), pad(PadButton::East)])
        .action("again", &[key(KeyCode::Backspace), pad(PadButton::Start)])
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use winter::app::{Config, Script, run_script};

    use super::*;

    fn play(from: Option<f32>, script: &str) -> Selvedge {
        let mut game = Selvedge::new(from).unwrap();
        let all = game.world.count();
        let script = Script::parse(script, &bindings()).unwrap();
        run_script(&mut game, &script, Path::new("."), &Config::default()).unwrap();
        assert_eq!(game.world.count(), all, "yarn was made or lost");
        game
    }

    #[test]
    fn everything_can_be_done_with_a_gamepad() {
        assert!(bindings().beyond_gamepads().is_empty());
    }

    #[test]
    fn it_can_be_played_to_the_end() {
        let game = play(None, include_str!("../play.script"));
        assert_eq!(game.stage, Stage::Done, "{}", game.describe());
        assert!(game.world.yours.is_empty() && game.world.eaten.is_empty());
        let whole = &game.world.cloths[game.order[0]];
        assert_eq!(whole.stitches.len(), game.world.count());
    }

    const KNIT_ACROSS: &str = "90 axis move 0.6 0\n90 press knit\n700 end";

    #[test]
    fn flowers_hold_up_lace_and_nothing_else() {
        let lace = play(Some(45.0), &format!("0 axis move 1 0\n{KNIT_ACROSS}"));
        assert!(lace.feet[1].x > 53.0, "{}", lace.describe());
        let start = "0 tap back\n1 tap back\n1 axis move 1 0\n";
        let plain = play(Some(45.0), &format!("{start}{KNIT_ACROSS}"));
        assert_eq!(plain.pattern(), Pattern::Plain);
        assert!(plain.feet[1].x < 52.0, "{}", plain.describe());
    }

    #[test]
    fn knitting_waits_to_be_caught_up_with() {
        // Knit from where it begins, and only then walk.
        let script =
            "0 axis move 1 0\n90 axis move 0 0\n91 press knit\n500 axis move 1 0\n1000 end";
        let game = play(Some(45.0), script);
        assert!(game.feet[1].x > 53.0, "{}", game.describe());
        assert!(!game.news.0.iter().any(|l| l.starts_with("GO TO")));
    }

    #[test]
    fn a_cliff_needs_ribs() {
        let climb = "0 axis move 1 0\n60 press knit\n360 release knit\n600 end";
        let ribs = play(Some(34.0), climb);
        assert!(ribs.feet[1].y > HIGH - 0.4, "{}", ribs.describe());
        let plain = play(
            Some(34.0),
            &climb.replacen("0 axis", "0 tap back\n0 axis", 1),
        );
        assert!(plain.feet[1].y < 1.0, "{}", plain.describe());
    }

    #[test]
    fn a_rib_pulled_back_leans_again() {
        let mut game = play(Some(34.0), "0 axis move 1 0\n60 press knit\n100 end");
        let mut work = game.works.pop().expect("a rib was begun");
        // As if it had been begun a metre further from the cliff.
        work.rows = vec![(work.rows[0].0 - work.way, Vec3::Y)];
        while work.rows.len() < 3 || work.rows.last().is_some_and(|r| r.1 != Vec3::Y) {
            assert!(work.rows.len() < 20, "it should come to the wall");
            work.rows.push(game.row_after(&work));
        }
        let was = work.rows.clone();
        assert!(was.len() > 4, "it should lean for a while");
        work.rows.truncate(3);
        assert_eq!(game.row_after(&work), was[3]);
    }

    #[test]
    fn every_button_can_be_reached() {
        let across = "150 tap back\n151 tap back\n152 press knit\n650 end";
        let first = "0 press pull\n140 release pull\n141 axis move 0 1";
        let ways = [
            (9.0, format!("{first}\n300 press knit\n800 end")),
            (
                31.0,
                "0 axis move 0 1\n150 tap back\n151 press knit\n600 end".into(),
            ),
            (58.0, format!("0 axis move 0 1\n{across}")),
        ];
        for (i, (x, script)) in ways.iter().enumerate() {
            let game = play(Some(*x), script);
            assert!(game.buttons[i], "{}", game.describe());
        }
    }

    #[test]
    fn a_bridge_can_be_taken_back_from_anywhere() {
        let script = "0 axis move 0 1\n150 press knit\n330 release knit\n331 axis move 0 -1\n\
            520 press pull\n800 end";
        let game = play(Some(20.0), script);
        assert!(!game.works.is_empty(), "{}", game.describe());
        let start = Selvedge::new(Some(20.0)).unwrap();
        assert_eq!(
            game.world.yours.len(),
            start.world.yours.len(),
            "{}",
            game.describe()
        );
    }
}
