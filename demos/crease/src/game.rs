//! Walking on the page, folding it, and drawing it all.

use std::{f32::consts::PI, sync::Arc, thread::JoinHandle};

use glam::{Mat3, Mat4, Quat, Vec2, Vec3, vec2, vec3, vec4};
use winter::{
    app::{
        AxisSource, Bindings, Button, Game, KeyCode, MotionSource, MouseButton, PadButton, Tick,
    },
    render::{Camera, Instance, Lamp, Mesh, MeshId, Scene},
};

use crate::{
    crane::{self, Cut, Pose, Stage},
    pages::{PAGES, Picture, SIZE},
    shapes,
    sheet::{self, LAYER, Point, Sheet, Swing, footprint},
    world::{Failure, Move, Outcome, World, scrap_at, scrap_middle},
};

const SPEED: f32 = 2.7;
/// How high a flap waits before it is folded, as an angle.
const LIFT: f32 = 0.13;
/// How long the GPU is left alone with one path.
const PATH: f32 = 0.12;
/// Where each page is in the whole sheet, in pages.
const CORNERS: [Vec2; 4] = [
    vec2(0.0, 0.0),
    vec2(1.0, 0.0),
    vec2(1.0, 1.0),
    vec2(0.0, 1.0),
];
const LAMP: Vec3 = vec3(-10.0, 12.0, 3.5);
const FOV: f32 = 0.6;

// What surface.wgsl knows.
const FRONT: u8 = 1;
const BACK: u8 = 2;
const DESK: u8 = 3;
const PLAIN: u8 = 4;
const SIGN: u8 = 5;
const LABEL: u8 = 6;

struct Shapes {
    front: MeshId,
    back: MeshId,
    ink: MeshId,
    person: MeshId,
    trees: [MeshId; 4],
    house: MeshId,
    bridge: MeshId,
    key: MeshId,
    wing: MeshId,
    cage: MeshId,
    crane: [MeshId; 2],
    arrow: MeshId,
    ring: MeshId,
    pencil: MeshId,
    square: MeshId,
    words: [MeshId; 2],
    title: MeshId,
}

/// A page and what has been printed on it, footprints and all.
#[derive(Clone)]
struct Printed {
    front: Sheet,
    back: Sheet,
    ink: Sheet,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Doing {
    Nothing,
    /// One side of the chosen crease is held up a little.
    Lifting,
    Lowering,
    Folding,
    Unfolding,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    /// Each with when it began.
    Enter(f32),
    Play,
    Leave(f32),
    /// The last folds, by number.
    Whole(usize, f32),
}

/// The paths of the large crane for a moment to come. They take longer to work out
/// than a frame lasts, but are known in advance.
struct Ahead {
    from: f32,
    to: f32,
    meshes: JoinHandle<[Mesh; 3]>,
}

impl Ahead {
    fn new(cuts: &Arc<[Cut; 3]>, (step, start): (usize, f32), from: f32) -> Self {
        let (cuts, to) = (cuts.clone(), from + PATH);
        let stage = move |t| Crease::stage(step, start, t);
        let meshes =
            std::thread::spawn(move || cuts.each_ref().map(|cut| cut.mesh(stage, [from, to])));
        Self { from, to, meshes }
    }
}

struct Moth {
    page: usize,
    from: Vec3,
    born: f32,
}

/// Something that stands on the page when nothing lies on it.
struct Stands {
    at: Vec2,
    /// A tree, or else a house.
    tree: bool,
    yaw: f32,
    size: f32,
    /// How far it has unfolded, and how fast that changes.
    up: [f32; 2],
}

pub struct Crease {
    scene: Scene,
    shapes: Shapes,
    pages: Vec<Printed>,
    cuts: Option<Arc<[Cut; 3]>>,
    ahead: Option<Ahead>,
    /// When the last frame was drawn.
    drawn: f32,
    page: usize,
    world: World,
    phase: Phase,
    seconds: f32,
    /// Where you are on the paper itself.
    at: Vec2,
    facing: f32,
    stride: f32,
    walking: f32,
    since_print: f32,
    /// Takes the page to the desk, but for its height and the place to rest.
    frame: Mat4,
    shift: Vec3,
    swing: Option<Swing>,
    doing: Doing,
    chosen: usize,
    wants: Option<Doing>,
    /// When the meshes have to be made again.
    stale: bool,
    baked: f32,
    stands: Vec<Stands>,
    moths: Vec<Moth>,
    /// When the pictures that are whole became so.
    made: f32,
    crane_up: [f32; 2],
    text: [String; 2],
    written: [String; 2],
    widths: [f32; 2],
    arrow: Option<(usize, f32)>,
    help: Option<JoinHandle<Option<Vec<Move>>>>,
    /// The next move, once someone has asked.
    hint: Option<Move>,
    folds: u32,
    yaw: f32,
    pitch: f32,
    focus: Vec3,
    far: f32,
    /// How the last folds are looked at, on top of where you look: around and down.
    swung: Vec2,
}

fn ease(s: f32) -> f32 {
    let s = s.clamp(0.0, 1.0);
    s * s * (3.0 - 2.0 * s)
}

/// The page's own directions, laid flat in the middle of the desk.
fn flat() -> Mat4 {
    let half = SIZE as f32 / 2.0;
    Mat4::from_translation(vec3(-half, 0.0, half))
}

fn speck(k: usize) -> f32 {
    ((k as f32 * 127.1 + 31.7).sin() * 4375.85).rem_euclid(1.0)
}

fn standing(page: usize) -> Vec<Stands> {
    let page = &PAGES[page];
    let mut all = Vec::new();
    for k in 0..SIZE * SIZE {
        let (x, y) = (k % SIZE, k / SIZE);
        let busy = page.start == [x, y]
            || (page.halves.iter())
                .any(|h| h.front && h.at[0].abs_diff(x) + h.at[1].abs_diff(y) < 2);
        if page.ground(true, x, y) != b'.' || busy || speck(k * 3 + page.start[0]) > 0.42 {
            continue;
        }
        let at =
            vec2(x as f32, y as f32) + 0.5 + vec2(speck(k + 90) - 0.5, speck(k + 200) - 0.5) * 0.5;
        let folds = page
            .creases
            .iter()
            .any(|&c| crate::world::Line::new(c).beyond(at).abs() < 0.32);
        if folds {
            continue;
        }
        all.push(Stands {
            at,
            tree: speck(k + 300) > 0.16,
            yaw: (speck(k + 400) - 0.5) * 1.6,
            size: 0.8 + speck(k + 500) * 0.45,
            up: [0.0; 2],
        });
    }
    all
}

/// A page nobody has walked on yet.
fn print(page: usize) -> Printed {
    let (corner, page) = (CORNERS[page], &PAGES[page]);
    let mut ink = [Sheet::default(), Sheet::default()];
    for print in sheet::printed(page, corner * SIZE as f32, &crane::plan()) {
        ink[usize::from(!print.front)].print(page, &print);
    }
    let [mut ink, back] = ink;
    let first = ink.points.len() as u32;
    ink.points.extend(back.points);
    ink.indices.extend(back.indices.iter().map(|i| first + i));
    Printed {
        front: Sheet::paper(page, true),
        back: Sheet::paper(page, false),
        ink,
    }
}

impl Crease {
    pub fn new(page: usize) -> Result<Self, Failure> {
        let mut scene = Scene::default();
        let mut add = |mesh: Mesh| scene.add_mesh(mesh);
        let empty = Mesh::default;
        let shapes = Shapes {
            front: add(empty()),
            back: add(empty()),
            ink: add(empty()),
            person: add(shapes::person()),
            trees: [
                [104, 150, 82],
                [226, 120, 42],
                [236, 132, 122],
                [132, 108, 172],
            ]
            .map(|c| add(shapes::tree(c))),
            house: add(shapes::house()),
            bridge: add(shapes::bridge()),
            key: add(shapes::key()),
            wing: add(shapes::wing()),
            cage: add(shapes::cage()),
            crane: crane::small([214, 44, 32, 0]).map(&mut add),
            arrow: add(empty()),
            ring: add(shapes::ring()),
            pencil: add(shapes::pencil()),
            square: add(shapes::sheet()),
            words: [add(empty()), add(empty())],
            title: add(shapes::words("CREASE").0),
        };
        let pages = (0..PAGES.len()).map(print).collect();
        let page = page.min(PAGES.len() - 1);
        let mut game = Self {
            scene,
            shapes,
            pages,
            cuts: None,
            ahead: None,
            drawn: 0.0,
            page,
            world: World::new(&PAGES[page])?,
            phase: Phase::Enter(0.0),
            seconds: 0.0,
            at: Vec2::ZERO,
            facing: PI,
            stride: 0.0,
            walking: 0.0,
            since_print: 0.0,
            frame: flat(),
            shift: Vec3::ZERO,
            swing: None,
            doing: Doing::Nothing,
            chosen: 0,
            wants: None,
            stale: true,
            baked: 0.0,
            stands: Vec::new(),
            moths: Vec::new(),
            made: 0.0,
            crane_up: [0.0; 2],
            text: Default::default(),
            written: Default::default(),
            widths: [0.0; 2],
            arrow: None,
            help: None,
            hint: None,
            folds: 0,
            yaw: 0.0,
            pitch: 0.86,
            focus: Vec3::ZERO,
            far: 13.2,
            swung: Vec2::ZERO,
        };
        game.open(page)?;
        Ok(game)
    }

