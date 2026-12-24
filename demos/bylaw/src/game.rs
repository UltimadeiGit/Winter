//! Walking about, and changing the laws.

use std::f32::consts::TAU;

use glam::{Quat, Vec2, Vec3, vec2, vec3};
use winter::{
    app::{
        AxisSource, Bindings, Button, Game, KeyCode, MotionSource, MouseButton, PadButton, Tick,
    },
    render::{Camera, Scene, Settings},
};

use crate::{
    draw::{Art, Chip, Look, Shown, Sign},
    law::{Kind, Law},
    world::{BLOCKS, Failure, World, chance},
};

const SPEED: f32 = 6.2;
/// Seconds between two steps of the world, and of a proof.
const STEP: f32 = 0.17;
const PROOF_STEP: f32 = 0.10;
/// How far off a block can be read.
const REACH: f32 = 3.0;
/// How far apart two blocks can be and still trade pictures.
const TRADE: f32 = 6.5;

/// What undoing goes back to.
struct Moment {
    world: World,
    feet: Vec2,
    changes: u32,
    freed: Option<f32>,
}

/// A law being changed. Nothing has happened to the world yet.
struct Panel {
    blocks: Vec<usize>,
    /// Which picture is chosen, counted through all the blocks.
    at: usize,
    held: Option<usize>,
    draft: World,
    /// What the draft was before each change to it.
    past: Vec<World>,
    /// The draft, some way into the future.
    proof: World,
    shown: Shown,
    next: f32,
    steps: u32,
    still: u32,
}

pub struct Bylaw {
    pub world: World,
    history: Vec<Moment>,
    panel: Option<Panel>,
    feet: [Vec2; 2],
    facing: f32,
    going: f32,
    yaw: f32,
    pitch: f32,
    seconds: f32,
    next: f32,
    shown: Shown,
    chips: Vec<Chip>,
    /// When each law was last obeyed, and last changed.
    obeyed: [f32; BLOCKS],
    turned: [f32; BLOCKS],
    press: f32,
    proof: f32,
    changes: u32,
    freed: Option<f32>,
    /// Whether the stick has been let go since it last moved the choice.
    ready: bool,
    news: Option<(String, f32)>,
    art: Art,
}

impl Bylaw {
    pub fn new() -> Result<Self, Failure> {
        let world = World::new()?;
        let start = world.start().expect("you begin in the picture");
        Ok(Self {
            shown: Shown::new(&world),
            feet: [start; 2],
            world,
            history: Vec::new(),
            panel: None,
            facing: 0.0,
            going: 0.0,
            yaw: 0.0,
            pitch: 0.42,
            seconds: 0.0,
            next: 0.0,
            chips: Vec::new(),
            obeyed: [-9.0; BLOCKS],
            turned: [-9.0; BLOCKS],
            press: 0.0,
            proof: 0.0,
            changes: 0,
            freed: None,
            ready: true,
            news: None,
            art: Art::new(),
        })
    }

    fn say(&mut self, news: &str) {
        self.news = Some((news.into(), self.seconds + 4.5));
    }

    fn remember(&mut self) {
        self.history.push(Moment {
            world: self.world.split(),
            feet: self.feet[1],
            changes: self.changes,
            freed: self.freed,
        });
    }

    fn undo(&mut self) {
        self.panel = None;
        let Some(last) = self.history.pop() else {
            self.say("THIS IS HOW IT BEGAN.");
            return;
        };
        self.world = last.world;
        self.changes = last.changes;
        self.feet = [last.feet; 2];
        self.freed = last.freed;
        self.shown = Shown::new(&self.world);
        self.press = 1.0;
        self.say("TAKEN BACK. THE WORLD IS AS IT WAS.");
    }