    /// Lays out a page from the start.
    fn open(&mut self, page: usize) -> Result<(), Failure> {
        self.page = page;
        self.world = World::new(&PAGES[page])?;
        let [x, y] = PAGES[page].start;
        self.at = vec2(x as f32 + 0.5, y as f32 + 0.62);
        self.world.on = scrap_at(self.at);
        self.stands = standing(page);
        self.frame = flat();
        self.shift = Vec3::ZERO;
        self.swing = None;
        self.doing = Doing::Nothing;
        self.wants = None;
        self.chosen = 0;
        self.crane_up = [0.0; 2];
        (self.help, self.hint, self.arrow) = (None, None, None);
        self.phase = Phase::Enter(self.seconds);
        self.stale = true;
        self.say(match page {
            0 => "FOLD THE FAR END OVER, TO MAKE A WAY ACROSS: CROSS OR SPACE",
            1 => "THE CRANE IS ON THE BACK OF THE PAPER. ITS SEAL SHINES THROUGH",
            2 => "HALVES OF A PICTURE THAT TOUCH BECOME THE REAL THING",
            _ => "THIS CRANE IS LOCKED IN. FOLD YOURSELF A KEY",
        });
        Ok(())
    }

    fn say(&mut self, text: &str) {
        self.text[0] = text.into();
    }

    /// Goes straight to the last folds.
    pub fn skip(&mut self, step: usize) {
        self.join();
        self.phase = Phase::Whole(step, self.seconds);
    }

    /// Makes one sheet of the four pages.
    fn join(&mut self) {
        // Now, and not at the next tick, as a frame may well be drawn before that.
        let mut cuts = [Cut::default(), Cut::default(), Cut::default()];
        for (page, corner) in self.pages.iter().zip(CORNERS) {
            let parts = [&page.front, &page.back];
            for (cut, sheet) in cuts.iter_mut().zip(parts) {
                cut.add(sheet, corner);
            }
            // The two sides are printed apart, as they face opposite ways.
            for front in [true, false] {
                let mut side = page.ink.clone();
                let points = side.points.clone();
                let of = |t: &&[u32; 3]| points[t[0] as usize].front == front;
                let kept = side.indices.as_chunks::<3>().0.iter().filter(of);
                side.indices = kept.flatten().copied().collect();
                side.points.iter_mut().for_each(|p| p.front = front);
                cuts[2].add(&side, corner);
            }
        }
        self.cuts = Some(Arc::new(cuts));
        self.ahead = None;
        self.phase = Phase::Whole(0, self.seconds);
        self.swing = None;
        self.stale = true;
        self.say("");
    }

    #[cfg(test)]
    pub fn is_over(&self) -> bool {
        matches!(self.phase, Phase::Whole(4, start) if self.seconds > start + 9.0)
    }

    pub fn describe(&self) -> String {
        format!(
            "{:?} on page {}, at {:.1} {:.1}, {} folds, {} moths, {}",
            self.phase,
            self.page + 1,
            self.at.x,
            self.at.y,
            self.folds,
            self.moths.len(),
            self.text[0]
        )
    }

    // ---- Where things are

    /// The frame, with the turn it is making if the world turns under you.
    fn turned(&self, time: f32) -> Mat4 {
        match &self.swing {
            Some(s) if s.ride => self.frame * s.turn(PI) * s.turn(s.angle(time)).inverse(),
            _ => self.frame,
        }
    }

    fn place(&self, point: &Point, time: f32) -> (Vec3, Vec3) {
        sheet::place(&self.world.lies, self.swing.as_ref(), point, time)
    }

    /// Takes the page to where it is now, with its lowest point on the desk.
    fn to_desk(&self) -> Mat4 {
        let turned = self.turned(self.seconds);
        let mut low = f32::MAX;
        for scrap in 0..self.world.lies.len() {
            if self.world.lies[scrap].is_none() {
                continue;
            }
            let cell = vec2((scrap / 4 % SIZE) as f32, (scrap / 4 / SIZE) as f32) + 0.5;
            let out = scrap_middle(scrap) - cell;
            for at in [cell, cell + out * 1.5 + out.perp() * 1.5] {
                let point = Point {
                    scrap,
                    at,
                    front: true,
                    lift: 0.0,
                    color: [0; 4],
                };
                let (at, _) = self.place(&point, self.seconds);
                low = low.min(turned.transform_point3(at).y);
            }
        }
        let slide = match self.phase {
            Phase::Enter(start) => {
                let s = 1.0 - ease((self.seconds - start) / 0.9);
                Vec3::X * 24.0 * s
            }
            Phase::Leave(start) => Vec3::NEG_X * 26.0 * ease((self.seconds - start - 1.5) / 0.9),
            _ => Vec3::ZERO,
        };
        Mat4::from_translation(self.shift + slide + Vec3::Y * (0.02 - low)) * turned
    }

    /// Somewhere to stand on the paper: up is away from it, and x is the given
    /// way along it.
    fn anchor(&self, desk: &Mat4, scrap: usize, at: Vec2, front: bool, x: Vec2) -> Mat4 {
        let point = |at| Point {
            scrap,
            at,
            front,
            lift: 0.0,
            color: [0; 4],
        };
        let (p, up) = self.place(&point(at), self.seconds);
        let (q, _) = self.place(&point(at + x * 0.05), self.seconds);
        let right = (q - p).normalize_or(Vec3::X);
        let up = up.normalize_or(Vec3::Y);
        let place = Mat4::from_mat3_translation(Mat3::from_cols(right, up, right.cross(up)), p);
        *desk * place
    }

    fn you(&self, desk: &Mat4) -> Vec3 {
        let front = self.world.on_front();
        self.anchor(desk, self.world.on, self.at, front, Vec2::X)
            .w_axis
            .truncate()
    }

    /// How far the page is from the middle of the desk.
    fn off_centre(&self, frame: Mat4) -> Vec3 {
        let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
        for (scrap, lies) in self.world.lies.iter().enumerate() {
            if let Some(lies) = lies {
                let p = lies.to.transform_point2(scrap_middle(scrap));
                let p = frame.transform_point3(vec3(p.x, 0.0, -p.y));
                (lo, hi) = (lo.min(p), hi.max(p));
            }
        }
        ((lo + hi) * 0.5).with_y(0.0)
    }

    // ---- Folding

    fn swinging(&self, crease: usize, side: f32, moves: Vec<bool>, height: f32) -> Swing {
        let line = self.world.lines[crease];
        let mut reach: f32 = 1.0;
        for (scrap, lies) in self.world.lies.iter().enumerate() {
            if let Some(lies) = lies {
                let far = line.beyond(lies.to.transform_point2(scrap_middle(scrap)));
                reach = reach.max(far.abs() + 0.35);
            }
        }
        Swing {
            crease,
            line,
            side,
            moves,
            height,
            way: if self.world.turned { -1.0 } else { 1.0 },
            ride: false,
            from: 0.0,
            to: 0.0,
            start: self.seconds,
            lasts: 0.0,
            reach,
        }
    }