    fn blocks_near(&self) -> Vec<usize> {
        if self.world.is_free() {
            return Vec::new();
        }
        let feet = self.feet[1];
        let far = |b: usize| self.world.site(b).map(|c| self.world.cells[c].at);
        let mut found: Vec<(f32, usize)> = (0..BLOCKS)
            .filter_map(|b| Some((far(b)?.distance(feet), b)))
            .filter(|(d, _)| *d < REACH + TRADE)
            .collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        let first = found.first().filter(|(d, _)| *d < REACH).map(|f| f.1);
        let mut all: Vec<usize> = first.into_iter().chain(self.world.carried()).collect();
        if let Some(site) = first.and_then(far) {
            let near = |b: &usize| far(*b).is_some_and(|at| at.distance(site) < TRADE);
            let others = found.iter().map(|f| f.1).filter(near);
            for other in others.collect::<Vec<_>>() {
                if !all.contains(&other) {
                    all.push(other);
                }
            }
        }
        all.truncate(2);
        all
    }

    fn may_stand(&self, at: Vec2) -> bool {
        let here = self.world.cell(self.feet[1]);
        let cell = self.world.cell(at);
        let Some(i) = cell else {
            return true;
        };
        let taken = (0..BLOCKS).any(|b| self.world.site(b) == cell);
        cell == here || self.world.cells[i].kind == Kind::Nothing && !taken
    }

    fn walk(&mut self, tick: &Tick) {
        self.feet[0] = self.feet[1];
        let way = tick.input.axis("move");
        let push = Vec2::from_angle(-self.yaw).rotate(vec2(way.x, -way.y));
        self.going *= 0.9;
        if push.length() < 0.15 {
            return;
        }
        let feet = self.feet[1];
        let step = SPEED * tick.seconds;
        // Straight on if there is room, and around whatever is in the way if not.
        for turn in [0.0, 0.5, -0.5, 1.0, -1.0, 1.35, -1.35] {
            let way = Vec2::from_angle(turn).rotate(push);
            let to = feet + way * step * f32::cos(turn);
            let ahead = way.normalize() * 0.42;
            let sides = [
                ahead,
                Vec2::from_angle(0.9).rotate(ahead),
                Vec2::from_angle(-0.9).rotate(ahead),
            ];
            if sides.iter().all(|s| self.may_stand(to + *s)) {
                self.feet[1] = to;
                self.going = 1.0;
                let goal = f32::atan2(-way.x, -way.y);
                let gap = (goal - self.facing + TAU * 1.5).rem_euclid(TAU) - TAU * 0.5;
                self.facing += gap * (tick.seconds * 14.0).min(1.0);
                break;
            }
        }
        let (old, new) = (self.world.cell(feet), self.world.cell(self.feet[1]));
        if old == new || self.world.is_free() {
            return;
        }
        match new {
            Some(cell) => self.world.walk(cell),
            None => {
                self.world.leave();
                self.freed = Some(self.seconds);
            }
        }
    }

    fn act(&mut self, tick: &Tick) {
        let near = self.blocks_near();
        if tick.input.pressed("carry") && !self.world.is_free() {
            let carried = self.world.carried();
            if carried.is_some() {
                self.remember();
                if self.put() {
                    self.say("SET DOWN. ITS LAW HOLDS AGAIN, FURTHER WITH EVERY MOMENT.");
                } else {
                    self.history.pop();
                    self.say("THERE IS NO ROOM FOR IT HERE.");
                }
            } else if let Some(&block) = near.first() {
                self.remember();
                self.world.lift(block);
                self.turned[block] = self.seconds;
                self.say("WHILE YOU CARRY A LAW, IT SLEEPS.");
            }
        } else if (tick.input.pressed("pick") || tick.input.pressed("turn")) && !near.is_empty() {
            let mut draft = self.world.split();
            let turn = tick.input.pressed("turn");
            if turn {
                draft.turn(near[0]);
                self.turned[near[0]] = self.seconds;
            }
            self.panel = Some(Panel {
                blocks: near,
                at: 0,
                held: None,
                past: Vec::new(),
                proof: draft.split(),
                shown: Shown::new(&draft),
                draft,
                next: self.seconds + 0.5,
                steps: 0,
                still: 0,
            });
            self.ready = false;
        }
    }