    /// The flap of a crease, ready to go.
    fn flap(&self, crease: usize, side: f32) -> Swing {
        let line = self.world.lines[crease];
        let lies = &self.world.lies;
        let moves = (lies.iter().enumerate())
            .map(|(scrap, l)| {
                l.is_some_and(|l| {
                    line.beyond(l.to.transform_point2(scrap_middle(scrap))) * side > 0.0
                })
            })
            .collect();
        let way = if self.world.turned { -1 } else { 1 };
        let top = lies.iter().flatten().map(|l| l.level * way).max();
        let height = (top.unwrap_or(0) as f32 + 0.5) * LAYER * way as f32;
        self.swinging(crease, side, moves, height)
    }

    fn go(&mut self, doing: Doing, to: f32, lasts: f32) {
        let now = self.seconds;
        if let Some(swing) = &mut self.swing {
            swing.from = swing.angle(now);
            swing.to = to;
            swing.start = now;
            swing.lasts = lasts;
            self.doing = doing;
            self.stale = true;
        }
    }

    /// What the chosen crease would fold, if you are not right on it.
    fn aim(&mut self) -> Option<(usize, f32)> {
        let count = self.world.lines.len();
        if self.world.outcome(self.chosen) == Outcome::Nothing {
            let others = (0..count).map(|k| (self.chosen + k) % count);
            let mut others = others.filter(|&c| self.world.outcome(c) != Outcome::Nothing);
            self.chosen = others.next()?;
        }
        let line = self.world.lines[self.chosen];
        let lies = self.world.lies[self.world.on]?;
        let near = line.beyond(lies.to.transform_point2(self.at)).abs() < 0.3;
        match self.world.outcome(self.chosen) {
            Outcome::Folds(side) if !near => Some((self.chosen, side)),
            _ => None,
        }
    }

    fn is_busy(&self) -> bool {
        matches!(self.doing, Doing::Folding | Doing::Unfolding)
    }

    fn fold(&mut self) {
        let now = self.seconds;
        if self.is_busy() {
            if self.swing.as_ref().is_some_and(|s| now >= s.end()) {
                self.land();
            }
            return;
        }
        let aim = self.aim();
        if self.wants == Some(Doing::Unfolding) && self.swing.is_none() {
            self.wants = None;
            self.unfold();
            return;
        }
        if let Some(swing) = &self.swing {
            let same = aim == Some((swing.crease, swing.side));
            let (over, angle) = (now >= swing.end(), swing.angle(now));
            if same && self.wants == Some(Doing::Folding) {
                self.wants = None;
                let mut after = self.world.clone();
                if after.fold(swing.crease) {
                    self.go(Doing::Folding, PI, 1.15);
                    self.hint = None;
                } else {
                    self.say("YOU ARE ON THE BRIDGE. IT WOULD COME APART UNDER YOU");
                }
            } else if (!same || self.wants == Some(Doing::Unfolding))
                && self.doing != Doing::Lowering
            {
                self.go(Doing::Lowering, 0.0, 0.08 + angle);
            } else if self.doing == Doing::Lowering && over {
                self.swing = None;
                self.doing = Doing::Nothing;
                self.stale = true;
            }
        } else if let Some((crease, side)) = aim {
            self.swing = Some(self.flap(crease, side));
            self.go(Doing::Lifting, LIFT, 0.35);
        } else if self.wants == Some(Doing::Folding) {
            self.wants = None;
            self.say("STAND A LITTLE FURTHER FROM THE CREASE");
        }
    }

    fn unfold(&mut self) {
        let before = self.world.lies.clone();
        let ride = self.world.rides();
        let Some((crease, moved)) = self.world.folds.last().cloned() else {
            self.say("THERE IS NOTHING TO UNFOLD");
            return;
        };
        if !self.world.unfold() {
            self.say("YOU ARE ON THE BRIDGE. IT WOULD COME APART UNDER YOU");
            return;
        }
        self.hint = None;
        let mut moves = vec![false; before.len()];
        moved.iter().for_each(|&s| moves[s] = true);
        let level = |lies: &[Option<crate::world::Lies>]| lies[moved[0]].map_or(0, |l| l.level);
        let height = (level(&before) + level(&self.world.lies)) as f32 * 0.5 * LAYER;
        let line = self.world.lines[crease];
        let first =
            self.world.lies[moved[0]].map(|l| l.to.transform_point2(scrap_middle(moved[0])));
        let side = line.beyond(first.unwrap_or_default()).signum();
        let mut swing = self.swinging(crease, side, moves, height);
        // The page folds the way it did before it is turned over.
        if ride {
            swing.way = -swing.way;
        }
        swing.ride = ride;
        (swing.from, swing.to, swing.lasts) = (PI, 0.0, if ride { 1.7 } else { 1.1 });
        self.swing = Some(swing);
        self.doing = Doing::Unfolding;
        self.stale = true;
        self.made = self.seconds + 1.0;
    }

    /// The paper has come to rest.
    fn land(&mut self) {
        let Some(swing) = self.swing.take() else {
            return;
        };
        let doing = std::mem::replace(&mut self.doing, Doing::Nothing);
        self.stale = true;
        // The next one has other paper to move.
        self.arrow = None;
        self.folds += 1;
        if doing == Doing::Folding {
            self.world.fold(swing.crease);
            self.made = self.seconds;
        } else if swing.ride {
            self.frame *= swing.turn(PI);
        }
        // Not in `look`, which is asked at every step, as a bridge stays.
        let mut whole = self.world.whole.iter();
        if whole.any(|w| self.world.half(w[0]).picture == Picture::Bridge) {
            self.say("HALF A BRIDGE AND HALF A BRIDGE. CROSS IT");
        }
        self.look();
        if self.phase != Phase::Play {
            return;
        }
        match (self.page, self.world.folds.len(), self.world.turned) {
            (0, 1, false) => {
                self.say("THE BACK OF THE PAPER IS PLAIN AND DRY. WALK TO THE RED CRANE")
            }
            (1, 1, false) => self.say("STEP ONTO THE FLAP, THEN UNFOLD: CIRCLE OR Q"),
            (_, _, true) if swing.ride => {
                self.say("YOU STAYED PUT, AND THE WORLD TURNED OVER. THIS IS ITS BACK")
            }
            _ => {}
        }
    }

    /// Whether anything has come together.
    fn look(&mut self) {
        let (key, moth) = (self.world.has_key(), self.world.has_moth());
        let places: Vec<(usize, Vec2, bool)> = (self.world.whole.iter())
            .map(|w| {
                let half = self.world.half(w[0]);
                let out = [Vec2::Y, Vec2::X, Vec2::NEG_Y, Vec2::NEG_X][half.rim];
                let at = vec2(half.at[0] as f32, half.at[1] as f32) + 0.5 + out * 0.45;
                (w[0], at, half.front)
            })
            .collect();
        if !self.world.take() {
            return;
        }
        self.reprint();
        if self.world.has_key() && !key {
            self.say("A REAL KEY. THE CAGE IS OPEN");
        }
        if self.world.has_moth() && !moth {
            let desk = self.to_desk();
            let moth = places
                .iter()
                .find(|p| self.world.half(p.0).picture == Picture::Moth);
            if let Some(&(_, at, front)) = moth {
                let from = self.anchor(&desk, scrap_at(at), at, front, Vec2::X);
                self.moths.push(Moth {
                    page: self.page,
                    from: from.w_axis.truncate(),
                    born: self.seconds,
                });
                self.say("TWO WINGS THAT MET. A MOTH COMES ALONG WITH YOU");
            }
        }
    }

    /// Prints the page anew, without the halves that are used up.
    fn reprint(&mut self) {
        let page = &PAGES[self.page];
        let sheet = &mut self.pages[self.page].ink;
        let gone: Vec<(bool, Vec2)> = (0..page.halves.len())
            .filter(|&h| !self.world.is_left(h))
            .map(|h| {
                let half = page.halves[h];
                (half.front, vec2(half.at[0] as f32, half.at[1] as f32))
            })
            .collect();
        sheet.indices = sheet
            .indices
            .as_chunks::<3>()
            .0
            .iter()
            .filter(|t| {
                let p = sheet.points[t[0] as usize];
                // The plan of the crane was there before.
                let plan = p.color[2] > 190 && p.color[0] < 190;
                plan || !gone.iter().any(|&(front, at)| {
                    let middle = t.iter().map(|&i| sheet.points[i as usize].at).sum::<Vec2>() / 3.0;
                    p.front == front && middle.floor() == at
                })
            })
            .flatten()
            .copied()
            .collect();
        self.stale = true;
    }

    // ---- Walking

    fn walk(&mut self, tick: &Tick) {
        let stick = tick.input.axis("move");
        self.walking += (stick.length() - self.walking) * (tick.seconds * 14.0).min(1.0);
        if stick.length() < 0.05 {
            return;
        }
        let push = Quat::from_rotation_y(self.yaw) * vec3(stick.x, 0.0, -stick.y);
        self.facing = f32::atan2(-push.x, -push.z);
        let along = self.frame.inverse().transform_vector3(push);
        let along = vec2(along.x, -along.z);
        let Some(lies) = self.world.lies[self.world.on] else {
            return;
        };
        let step = SPEED * tick.seconds;
        let here = lies.to.transform_point2(self.at);
        let ways = [along, vec2(along.x, 0.0), vec2(0.0, along.y)];
        for way in ways {
            if way.length() < 0.05 {
                continue;
            }
            let to = here + way * step;
            let ahead = to + way.normalize() * 0.13;
            let clear = |p| self.world.top(p).and_then(|s| self.world.route(s));
            if clear(ahead).is_none() {
                continue;
            }
            let Some(route) = clear(to) else {
                continue;
            };
            for next in route {
                self.world.step(next);
            }
            let Some(lies) = self.world.lies[self.world.on] else {
                return;
            };
            self.at = lies.to.inverse().transform_point2(to);
            self.stride += way.length() * step;
            self.since_print += way.length() * step;
            if self.since_print > 0.3 {
                self.since_print = 0.0;
                let left = ((self.stride / 0.3) as u32).is_multiple_of(2);
                let facing = lies.to.matrix2.transpose() * way.normalize();
                let ink = footprint(self.at, facing, self.world.on_front(), left);
                self.pages[self.page].ink.print(&PAGES[self.page], &ink);
                self.stale = true;
            }
            break;
        }
        self.arrive();
    }

    fn arrive(&mut self) {
        if !self.world.whole.is_empty() {
            self.look();
        }
        if self.phase == Phase::Play && self.world.at_seal() {
            self.phase = Phase::Leave(self.seconds);
            self.say(
                [
                    "ONE CRANE, AWAKE",
                    "TWO CRANES, AWAKE",
                    "THREE CRANES, AWAKE",
                    "ALL FOUR CRANES, AWAKE",
                ][self.page],
            );
        }
    }

    fn ask(&mut self) {
        self.hint = None;
        // It is only a thought, on a snapshot, however many folds it tries.
        if let Ok(world) = self.world.split() {
            self.help = Some(std::thread::spawn(move || world.solve()));
            self.say("THINKING...");
        }
    }

    fn answer(&mut self) {
        if !self.help.as_ref().is_some_and(JoinHandle::is_finished) {
            return;
        }
        let moves = self.help.take().and_then(|h| h.join().ok()).flatten();
        self.hint = moves.as_ref().and_then(|m| m.first().copied());
        let text = match (self.hint, moves) {
            (Some(Move::Fold(crease, _)), _) => {
                self.chosen = crease;
                "FOLD THIS CREASE FROM WHERE THE RING IS"
            }
            (Some(Move::Unfold(_)), _) => "GO TO THE RING, THEN UNFOLD",
            (None, Some(_)) => "YOU CAN WALK TO WHAT YOU NEED FROM HERE",
            _ => "START THIS PAGE AGAIN: OPTIONS OR R",
        };
        self.say(text);
    }

    fn play(&mut self, tick: &Tick) {
        let input = tick.input;
        if !self.is_busy() {
            let count = self.world.lines.len();
            for (name, by) in [("next", 1), ("previous", count - 1)] {
                if input.pressed(name) {
                    for _ in 0..count {
                        self.chosen = (self.chosen + by) % count;
                        if self.world.outcome(self.chosen) != Outcome::Nothing {
                            break;
                        }
                    }
                    self.hint = None;
                }
            }
            if input.pressed("fold") {
                match self.world.outcome(self.chosen) {
                    Outcome::OnYou => {
                        self.say("IT WOULD COME DOWN ON YOU. STAND FURTHER FROM THE CREASE")
                    }
                    _ => self.wants = Some(Doing::Folding),
                }
            }
            if input.pressed("unfold") {
                self.wants = Some(Doing::Unfolding);
            }
            if input.pressed("hint") && self.help.is_none() {
                self.ask();
            }
            self.walk(tick);
        } else {
            self.walking *= 1.0 - (tick.seconds * 14.0).min(1.0);
        }
        self.answer();
        self.fold();
    }

    // ---- The last folds

    fn lasts(step: usize) -> f32 {
        [1.5, 2.6, 2.4, 2.2, 1.8][step]
    }

    fn stage(step: usize, start: f32, time: f32) -> Stage {
        let since = time - start;
        let part = |k: usize| match step.cmp(&k) {
            std::cmp::Ordering::Less => 0.0,
            std::cmp::Ordering::Equal => ease(since / Self::lasts(k)),
            std::cmp::Ordering::Greater => 1.0,
        };
        let alive = if step == 4 {
            ease((since - 1.6) / 1.5)
        } else {
            0.0
        };
        let beat = (since - 1.6) * 3.6;
        Stage {
            apart: 9.0 * (1.0 - part(0)),
            collapse: part(1),
            petal: part(2),
            neck: part(3),
            wings: part(4),
            flap: alive * (beat.cos() * 0.5 - 0.42),
            bend: alive * (beat - 1.1).sin() * -0.55,
        }
    }

    /// Where the crane flies, once it does.
    fn flight(&self) -> Mat4 {
        let Phase::Whole(4, start) = self.phase else {
            return Mat4::IDENTITY;
        };
        let since = (self.seconds - start - 2.4).max(0.0);
        let speed = ease(since / 4.0);
        let round = since * 0.23 * speed;
        let beat = (self.seconds - start - 1.6) * 3.6;
        let up = 10.0 * ease(since / 5.0) + (beat + 0.6).sin() * 0.45 * speed;
        // Begins the way its neck points, and turns in a wide circle.
        let heading = -PI / 4.0 + round;
        let r = 9.0;
        let side = |angle: f32| vec3(angle.cos(), 0.0, -angle.sin());
        let at = (side(heading) - side(-PI / 4.0)) * r;
        Mat4::from_translation(at + Vec3::Y * up)
            * Mat4::from_rotation_y(round + PI / 2.0 * 0.0)
            * Mat4::from_axis_angle(vec3(1.0, 0.0, -1.0).normalize(), -0.22 * speed)
    }

    fn whole(&mut self, tick: &Tick, step: usize, start: f32) {
        let done = self.seconds > start + Self::lasts(step);
        let end = format!(
            "THE END, WITH {} OF {} MOTHS. AGAIN: OPTIONS OR R",
            self.moths.len(),
            PAGES.len()
        );
        let text = match (step, done) {
            (0, true) => "FOUR PAGES, AND ALL ALONG ONE SHEET. FOLD IT: CROSS OR SPACE",
            (1, true) => "EVERYWHERE YOU WALKED. FOLD IT AGAIN",
            (2, true) => "AND AGAIN",
            (3, true) => "ONCE MORE",
            (4, true) if self.seconds > start + 10.0 => &end,
            (4, true) => "",
            _ => &self.text[0].clone(),
        };
        self.text[0] = text.into();
        if done && step < 4 && tick.input.pressed("fold") {
            self.phase = Phase::Whole(step + 1, self.seconds);
            self.say("");
            self.stale = true;
        }
    }