    /// In front of you if there is room, or else wherever there is.
    fn put(&mut self) -> bool {
        let ahead = vec2(-self.facing.sin(), -self.facing.cos()) * 2.0;
        let front = self.feet[1] + ahead;
        let mut around: Vec<(f32, usize)> = self
            .world
            .cells
            .iter()
            .enumerate()
            .filter(|(_, c)| c.at.distance(self.feet[1]) < REACH && c.kind == Kind::Nothing)
            .map(|(i, c)| (c.at.distance(front), i))
            .collect();
        around.sort_by(|a, b| a.0.total_cmp(&b.0));
        around.into_iter().any(|(_, cell)| self.world.put(cell))
    }

    /// Changes the draft. Says whether the panel stays open.
    fn edit(&mut self, tick: &Tick) -> bool {
        let Some(panel) = &mut self.panel else {
            return false;
        };
        let all = panel.blocks.len() * 4;
        let way = tick.input.axis("move");
        let tilt = way.x.abs().max(way.y.abs());
        let mut by = 0;
        if tilt < 0.35 {
            self.ready = true;
        } else if tilt > 0.6 && self.ready {
            self.ready = false;
            by = if way.x.abs() > way.y.abs() {
                way.x.signum() as i32
            } else {
                -2 * way.y.signum() as i32
            };
        }
        by += i32::from(tick.input.pressed("right")) - i32::from(tick.input.pressed("left"));
        panel.at = (panel.at as i32 + by).rem_euclid(all as i32) as usize;
        let place = |i: usize| (panel.blocks[i / 4], i % 4);
        let mut changed = false;
        if tick.input.pressed("pick") {
            match panel.held.take() {
                None => panel.held = Some(panel.at),
                Some(held) if held != panel.at => {
                    panel.past.push(panel.draft.split());
                    panel.draft.swap(place(held), place(panel.at));
                    changed = true;
                }
                Some(_) => {}
            }
        }
        if tick.input.pressed("turn") {
            let block = panel.blocks[panel.at / 4];
            panel.past.push(panel.draft.split());
            panel.draft.turn(block);
            self.turned[block] = self.seconds;
            panel.held = None;
            changed = true;
        }
        if tick.input.pressed("undo") {
            // One change at a time, and out of the panel after the first.
            let Some(last) = panel.past.pop() else {
                return false;
            };
            panel.draft = last;
            panel.held = None;
            changed = true;
        }
        if tick.input.pressed("leave") {
            return false;
        }
        if tick.input.pressed("carry") {
            let same = (0..BLOCKS).all(|b| panel.draft.law(b) == self.world.law(b));
            if !same {
                let draft = panel.draft.split();
                self.remember();
                self.world = draft;
                self.changes += 1;
                self.press = 1.0;
                self.next = self.seconds + 0.25;
                self.say("CUT AND PRINTED. IT IS THE LAW NOW, EVERYWHERE.");
            }
            return false;
        }
        if changed || self.seconds >= panel.next {
            // Over, and long enough to be looked at: once more from the start. A law
            // that has not got everywhere yet may still have something to change.
            let over = panel.still > 14 && panel.proof.has_spread();
            if changed || over || panel.steps > 70 {
                panel.proof = panel.draft.split();
                panel.shown = Shown::new(&panel.proof);
                panel.steps = 0;
                panel.still = 0;
                panel.next = self.seconds + 0.45;
            } else {
                panel.next = self.seconds + PROOF_STEP;
                panel.proof.step();
                panel.steps += 1;
                let changes = panel.shown.update(&panel.proof, self.seconds);
                panel.still = if changes.is_empty() {
                    panel.still + 1
                } else {
                    0
                };
            }
        }
        true
    }

    fn step(&mut self) {
        let before = self.world.fired;
        self.world.step();
        for (i, (now, before)) in self.world.fired.iter().zip(before).enumerate() {
            if *now > before {
                self.obeyed[i] = self.seconds;
            }
        }
        for cell in self.shown.update(&self.world, self.seconds) {
            let at = self.world.cells[cell].at;
            for k in 0..3 {
                let luck = |n: f32| chance(at + vec2(n, k as f32) + self.seconds);
                let turn = luck(1.0) * TAU;
                self.chips.push(Chip {
                    from: vec3(at.x, 0.8, at.y),
                    speed: vec3(turn.cos() * 2.6, 4.0 + 3.0 * luck(2.0), turn.sin() * 2.6),
                    spin: luck(3.0) * 14.0 - 7.0,
                    born: self.seconds,
                });
            }
        }
        let now = self.seconds;
        self.chips.retain(|c| now - c.born < 1.6);
        let extra = self.chips.len().saturating_sub(700);
        self.chips.drain(..extra);
    }

    /// What there is to say about where you are.
    fn story(&self) -> &'static str {
        let laws: [Law; BLOCKS] = std::array::from_fn(|i| self.world.law(i));
        let row = self.world.row(self.feet[1]);
        let left = |from: usize, to: usize, kinds: &[Kind]| {
            let cells = self.world.cells.iter();
            cells
                .filter(|c| kinds.contains(&c.kind) && (from..=to).contains(&self.world.row(c.at)))
                .count()
        };
        use Kind::*;
        match row {
            _ if self.freed.is_some() => "NO LAW REACHES YOU HERE.",
            30.. if laws[0][..2].contains(&Nothing) && left(30, 40, &[Tree]) > 60 => {
                "THE WOOD HAS GROWN OVER EVERYTHING BUT YOU. THE LAW BESIDE YOU SAYS IT MUST."
            }
            26.. if left(26, 30, &[Water]) > 25 => {
                "GO NORTH. THE LAW BY THE RIVER KEEPS WATER AS IT IS. MOVE ITS PICTURES."
            }
            15.. if left(17, 21, &[Fire]) > 20 => {
                "NO PICTURE HERE CAN END A FIRE. CARRY TWO LAWS TOGETHER, AND THEY CAN TRADE."
            }
            8.. if left(8, 10, &[Stone, You]) > 34 => "A WALL. AND BEFORE IT, A LAW ABOUT YOU.",
            _ if laws
                .iter()
                .any(|l| l[..2].contains(&Frame) && l[2..] != l[..2]) =>
            {
                "THE EDGE OF THE PICTURE GIVES WAY. WALK OUT OF IT."
            }
            _ => "THE EDGE OF THE PICTURE. BRING A LAW HERE, AND WRITE YOUR WAY OUT.",
        }
    }

    fn text(&self) -> [String; 2] {
        if let Some(panel) = &self.panel {
            let block = panel.blocks[panel.at / 4];
            let plain = crate::law::plain(panel.draft.law(block));
            let help = if panel.held.is_some() {
                "CROSS / SPACE: LET THE TWO CHANGE PLACES     CIRCLE / F: LEAVE"
            } else {
                "CROSS / SPACE: TAKE A PICTURE   TRIANGLE / Q: TURN   SQUARE / E: CUT IT   CIRCLE / F: LEAVE"
            };
            return [format!("PROOF: {plain}"), help.into()];
        }
        let news = self.news.as_ref().filter(|n| n.1 > self.seconds);
        let first = news.map_or(self.story(), |n| &n.0).to_string();
        let near = self.blocks_near();
        let second = if self.freed.is_some() {
            let times = if self.changes == 1 { "ONCE" } else { "TIMES" };
            let count = if self.changes == 1 {
                String::new()
            } else {
                format!("{} ", self.changes)
            };
            format!(
                "BYLAW   1/1   THE LAW WAS CHANGED {count}{times}     OPTIONS / R: PRINT ANOTHER"
            )
        } else if self.world.carried().is_some() && near.len() < 2 {
            "SQUARE / E: SET IT DOWN     CROSS / SPACE: READ IT     L1 / Z: UNDO".into()
        } else if !near.is_empty() {
            let carry = if self.world.carried().is_some() {
                "SET DOWN"
            } else {
                "CARRY"
            };
            format!(
                "CROSS / SPACE: READ THE LAW   TRIANGLE / Q: TURN IT   SQUARE / E: {carry}   L1 / Z: UNDO"
            )
        } else {
            "STICKS / WASD, MOUSE: WALK, LOOK     L1 / Z: UNDO     OPTIONS / R: START AGAIN".into()
        };
        [first, second]
    }

    pub fn describe(&self) -> String {
        let laws: Vec<Law> = (0..BLOCKS).map(|b| self.world.law(b)).collect();
        let feet = self.feet[1];
        format!(
            "at {:.1} {:.1} in row {}, free: {}, changes: {}, laws: {laws:?}",
            feet.x,
            feet.y,
            self.world.row(feet),
            self.freed.is_some(),
            self.changes
        )
    }

    fn camera(&self, feet: Vec3) -> Camera {
        let ease = |x: f32| x * x * (3.0 - 2.0 * x);
        let open = ease(self.proof);
        let pitch = self.pitch + (0.86 - self.pitch) * open;
        let far = 13.0 + 13.0 * open;
        let turn = Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-pitch);
        let level = Quat::from_rotation_y(self.yaw) * Vec3::Z;
        let target = feet + Vec3::Y * 1.2 + level * (4.5 * open - 1.5 * (1.0 - open));
        let mut camera = Camera::new(target + turn * Vec3::Z * far, target);
        camera.near = 0.1;
        camera.fov = 58f32.to_radians();
        // In the end the whole print is seen from above, lying on its side.
        let since = self.freed.map_or(0.0, |t| self.seconds - t - 1.6);
        let away = ease((since / 6.0).clamp(0.0, 1.0));
        if away > 0.0 {
            let (lo, hi) = self.world.size();
            let middle = (lo + hi) * 0.5;
            let above = vec3(middle.x + 3.0, 0.0, middle.y - 3.0);
            let eye = above + Vec3::Y * 47.0 + Vec3::X * 0.5;
            camera.eye = camera.eye.lerp(eye, away);
            camera.target = camera.target.lerp(above, away);
            camera.up = Vec3::Y.lerp(Vec3::NEG_X, away).normalize();
        }
        camera
    }
}