    // ---- Drawing

    /// Moves the large crane on to its next paths, and has the ones after worked out.
    fn bake_whole(&mut self, step: usize, start: f32) {
        let now = self.seconds;
        let Some(cuts) = self.cuts.clone() else {
            return;
        };
        let fold = (step, start);
        // Those for the fold before, or of a moment long gone, are of no use.
        if std::mem::take(&mut self.stale) || self.ahead.as_ref().is_some_and(|a| now > a.to) {
            self.ahead = Some(Ahead::new(&cuts, fold, now));
        }
        let Some(ahead) = self.ahead.take() else {
            return;
        };
        // A fold may start a frame or two late, but only if what is there is right for now.
        let smooth = step > 0 && now - self.drawn < 0.05;
        let wait = smooth && !ahead.meshes.is_finished() && now < ahead.from + 0.05;
        if wait || now < ahead.from {
            self.ahead = Some(ahead);
            return;
        }
        let still = step < 4 && ahead.to >= start + Self::lasts(step);
        if !still {
            self.ahead = Some(Ahead::new(&cuts, fold, ahead.to));
        }
        let ids = [self.shapes.front, self.shapes.back, self.shapes.ink];
        if let Ok(meshes) = ahead.meshes.join() {
            for (id, mesh) in ids.into_iter().zip(meshes) {
                self.scene.set_mesh(id, mesh);
            }
        }
    }

    /// Works out the paths of the next moment, if the last ones have run out.
    fn bake(&mut self) {
        if let Phase::Whole(step, start) = self.phase {
            self.bake_whole(step, start);
            return;
        }
        let now = self.seconds;
        if !self.stale && (self.baked == f32::MAX || now < self.baked) {
            return;
        }
        self.stale = false;
        let moving = self.swing.as_ref().filter(|s| now < s.end());
        let to = moving.map_or(now, |s| (now + PATH).min(s.end()));
        self.baked = if moving.is_some() { to } else { f32::MAX };
        let corner = CORNERS[self.page] * SIZE as f32;
        let page = &self.pages[self.page];
        let (lies, swing) = (&self.world.lies, self.swing.as_ref());
        let parts = [
            (&page.front, self.shapes.front),
            (&page.back, self.shapes.back),
            (&page.ink, self.shapes.ink),
        ];
        let meshes = parts.map(|(sheet, id)| {
            let place = |p: &Point, t: f32| sheet::place(lies, swing, p, t);
            (id, sheet.mesh(corner, [now, to], place))
        });
        for (id, mesh) in meshes {
            self.scene.set_mesh(id, mesh);
        }
    }

    fn draw_page(&mut self, all: &mut Vec<Instance>, desk: &Mat4) {
        let s = &self.shapes;
        let thing = |mesh, place: Mat4, object| Instance {
            surface: PLAIN,
            ..Instance::new(mesh, place, object)
        };
        let scaled = |size: Vec3| Mat4::from_scale(size);
        for (k, stands) in self.stands.iter().enumerate() {
            if stands.up[0] < 0.04 {
                continue;
            }
            let at = self.anchor(desk, scrap_at(stands.at), stands.at, true, Vec2::X);
            let (mesh, size) = if stands.tree {
                (s.trees[self.page], stands.size)
            } else {
                (s.house, stands.size * 0.75)
            };
            let turn = Mat4::from_rotation_y(stands.yaw);
            let place = at * turn * scaled(vec3(size, size * stands.up[0], size));
            all.push(thing(mesh, place, 40 + k as u32));
        }
        // The crane on its seal, asleep and flat until it can be seen.
        let page = &PAGES[self.page];
        let seal = (0..SIZE * SIZE * 2)
            .find(|k| page.ground(k % 2 == 0, k / 2 % SIZE, k / 2 / SIZE) == b'S');
        if let Some(k) = seal {
            let (front, x, y) = (k % 2 == 0, k / 2 % SIZE, k / 2 / SIZE);
            let at = vec2(x as f32, y as f32) + 0.5;
            let base = self.anchor(desk, scrap_at(at), at, front, Vec2::X);
            let up = self.crane_up[0];
            let mut place = base * scaled(vec3(0.62, 0.62 * up.max(0.02), 0.62));
            let mut pose = 0;
            if let Phase::Leave(start) = self.phase {
                let since = self.seconds - start;
                let from = base.w_axis.truncate();
                let turn = since * 2.2;
                let fly = ease(since / 1.4);
                let to = from
                    + vec3(
                        turn.sin() * fly * 1.6,
                        since * since * 2.4 + since * 0.8,
                        -turn.cos() * fly,
                    );
                place = Mat4::from_translation(to)
                    * Mat4::from_rotation_y(-turn)
                    * scaled(Vec3::splat(0.62));
                pose = usize::from(((since * 9.0) as u32).is_multiple_of(2));
            }
            if up > 0.03 {
                all.push(thing(s.crane[pose], place, 30));
                let locked =
                    page.halves.iter().any(|h| h.picture == Picture::Key) && !self.world.has_key();
                if locked {
                    all.push(thing(
                        s.cage,
                        base * scaled(vec3(0.95, 0.95 * up, 0.95)),
                        31,
                    ));
                }
            }
        }
        for whole in &self.world.whole {
            let half = self.world.half(whole[0]);
            let out = [Vec2::Y, Vec2::X, Vec2::NEG_Y, Vec2::NEG_X][half.rim];
            let at = vec2(half.at[0] as f32, half.at[1] as f32) + 0.5 + out * 0.49;
            let base = self.anchor(desk, scrap_at(at), at, half.front, out);
            let up = ease((self.seconds - self.made) / 0.5);
            let object = 32 + whole[0] as u32;
            match half.picture {
                Picture::Bridge => {
                    all.push(thing(s.bridge, base * scaled(vec3(1.0, up, 1.0)), object))
                }
                Picture::Key => {
                    let bob = Mat4::from_translation(
                        Vec3::Y * (0.15 + (self.seconds * 2.4).sin() * 0.05),
                    );
                    let turn = Mat4::from_rotation_y(self.seconds * 1.6);
                    all.push(thing(
                        s.key,
                        base * bob * turn * scaled(Vec3::splat(0.8 * up)),
                        object,
                    ));
                }
                Picture::Moth => {}
            }
        }
        // Where to fold, and where to stand for it.
        if let (Phase::Play, false, Some(swing)) = (self.phase, self.is_busy(), &self.swing)
            && self.doing == Doing::Lifting
        {
            let sway = Mat4::from_translation(Vec3::Y * (0.12 + (self.seconds * 3.0).sin() * 0.06));
            all.push(Instance {
                surface: SIGN,
                ..Instance::new(s.arrow, sway * *desk, 20)
            });
            debug_assert!(swing.lasts >= 0.0);
        }
        if let Some(Move::Fold(_, scrap) | Move::Unfold(scrap)) = self.hint
            && !self.is_busy()
        {
            let front = self.world.sees(scrap, true);
            let base = self.anchor(desk, scrap, scrap_middle(scrap), front, Vec2::X);
            let size = 0.36 + (self.seconds * 4.0).sin() * 0.05;
            let place = base * Mat4::from_translation(Vec3::Y * 0.03) * scaled(Vec3::splat(size));
            all.push(Instance {
                surface: SIGN,
                shadow: false,
                ..Instance::new(s.ring, place, 21)
            });
        }
    }

    /// The arrow over the chosen crease, from the middle of what moves to where
    /// that lands.
    fn point(&mut self) {
        let Some(swing) = self.swing.as_ref().filter(|_| self.doing == Doing::Lifting) else {
            return;
        };
        let now = (swing.crease, swing.side);
        if self.arrow == Some(now) {
            return;
        }
        self.arrow = Some(now);
        let mut middle = Vec2::ZERO;
        let mut count = 0.0;
        for (scrap, lies) in self.world.lies.iter().enumerate() {
            if let (Some(lies), true) = (lies, swing.moves[scrap]) {
                middle += lies.to.transform_point2(scrap_middle(scrap));
                count += 1.0;
            }
        }
        let from = middle / f32::max(count, 1.0);
        // Not so far from the crease as to leave the picture.
        let foot = from - swing.line.normal * swing.line.beyond(from);
        let far = (from - foot).clamp_length(0.8, 1.7);
        let up = Vec3::Y * swing.way;
        let height = swing.height + 0.1 * swing.way;
        let at = |p: Vec2| vec3(p.x, height, -p.y);
        let mesh = shapes::arrow(at(foot + far), at(foot - far), up);
        self.scene.set_mesh(self.shapes.arrow, mesh);
    }