impl Game for Bylaw {
    fn bindings(&self) -> Bindings {
        bindings()
    }

    fn tick(&mut self, tick: &Tick) {
        self.seconds += tick.seconds;
        let look = tick.input.motion("look");
        self.yaw -= look.x;
        self.pitch = (self.pitch - look.y).clamp(0.12, 1.3);
        if tick.input.pressed("again") {
            self.remember();
            if let Ok(new) = World::new() {
                self.feet = [new.start().expect("you begin in the picture"); 2];
                self.world = new;
            }
            self.shown = Shown::new(&self.world);
            self.panel = None;
            self.freed = None;
            self.changes = 0;
            self.yaw = 0.0;
            self.news = None;
            self.press = 1.0;
        } else if self.panel.is_none() && tick.input.pressed("undo") {
            self.undo();
        } else if self.panel.is_some() {
            self.feet[0] = self.feet[1];
            if !self.edit(tick) {
                self.panel = None;
            }
        } else {
            self.walk(tick);
            self.act(tick);
            if self.seconds >= self.next {
                self.next = self.seconds + STEP;
                self.step();
            }
        }
        self.press *= 1.0 - (tick.seconds * 5.0).min(1.0);
        let goal = if self.panel.is_some() { 1.0 } else { -1.0 };
        self.proof = (self.proof + goal * tick.seconds * 3.2).clamp(0.0, 1.0);
    }

    fn view(&mut self, blend: f32) -> (&Scene, Camera) {
        let feet = self.feet[0].lerp(self.feet[1], blend);
        let camera = self.camera(vec3(feet.x, 0.0, feet.y));
        let since = self.freed.map_or(0.0, |t| self.seconds - t - 1.0);
        let text = self.text();
        let (world, shown) = match &self.panel {
            Some(panel) => (&panel.proof, &panel.shown),
            None => (&self.world, &self.shown),
        };
        let near = match self.panel {
            Some(_) => None,
            None => self.blocks_near().first().copied(),
        };
        let sign = self.panel.as_ref().map(|panel| Sign {
            laws: panel.blocks.iter().map(|b| panel.draft.law(*b)).collect(),
            asleep: panel
                .blocks
                .iter()
                .map(|b| panel.draft.site(*b).is_none())
                .collect(),
            turned: panel.blocks.iter().map(|b| self.turned[*b]).collect(),
            at: panel.at,
            held: panel.held,
        });
        self.art.draw(&Look {
            world,
            shown,
            feet,
            facing: self.facing,
            going: self.going,
            yaw: self.yaw,
            camera,
            seconds: self.seconds,
            chips: if self.panel.is_some() {
                &[]
            } else {
                &self.chips
            },
            obeyed: self.obeyed,
            turned: self.turned,
            near,
            sign,
            text,
            press: self.press,
            proof: if self.panel.is_some() { 1.0 } else { 0.0 },
            free: (since / 5.0).clamp(0.0, 1.0),
        });
        (&self.art.scene, camera)
    }
}

/// Printed, rather than drawn.
pub fn settings() -> Settings {
    Settings {
        finish: Some(include_str!("print.wgsl")),
        ..Settings::default()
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
            &[MotionSource::Mouse(0.0022), MotionSource::RightStick(2.4)],
        )
        .action(
            "pick",
            &[
                key(KeyCode::Space),
                mouse(MouseButton::Left),
                pad(PadButton::South),
            ],
        )
        .action("carry", &[key(KeyCode::KeyE), pad(PadButton::West)])
        .action("turn", &[key(KeyCode::KeyQ), pad(PadButton::North)])
        .action(
            "leave",
            &[
                key(KeyCode::KeyF),
                mouse(MouseButton::Right),
                pad(PadButton::East),
            ],
        )
        .action(
            "undo",
            &[
                key(KeyCode::KeyZ),
                key(KeyCode::Backspace),
                pad(PadButton::LeftTrigger),
            ],
        )
        .action("left", &[key(KeyCode::ArrowLeft), pad(PadButton::DPadLeft)])
        .action(
            "right",
            &[key(KeyCode::ArrowRight), pad(PadButton::DPadRight)],
        )
        .action("again", &[key(KeyCode::KeyR), pad(PadButton::Start)])
}

#[cfg(test)]
mod tests {
    use std::{collections::VecDeque, path::Path};

    use winter::app::{Config, Script, run_script};

    use super::*;

    const WHOLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/whole.script");

    fn play(game: &mut Bylaw, script: &str) {
        let script = Script::parse(script, &bindings()).unwrap();
        run_script(game, &script, Path::new("."), &Config::default()).unwrap();
    }

    /// Plays by the real controls, and writes down what it did.
    struct Player {
        game: Bylaw,
        script: String,
        now: u64,
    }

    impl Player {
        fn new() -> Self {
            Self {
                game: Bylaw::new().unwrap(),
                script: String::new(),
                now: 0,
            }
        }

        fn press(&mut self, what: &str, ticks: u64) {
            play(&mut self.game, &format!("0 {what}\n{ticks} end"));
            self.script += &format!("{} {what}\n", self.now);
            self.now += ticks;
        }

        fn tap(&mut self, buttons: &str) {
            for button in buttons.split(' ') {
                self.press(&format!("tap {button}"), 36);
            }
        }

        /// Walks to the first plot that will do, through stone if it gives way.
        fn go(&mut self, through: bool, will_do: impl Fn(&World, Vec2) -> bool) {
            let world = &self.game.world;
            let start = world.cell(self.game.feet[1]).unwrap();
            let mut from = vec![usize::MAX; world.cells.len()];
            from[start] = start;
            let mut queue = VecDeque::from([start]);
            let open = |i: usize| {
                let stands = (0..BLOCKS).any(|b| world.site(b) == Some(i));
                let kind = world.cells[i].kind;
                !stands && (kind == Kind::Nothing || through && kind == Kind::Stone)
            };
            let mut end = None;
            while let Some(i) = queue.pop_front() {
                if will_do(world, world.cells[i].at) {
                    end = Some(i);
                    break;
                }
                for (j, cell) in world.cells.iter().enumerate() {
                    if from[j] == usize::MAX && cell.at.distance(world.cells[i].at) < 2.1 && open(j)
                    {
                        from[j] = i;
                        queue.push_back(j);
                    }
                }
            }
            let mut at = end.unwrap_or_else(|| panic!("no way: {}", self.game.describe()));
            let mut path = Vec::new();
            while at != start {
                path.push(world.cells[at].at);
                at = from[at];
            }
            for to in path.into_iter().rev() {
                for _ in 0..12 {
                    let way = to - self.game.feet[1];
                    if way.length() < 0.25 {
                        break;
                    }
                    let ticks = (way.length() / SPEED * 120.0).ceil().min(30.0) as u64;
                    let way = way.normalize();
                    self.press(&format!("axis move {:.3} {:.3}", way.x, -way.y), ticks);
                }
            }
            self.press("axis move 0 0", 24);
        }