    fn draw_you(&self, all: &mut Vec<Instance>, at: Vec3, up: Vec3) {
        let hop = (self.stride / 0.3 * PI).sin().abs() * 0.07 * self.walking;
        let lean = (self.stride / 0.3 * PI).cos() * 0.16 * self.walking;
        let breath = 1.0 + (self.seconds * 2.6).sin() * 0.015;
        let tilt = Quat::from_rotation_arc(Vec3::Y, up);
        let place = Mat4::from_translation(at + up * hop)
            * Mat4::from_quat(tilt)
            * Mat4::from_rotation_y(self.facing)
            * Mat4::from_rotation_z(lean)
            * Mat4::from_scale(vec3(0.88, 0.88 * breath, 0.88));
        all.push(Instance {
            surface: PLAIN,
            ..Instance::new(self.shapes.person, place, 10)
        });
    }

    fn draw_moths(&self, all: &mut Vec<Instance>, around: Vec3, wide: f32, size: f32) {
        for (k, moth) in self.moths.iter().enumerate() {
            let since = (self.seconds - moth.born).max(0.0);
            let turn = since * 0.9 + k as f32 * 1.7;
            let drift = vec3(turn.sin(), 0.0, (turn * 0.83).cos()) * wide;
            let bob = Vec3::Y * (1.3 + (since * 2.3 + k as f32).sin() * 0.25) * wide;
            let to = around + drift + bob;
            let at = moth.from.lerp(to, ease(since / 2.5));
            let flap = (since * 17.0).sin() * 0.7 + 0.35;
            for side in [1.0, -1.0] {
                let place = Mat4::from_translation(at)
                    * Mat4::from_rotation_y(-turn)
                    * Mat4::from_scale(vec3(side, 1.0, 1.0) * size)
                    * Mat4::from_rotation_z(flap);
                all.push(Instance {
                    surface: PLAIN,
                    ..Instance::new(self.shapes.wing, place, 60 + k as u32)
                });
            }
        }
    }

    fn draw_desk(&self, all: &mut Vec<Instance>) {
        let s = &self.shapes;
        let thing = |mesh, place: Mat4, object, color: Vec3| Instance {
            surface: PLAIN,
            color,
            ..Instance::new(mesh, place, object)
        };
        all.push(Instance {
            surface: DESK,
            ..Instance::new(s.square, Mat4::from_scale(vec3(400.0, 1.0, 400.0)), 1)
        });
        let put = |x: f32, z: f32, turn: f32| {
            Mat4::from_translation(vec3(x, 0.0, z)) * Mat4::from_rotation_y(turn)
        };
        let pencil = put(6.6, 7.6, 0.24) * Mat4::from_scale(vec3(8.5, 6.5, 6.5));
        all.push(thing(s.pencil, pencil, 2, Vec3::ONE));
        if self.page == 0 && !matches!(self.phase, Phase::Whole(..)) {
            let lying = put(4.6, -0.6, -0.05) * Mat4::from_translation(Vec3::Y * 0.015);
            let size = Mat4::from_rotation_x(-PI / 2.0) * Mat4::from_scale(Vec3::splat(0.058));
            let chalk = vec3(0.80, 0.72, 0.56);
            all.push(thing(s.title, lying * size, 8, chalk));
        }
        // Paper still to be folded.
        for (k, color) in [
            vec3(0.55, 0.12, 0.10),
            vec3(0.75, 0.62, 0.35),
            vec3(0.16, 0.27, 0.45),
            vec3(0.80, 0.74, 0.64),
        ]
        .into_iter()
        .enumerate()
        {
            let at = put(
                -11.5 + k as f32 * 0.16,
                2.2 - k as f32 * 0.1,
                0.3 - k as f32 * 0.17,
            );
            let place = Mat4::from_translation(Vec3::Y * (0.03 + k as f32 * 0.03))
                * at
                * Mat4::from_scale(vec3(5.0, 1.0, 5.0));
            all.push(thing(s.square, place, 3 + k as u32, color));
        }
        // The cranes that are awake wait at the back.
        let awake = match self.phase {
            Phase::Whole(4, start) if self.seconds > start + 3.0 => 0,
            Phase::Whole(..) => PAGES.len(),
            _ => self.page,
        };
        for k in 0..awake {
            let hop = (self.seconds * 2.0 + k as f32 * 1.4).sin().max(0.0).powi(8) * 0.25;
            let apart = if matches!(self.phase, Phase::Whole(..)) {
                12.5
            } else {
                7.2
            };
            let place = put(-3.9 + k as f32 * 2.4, -apart, 0.5 - k as f32 * 0.3)
                * Mat4::from_translation(Vec3::Y * hop)
                * Mat4::from_scale(Vec3::splat(0.95));
            all.push(thing(s.crane[0], place, 12 + k as u32, Vec3::ONE));
        }
    }

    /// A strip of paper with what there is to say.
    fn draw_words(&mut self, all: &mut Vec<Instance>, camera: &Camera) {
        self.text[1] = match self.phase {
            Phase::Play if self.page == 0 => "MOVE: STICK OR WASD    UNFOLD: CIRCLE OR Q    HINT: TRIANGLE OR H".into(),
            Phase::Play => {
                "FOLD: CROSS OR SPACE    UNFOLD: CIRCLE OR Q    OTHER CREASE: R1 OR E    HINT: TRIANGLE OR H".into()
            }
            _ => String::new(),
        };
        for k in 0..2 {
            if self.written[k] != self.text[k] {
                self.written[k] = self.text[k].clone();
                let (mesh, wide) = shapes::words(&self.text[k]);
                self.scene.set_mesh(self.shapes.words[k], mesh);
                self.widths[k] = wide;
            }
        }
        if self.text[0].is_empty() {
            return;
        }
        let ahead = (camera.target - camera.eye).normalize();
        let right = ahead.cross(camera.up).normalize();
        let up = right.cross(ahead);
        let view = Mat4::from_mat3_translation(
            Mat3::from_cols(right, up, -ahead),
            camera.eye + ahead * 2.0,
        );
        let half = 2.0 * (FOV / 2.0).tan();
        let sizes = [half * 0.0098, half * 0.0062];
        let wide = (self.widths[0] * sizes[0]).max(self.widths[1] * sizes[1]) + half * 0.12;
        let two = !self.text[1].is_empty();
        let high = half * if two { 0.205 } else { 0.14 };
        let low = -half * 0.96;
        let upright = Mat4::from_rotation_x(PI / 2.0);
        let mut card = |deep: f32, off: Vec2, color: Vec3, object| {
            let at = vec3(off.x, low + high / 2.0 + off.y, deep);
            let place = view
                * Mat4::from_translation(at)
                * Mat4::from_rotation_z(0.004)
                * upright
                * Mat4::from_scale(vec3(wide, 1.0, high));
            all.push(Instance {
                surface: LABEL,
                shadow: false,
                color,
                ..Instance::new(self.shapes.square, place, object)
            });
        };
        card(
            -0.004,
            vec2(half * 0.006, -half * 0.008),
            vec3(0.03, 0.018, 0.012),
            70,
        );
        card(0.0, Vec2::ZERO, vec3(0.86, 0.78, 0.62), 71);
        for (k, color) in [vec3(0.05, 0.045, 0.075), vec3(0.30, 0.19, 0.12)]
            .into_iter()
            .enumerate()
        {
            let line = if two { [0.108, 0.042][k] } else { 0.044 };
            let at = vec3(-self.widths[k] * sizes[k] / 2.0, low + half * line, 0.003);
            if self.text[k].is_empty() {
                continue;
            }
            all.push(Instance {
                surface: LABEL,
                shadow: false,
                color,
                ..Instance::new(
                    self.shapes.words[k],
                    view * Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(sizes[k])),
                    72 + k as u32,
                )
            });
        }
    }