        fn go_to_block(&mut self, block: usize) {
            self.go(false, |world, at| {
                let site = world.site(block).expect("it stands somewhere");
                world.cells[site].at.distance(at) < 2.1
            });
        }
    }

    /// The whole game, as someone who knows it would play it.
    fn whole() -> Player {
        let mut player = Player::new();
        player.press("axis move 0 0", 180);
        // The wood is thinned.
        player.tap("turn");
        player.press("axis move 0 0", 240);
        player.tap("carry");
        player.press("axis move 0 0", 360);
        // Water and water become nothing.
        player.go_to_block(1);
        player.tap("pick right pick right pick");
        assert_eq!(
            player.game.panel.as_ref().unwrap().draft.law(1)[1],
            Kind::Water
        );
        player.press("axis move 0 0", 240);
        player.tap("carry");
        player.press("axis move 0 0", 360);
        // Fire trades its tree for the river's nothing, and is turned.
        player.tap("carry");
        player.go_to_block(2);
        player.tap("pick left left pick left left left left left pick");
        player.press("axis move 0 0", 240);
        player.tap("turn");
        player.press("axis move 0 0", 240);
        player.tap("carry carry");
        player.press("axis move 0 0", 360);
        // Stone beside you becomes nothing.
        player.go_to_block(3);
        player.tap("pick right pick right pick");
        player.press("axis move 0 0", 240);
        player.tap("carry");
        player.go(true, |world, at| world.row(at) == 7);
        player.go_to_block(3);
        player.tap("carry");
        player.go_to_block(4);
        // The frame lets go.
        player.tap("pick right right right pick right right right right pick");
        player.press("axis move 0 0", 240);
        player.tap("carry");
        player.press("axis move 0 0", 360);
        player.go(false, |world, at| world.row(at) == 0);
        player.press("axis move 0 1", 90);
        player.press("axis move 0 0", 1200);
        player
    }

    #[test]
    #[ignore = "writes whole.script again, for when the world has changed"]
    fn write_it_down() {
        let player = whole();
        assert!(player.game.world.is_free(), "{}", player.game.describe());
        let script = format!("{}{} end\n", player.script, player.now);
        std::fs::write(WHOLE, script).unwrap();
    }

    #[test]
    fn it_can_be_played_from_start_to_finish() {
        let mut game = Bylaw::new().unwrap();
        play(&mut game, &std::fs::read_to_string(WHOLE).unwrap());
        assert!(game.world.is_free(), "{}", game.describe());
    }

    #[test]
    fn everything_can_be_done_with_a_gamepad() {
        assert!(bindings().beyond_gamepads().is_empty());
    }

    #[test]
    fn pressing_anything_at_all_does_no_harm() {
        let mut player = Player::new();
        let mut luck = 7u32;
        let mut next = |of: usize| {
            luck = luck.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (luck >> 16) as usize % of
        };
        let buttons = [
            "pick", "carry", "turn", "leave", "undo", "left", "right", "again",
        ];
        for _ in 0..1500 {
            // Undoing and starting again are rarer, so as to get anywhere.
            let among = if next(6) == 0 { 8 } else { 4 };
            let button = buttons[next(among)];
            player.press(&format!("tap {button}"), 4 + next(30) as u64);
            let way = [(0, 1), (1, 0), (-1, 0), (0, -1), (0, 1)][next(5)];
            player.press(
                &format!("axis move {} {}", way.0, way.1),
                next(90) as u64 + 1,
            );
        }
        let blocks = (0..BLOCKS).filter(|b| player.game.world.site(*b).is_some());
        let carried = usize::from(player.game.world.carried().is_some());
        assert_eq!(blocks.count() + carried, BLOCKS);
        for _ in 0..player.game.history.len() {
            player.press("tap leave", 1);
            player.press("tap undo", 1);
        }
        assert_eq!(player.game.changes, 0);
    }

    #[test]
    #[ignore = "needs a GPU to itself to mean anything"]
    fn how_long_a_frame_takes() {
        let gpu = winter::render::Gpu::headless().unwrap();
        let script = std::fs::read_to_string(WHOLE).unwrap();
        let end = script.lines().count();
        for part in [1, end / 3, end / 2, end * 3 / 4, end - 1] {
            let mut lines: Vec<&str> = script.lines().take(part).collect();
            let last = lines.last().unwrap().split(' ').next().unwrap();
            let last = format!("{} end", last.parse::<u64>().unwrap() + 90);
            lines.push(&last);
            let mut game = Bylaw::new().unwrap();
            play(&mut game, &lines.join("\n"));
            let (scene, camera) = game.view(1.0);
            let mut renderer = winter::render::Renderer::for_images(&gpu, scene);
            renderer.settings = settings();
            let times = renderer.time_frames(&gpu, &camera, (1600, 900), 60);
            let mut times = times.unwrap();
            times.sort_unstable();
            println!(
                "after {part} lines: median {:?}, slowest {:?}",
                times[30], times[59]
            );
        }
    }

    #[test]
    fn everything_can_be_undone() {
        let mut player = Player::new();
        let laws = |g: &Bylaw| -> Vec<Law> { (0..BLOCKS).map(|b| g.world.law(b)).collect() };
        let kinds = |g: &Bylaw| -> Vec<Kind> { g.world.cells.iter().map(|c| c.kind).collect() };
        let start = (laws(&player.game), kinds(&player.game));
        player.tap("turn carry");
        player.press("axis move 0 0", 200);
        player.tap("carry");
        player.press("axis move 0 -1", 60);
        player.press("axis move 0 0", 10);
        player.tap("carry again");
        assert_ne!(player.game.history.len(), 0);
        player.tap("turn turn undo undo undo");
        player.tap("undo undo undo undo undo undo");
        assert_eq!(start, (laws(&player.game), kinds(&player.game)));
        assert_eq!(player.game.world.carried(), None);
    }

    #[test]
    fn being_out_can_be_come_back_to() {
        let mut game = Bylaw::new().unwrap();
        play(&mut game, &std::fs::read_to_string(WHOLE).unwrap());
        let changes = game.changes;
        play(&mut game, "0 tap again\n60 end");
        assert!(!game.world.is_free() && game.freed.is_none());
        play(&mut game, "0 tap undo\n60 end");
        assert!(game.world.is_free() && game.freed.is_some());
        assert_eq!(game.changes, changes);
        // Once more, to before the last thing that you did in the picture.
        play(&mut game, "0 tap undo\n60 end");
        assert!(!game.world.is_free() && game.freed.is_none());
    }

    #[test]
    fn a_proof_waits_for_what_is_far_away() {
        let mut game = Bylaw::new().unwrap();
        // The law of the wall is brought to the south of a thinned wood.
        game.world.turn(0);
        for _ in 0..60 {
            game.world.step();
        }
        game.world.lift(3);
        let mut all = 0..game.world.cells.len();
        let row = |i: usize| game.world.row(game.world.cells[i].at);
        let south: Vec<usize> = all.by_ref().filter(|i| row(*i) == 37).collect();
        let site = south.into_iter().find(|i| game.world.put(*i));
        game.feet = [game.world.cells[site.unwrap()].at; 2];
        let stones = |w: &World| w.cells.iter().filter(|c| c.kind == Kind::Stone).count();
        // Read backwards, it makes a crowd of the wall, once word of it gets there.
        play(&mut game, "0 tap turn\n385 end");
        let panel = game.panel.as_ref().unwrap();
        assert_eq!(panel.blocks[0], 3);
        assert!(stones(&panel.proof) < stones(&panel.draft));
    }

    #[test]
    fn a_law_that_is_not_cut_changes_nothing() {
        let mut player = Player::new();
        player.tap("turn");
        player.press("axis move 0 0", 300);
        player.tap("leave");
        player.press("axis move 0 0", 200);
        assert_eq!(player.game.world.fired, [0; BLOCKS]);
        assert!(player.game.history.is_empty());
    }
}