    /// Where to look from.
    fn follow(&mut self, seconds: f32) {
        let (focus, far) = match self.phase {
            Phase::Whole(step, start) => {
                let since = self.seconds - start;
                let on = self.flight().transform_point3(Vec3::Y * 4.0);
                match step {
                    0 => (vec3(0.0, 0.0, 1.0), 33.0),
                    1 => (Vec3::Y * 4.5, 34.0),
                    2 => (Vec3::Y * 7.0, 41.0),
                    3 => (Vec3::Y * 4.0, 31.0),
                    _ if since < 2.5 => (Vec3::Y * 4.0, 29.0),
                    _ => (on, 30.0),
                }
            }
            _ => {
                let you = self.you(&self.to_desk());
                let slide = matches!(self.phase, Phase::Enter(_) | Phase::Leave(_));
                let you = if slide { Vec3::ZERO } else { you };
                if self.swing.as_ref().is_some_and(|s| s.ride) {
                    // The page stands on its edge under you, and you are on top.
                    (vec3(you.x * 0.5, you.y * 0.9, you.z * 0.75 + 0.4), 19.0)
                } else {
                    (vec3(you.x * 0.45, you.y * 0.75, you.z * 0.22 + 1.2), 14.6)
                }
            }
        };
        let swung = match self.phase {
            Phase::Whole(0, _) => vec2(0.0, 0.05),
            Phase::Whole(1 | 2, _) => vec2(0.25, -0.38),
            Phase::Whole(3, _) => vec2(0.5, -0.45),
            Phase::Whole(_, start) => {
                let since = (self.seconds - start - 2.0).max(0.0);
                vec2(0.5 + since * 0.13, -0.27)
            }
            _ => Vec2::ZERO,
        };
        self.swung += (swung - self.swung) * (seconds * 1.8).min(1.0);
        let quick = (seconds * 3.2).min(1.0);
        self.focus += (focus - self.focus) * quick;
        self.far += (far - self.far) * (seconds * 1.6).min(1.0);
    }
}

/// A spring that ends up at a goal, with a little life in it.
fn spring([at, speed]: [f32; 2], goal: f32, seconds: f32) -> [f32; 2] {
    let speed = speed + ((goal - at) * 190.0 - speed * 15.0) * seconds;
    [at + speed * seconds, speed]
}

impl Game for Crease {
    fn bindings(&self) -> Bindings {
        bindings()
    }

    fn tick(&mut self, tick: &Tick) {
        self.seconds += tick.seconds;
        let look = tick.input.motion("look");
        self.yaw -= look.x;
        self.pitch = (self.pitch - look.y).clamp(0.45, 1.35);
        if tick.input.pressed("again") {
            let done = if let Phase::Whole(..) = self.phase {
                Self::new(0).map(|new| *self = new)
            } else {
                self.pages[self.page] = print(self.page);
                self.moths.retain(|m| m.page != self.page);
                self.open(self.page)
            };
            if let Err(e) = done {
                eprintln!("cannot start again: {e}");
            }
            return;
        }
        match self.phase {
            Phase::Enter(start) if self.seconds > start + 0.9 => self.phase = Phase::Play,
            Phase::Enter(_) => {}
            Phase::Play => self.play(tick),
            Phase::Leave(start) => {
                self.walking *= 1.0 - (tick.seconds * 14.0).min(1.0);
                if self.seconds > start + 2.4 {
                    if self.page + 1 == PAGES.len() {
                        self.join();
                    } else if let Err(e) = self.open(self.page + 1) {
                        eprintln!("cannot turn the page: {e}");
                    }
                }
            }
            Phase::Whole(step, start) => self.whole(tick, step, start),
        }
        if !matches!(self.phase, Phase::Whole(..)) {
            // The page is moved back under the lamp whenever it has wandered off.
            let frame = match &self.swing {
                Some(s) if s.ride => self.frame * s.turn(PI),
                _ => self.frame,
            };
            let goal = -self.off_centre(frame);
            self.shift += (goal - self.shift) * (tick.seconds * 2.6).min(1.0);
            let busy = self.is_busy();
            let lies = self.world.lies[self.world.on];
            let here = lies.map_or(self.at, |l| l.to.transform_point2(self.at));
            let to_eye = Quat::from_rotation_y(self.yaw) * Vec3::Z;
            let to_eye = self.frame.inverse().transform_vector3(to_eye);
            let front = here + vec2(to_eye.x, -to_eye.z) * 0.45;
            for stands in &mut self.stands {
                let scrap = scrap_at(stands.at);
                let seen = !busy && self.world.sees(scrap, true);
                let far = self.world.lies[scrap]
                    .map(|l| l.to.transform_point2(stands.at))
                    .map_or(9.0, |p| p.distance(here).min(p.distance(front) - 0.1));
                // They lie down for you to walk over.
                let goal = if !seen {
                    0.0
                } else if far < 0.42 {
                    0.18
                } else {
                    1.0
                };
                stands.up = spring(stands.up, goal, tick.seconds);
                stands.up[0] = stands.up[0].max(0.0);
            }
            let page = &PAGES[self.page];
            let seen = (0..SIZE * SIZE * 4).any(|s| {
                let (x, y) = (s / 4 % SIZE, s / 4 / SIZE);
                let front = self.world.sees(s, true);
                let shown = front || self.world.sees(s, false);
                shown && page.ground(front, x, y) == b'S'
            });
            let goal = f32::from(u8::from(seen && !busy));
            self.crane_up = spring(self.crane_up, goal, tick.seconds);
        }
        self.follow(tick.seconds);
    }

    fn view(&mut self, _: f32) -> (&Scene, Camera) {
        self.point();
        self.bake();
        self.drawn = self.seconds;
        let pitch = (self.pitch + self.swung.y).clamp(0.12, 1.4);
        let turn = Quat::from_rotation_y(self.yaw + self.swung.x) * Quat::from_rotation_x(-pitch);
        let eye = self.focus + turn * Vec3::Z * self.far;
        let camera = Camera {
            fov: FOV,
            near: 0.2,
            ..Camera::new(eye.with_y(eye.y.max(0.6)), self.focus)
        };
        let mut all = std::mem::take(&mut self.scene.instances);
        all.clear();
        self.draw_desk(&mut all);
        let sheet = |mesh, place, surface, object| Instance {
            surface,
            ..Instance::new(mesh, place, object)
        };
        let (place, wide);
        if let Phase::Whole(step, start) = self.phase {
            let pose = Pose::new(Self::stage(step, start, self.seconds));
            let low = pose.lowest();
            place = self.flight() * Mat4::from_translation(Vec3::Y * (0.03 - low));
            let at = place.transform_point3(Vec3::Y * 0.02);
            let up = place.transform_vector3(Vec3::Y);
            let facing = self.facing;
            if step > 0 {
                // Looks where the neck will point.
                self.facing = place_heading(&place);
            }
            self.draw_you(&mut all, at, up);
            self.facing = if step > 0 { self.facing } else { facing };
            wide = if step == 4 { 26.0 } else { 19.0 };
            self.draw_moths(&mut all, at, 4.0, 1.6);
            if step == 4 {
                self.draw_flock(&mut all, &place, start);
            }
        } else {
            place = self.to_desk();
            self.draw_page(&mut all, &place);
            let you = self.you(&place);
            self.draw_you(&mut all, you, Vec3::Y);
            wide = 12.5;
            self.draw_moths(&mut all, you, 0.8, 0.42);
        }
        for (mesh, surface) in [
            (self.shapes.front, FRONT),
            (self.shapes.back, BACK),
            (self.shapes.ink, PLAIN),
        ] {
            all.push(sheet(mesh, place, surface, 9));
        }
        self.draw_words(&mut all, &camera);

        let scene = &mut self.scene;
        scene.instances = all;
        scene.outlines = false;
        scene.background = vec3(0.0012, 0.0008, 0.0008);
        scene.time = self.seconds;
        let aim = place.transform_point3(Vec3::ZERO).with_y(0.0);
        let aim = if matches!(self.phase, Phase::Whole(..)) {
            aim
        } else {
            Vec3::ZERO
        };
        let whole = matches!(self.phase, Phase::Whole(..));

        scene.shadows = Some((aim + Vec3::Y * if whole { 5.0 } else { 1.5 }, wide));
        // Further off for what is larger, so that it still comes from one side.
        let lamp = if whole {
            // It stays on the side that is looked at.
            Quat::from_rotation_y(self.swung.x * 1.6) * LAMP * 2.2
        } else {
            LAMP
        };
        scene.light = -lamp.normalize();
        scene.lamps = vec![
            Lamp {
                position: aim + lamp,
                reach: if whole { 34.0 } else { 17.0 },
            },
            Lamp {
                position: aim,
                reach: 0.0,
            },
        ];
        let ahead = (camera.target - camera.eye).normalize();
        let right = ahead.cross(camera.up).normalize();
        let dark = 1.0 - ease(self.seconds / 0.8);
        scene.tune = [
            vec4((FOV / 2.0).tan(), dark, 1.0, 0.0),
            right.extend(0.0),
            right.cross(ahead).extend(0.0),
            (-ahead).extend(0.0),
        ];
        (&self.scene, camera)
    }
}

/// The way that the neck of the crane points.
fn place_heading(place: &Mat4) -> f32 {
    let neck = place.transform_vector3(vec3(1.0, 0.0, -1.0));
    f32::atan2(-neck.x, -neck.z)
}

impl Crease {
    /// The small cranes, following the large one.
    fn draw_flock(&self, all: &mut Vec<Instance>, place: &Mat4, start: f32) {
        let since = self.seconds - start - 3.0;
        if since < 0.0 {
            return;
        }
        for k in 0..PAGES.len() {
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let row = (k / 2) as f32;
            // Along the neck, and to the side of it.
            let (ahead, across) = (vec3(0.707, 0.0, -0.707), vec3(0.707, 0.0, 0.707));
            let spot =
                across * side * (10.5 + row * 3.0) - ahead * (3.0 + row * 4.5) + Vec3::Y * 3.5;
            let bob = Vec3::Y * (self.seconds * 3.0 + k as f32 * 1.3).sin() * 0.35;
            let to = place.transform_point3(spot) + bob;
            let from = vec3(-3.9 + k as f32 * 2.4, 0.0, -12.5);
            let at = from.lerp(to, ease(since / 3.5));
            let pose =
                usize::from((((self.seconds + k as f32 * 0.13) * 5.0) as u32).is_multiple_of(2));
            let turn = place_heading(place) + PI / 4.0;
            let place = Mat4::from_translation(at)
                * Mat4::from_rotation_y(turn)
                * Mat4::from_scale(Vec3::splat(2.4));
            all.push(Instance {
                surface: PLAIN,
                ..Instance::new(self.shapes.crane[pose], place, 50 + k as u32)
            });
        }
    }
}

pub fn bindings() -> Bindings {
    let keys = |up, down, left, right| AxisSource::Keys {
        up,
        down,
        left,
        right,
    };
    let (key, pad, mouse) = (Button::Key, Button::Pad, Button::Mouse);
    Bindings::default()
        .axis(
            "move",
            &[
                keys(KeyCode::KeyW, KeyCode::KeyS, KeyCode::KeyA, KeyCode::KeyD),
                keys(
                    KeyCode::ArrowUp,
                    KeyCode::ArrowDown,
                    KeyCode::ArrowLeft,
                    KeyCode::ArrowRight,
                ),
                AxisSource::LeftStick,
            ],
        )
        .motion(
            "look",
            &[MotionSource::Mouse(0.0022), MotionSource::RightStick(2.2)],
        )
        .action(
            "fold",
            &[
                key(KeyCode::Space),
                mouse(MouseButton::Left),
                pad(PadButton::South),
            ],
        )
        .action(
            "unfold",
            &[
                key(KeyCode::KeyQ),
                mouse(MouseButton::Right),
                pad(PadButton::East),
            ],
        )
        .action("next", &[key(KeyCode::KeyE), pad(PadButton::RightTrigger)])
        .action(
            "previous",
            &[key(KeyCode::KeyF), pad(PadButton::LeftTrigger)],
        )
        .action("hint", &[key(KeyCode::KeyH), pad(PadButton::North)])
        .action("again", &[key(KeyCode::KeyR), pad(PadButton::Start)])
}

/// What a player who already knows the way needs to see.
pub struct Situation<'a> {
    pub world: &'a World,
    pub busy: bool,
    pub playing: bool,
    pub last_folds: bool,
    pub chosen: usize,
    /// Where you are on the desk, and what a push of the stick there means.
    pub at: Vec2,
    pub frame: Mat4,
}

impl Crease {
    pub fn situation(&self) -> Situation<'_> {
        let lies = self.world.lies[self.world.on];
        Situation {
            world: &self.world,
            busy: self.is_busy() || self.wants.is_some(),
            playing: self.phase == Phase::Play,
            last_folds: matches!(self.phase, Phase::Whole(..)),
            chosen: self.chosen,
            at: lies.map_or(self.at, |l| l.to.transform_point2(self.at)),
            frame: self.frame,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use winter::app::{Config, Script, run_script};

    use super::*;

    #[test]
    fn the_crane_moves_even_if_it_is_drawn_before_the_next_tick() {
        let mut game = Crease::new(3).unwrap();
        game.skip(4);
        game.view(1.0);
        assert!(game.ahead.is_some());
    }

    /// Folds at once, without waiting for the paper.
    fn fold(game: &mut Crease, crease: usize) -> bool {
        let Outcome::Folds(side) = game.world.outcome(crease) else {
            return false;
        };
        game.swing = Some(game.flap(crease, side));
        game.doing = Doing::Folding;
        game.land();
        true
    }

    fn unfold(game: &mut Crease) {
        game.unfold();
        game.land();
    }

    /// Goes to a scrap that can be reached.
    fn go(game: &mut Crease, to: usize) {
        while game.world.on != to {
            let (back, mut next) = (game.world.reach(), to);
            while back[&next] != game.world.on {
                next = back[&next];
            }
            assert!(game.world.step(next));
        }
        game.at = scrap_middle(to);
    }

    #[test]
    fn a_bridge_does_not_talk_over_a_hint() {
        let mut game = Crease::new(2).unwrap();
        game.phase = Phase::Play;
        while game.world.whole.is_empty() {
            let moves = game.world.solve().unwrap();
            let (Move::Fold(_, from) | Move::Unfold(from)) = moves[0];
            go(&mut game, from);
            match moves[0] {
                Move::Fold(crease, _) => assert!(fold(&mut game, crease)),
                Move::Unfold(_) => unfold(&mut game),
            }
        }
        assert!(game.text[0].starts_with("HALF A BRIDGE"));
        game.say("GO TO THE RING");
        let (script, before) = ("0 axis move 0 1\n12 end", game.at);
        let script = Script::parse(script, &bindings()).unwrap();
        run_script(&mut game, &script, Path::new("."), &Config::default()).unwrap();
        assert_ne!(game.at, before);
        assert_eq!(game.text[0], "GO TO THE RING");
    }

    /// Two folds made in another order leave other paper for the third to move.
    #[test]
    fn the_arrow_is_about_the_paper_as_it_lies() {
        let mut game = Crease::new(3).unwrap();
        go(&mut game, 92);
        let mut arrows = Vec::new();
        for order in [[0, 1], [1, 0]] {
            assert!(order.iter().all(|&crease| fold(&mut game, crease)));
            let Outcome::Folds(side) = game.world.outcome(2) else {
                panic!("the third should fold");
            };
            game.swing = Some(game.flap(2, side));
            game.doing = Doing::Lifting;
            game.point();
            arrows.push(game.scene.mesh(game.shapes.arrow).vertices[0].position);
            game.swing = None;
            order.iter().for_each(|_| unfold(&mut game));
        }
        assert_ne!(arrows[0], arrows[1]);
    }
}
