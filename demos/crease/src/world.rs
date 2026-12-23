//! The page as a graph, and a plain copy of it to draw and walk on.

use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex, OnceLock},
};

use glam::{Affine2, Mat2, Vec2, vec2};
use winter::graph::{Engine, Graph, NodeId, Program, TypeId, Value, syntax};

use crate::pages::{Half, Page, Picture, SIZE};

const RULES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/rules/crease.grg");
/// Squares of desk along a side, and how many come before the page.
const DESK: i32 = 24;
const BEFORE: i32 = 8;
/// Quarters of a square: up, right, down, left.
const WAYS: [(i32, i32); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

pub type Failure = Box<dyn std::error::Error + Send + Sync>;

/// A line that the page can be folded along: all p with normal · p = far.
#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub normal: Vec2,
    pub far: f32,
}

impl Line {
    pub fn new([a, b, c]: [f64; 3]) -> Self {
        let long = a.hypot(b);
        Self {
            normal: vec2((a / long) as f32, (b / long) as f32),
            far: (c / long) as f32,
        }
    }

    /// How far it is to one side.
    pub fn beyond(&self, p: Vec2) -> f32 {
        self.normal.dot(p) - self.far
    }

    pub fn mirror(&self) -> Affine2 {
        let n = self.normal;
        let turn = Mat2::from_cols(
            vec2(1.0 - 2.0 * n.x * n.x, -2.0 * n.x * n.y),
            vec2(-2.0 * n.x * n.y, 1.0 - 2.0 * n.y * n.y),
        );
        Affine2::from_mat2_translation(turn, n * 2.0 * self.far)
    }
}

/// Where a scrap is. Its number says where on the page it belongs.
#[derive(Clone, Copy, Debug)]
pub struct Lies {
    pub place: usize,
    pub level: i32,
    pub up: bool,
    /// Whether nothing lies on top of it.
    pub shown: bool,
    /// Takes places on the page to places on the desk.
    pub to: Affine2,
}

/// What folding along a crease would do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    /// There is nothing on the other side.
    Nothing,
    /// The paper would come down on you.
    OnYou,
    /// Which side goes: 1 or -1.
    Folds(f32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// Fold a crease while standing on a scrap.
    Fold(usize, usize),
    Unfold(usize),
}

struct Types {
    at: TypeId,
    shows: TypeId,
    way: TypeId,
    of: TypeId,
    stands: TypeId,
}

#[derive(Clone)]
pub struct World {
    pub graph: Graph,
    /// Snapshots take turns with one engine.
    engine: Arc<Mutex<Engine>>,
    types: Arc<Types>,
    /// None for holes.
    pub scraps: Arc<Vec<Option<NodeId>>>,
    creases: Arc<Vec<NodeId>>,
    halves: Arc<Vec<NodeId>>,
    page: NodeId,
    you: NodeId,
    sheet: &'static Page,
    pub lines: Arc<Vec<Line>>,
    /// By scrap. A copy of what the graph says, as is all that follows.
    pub lies: Vec<Option<Lies>>,
    ways: HashSet<(usize, usize)>,
    pub turned: bool,
    /// The creases folded so far, and the scraps each moved.
    pub folds: Vec<(usize, Vec<usize>)>,
    /// The pictures that are whole, as numbers of their halves.
    pub whole: Vec<[usize; 2]>,
    pub on: usize,
}

fn program() -> Result<Arc<Program>, Failure> {
    static ONCE: OnceLock<Arc<Program>> = OnceLock::new();
    if let Some(program) = ONCE.get() {
        return Ok(program.clone());
    }
    let program = Arc::new(Program::new(&syntax::load(RULES)?)?);
    Ok(ONCE.get_or_init(|| program).clone())
}

/// The scrap at a point of the page, or the place at a point of the desk.
pub fn scrap_at(p: Vec2) -> usize {
    let (x, y, q) = quarter(p);
    let last = SIZE as i32 - 1;
    ((y.clamp(0, last) * SIZE as i32 + x.clamp(0, last)) * 4) as usize + q
}

pub fn place_at(p: Vec2) -> Option<usize> {
    let (x, y, q) = quarter(p);
    let (x, y) = (x + BEFORE, y + BEFORE);
    ((0..DESK).contains(&x) && (0..DESK).contains(&y)).then_some(((y * DESK + x) * 4) as usize + q)
}

fn quarter(p: Vec2) -> (i32, i32, usize) {
    let cell = p.floor();
    let d = p - cell - 0.5;
    let q = match d.x.abs() > d.y.abs() {
        true if d.x > 0.0 => 1,
        true => 3,
        false if d.y > 0.0 => 0,
        false => 2,
    };
    (cell.x as i32, cell.y as i32, q)
}

/// The middle of a quarter of a square.
fn middle(x: i32, y: i32, q: usize) -> Vec2 {
    let (dx, dy) = WAYS[q];
    vec2(x as f32 + 0.5, y as f32 + 0.5) + vec2(dx as f32, dy as f32) / 3.0
}

pub fn scrap_middle(scrap: usize) -> Vec2 {
    let cell = (scrap / 4) as i32;
    middle(cell % SIZE as i32, cell / SIZE as i32, scrap % 4)
}

fn place_middle(place: usize) -> Vec2 {
    let cell = (place / 4) as i32;
    middle(cell % DESK - BEFORE, cell / DESK - BEFORE, place % 4)
}

impl World {
    pub fn new(sheet: &'static Page) -> Result<Self, Failure> {
        let program = program()?;
        let model = program.model().clone();
        let node = |name: &str| model.nodes.find(name).expect("the rules define it");
        let edge = |name: &str| model.edges.find(name).expect("the rules define it");
        let slot = |class: TypeId, name: &str| model.nodes[class].slot(name).expect("it has it");
        let item = |of: &str, name: &str| model.enum_item(of, name).expect("the rules define it");
        let mut graph = program.new_graph();
        let page = graph.add_node(node("Page"));
        let you = graph.add_node(node("You"));

        let (place, scrap) = (node("Place"), node("Scrap"));
        let count = (DESK * DESK * 4) as usize;
        let places: Vec<NodeId> = (0..count)
            .map(|i| {
                let (p, id) = (place_middle(i), graph.add_node(place));
                *graph.node_value_mut(id, slot(place, "x")) = f64::from(p.x).into();
                *graph.node_value_mut(id, slot(place, "y")) = f64::from(p.y).into();
                id
            })
            .collect();
        for i in 0..count {
            let (cell, q) = ((i / 4) as i32, i % 4);
            graph.add_edge(edge("Beside"), places[i], places[i / 4 * 4 + (q + 1) % 4]);
            graph.add_edge(edge("Beside"), places[i], places[i / 4 * 4 + (q + 3) % 4]);
            let (x, y) = (cell % DESK + WAYS[q].0, cell / DESK + WAYS[q].1);
            if (0..DESK).contains(&x) && (0..DESK).contains(&y) {
                let next = ((y * DESK + x) * 4) as usize + (q + 2) % 4;
                graph.add_edge(edge("Beside"), places[i], places[next]);
            }
        }
        let crease = node("Crease");
        let along = model.edges[edge("Across")]
            .slot("along")
            .expect("it has it");
        let lines: Vec<Line> = sheet.creases.iter().map(|&c| Line::new(c)).collect();
        let creases: Vec<NodeId> = lines
            .iter()
            .map(|line| {
                let id = graph.add_node(crease);
                let values = [
                    ("nx", line.normal.x),
                    ("ny", line.normal.y),
                    ("d", line.far),
                ];
                for (name, value) in values {
                    *graph.node_value_mut(id, slot(crease, name)) = f64::from(value).into();
                }
                let mirror = line.mirror();
                for i in 0..count {
                    let to = mirror.transform_point2(place_middle(i));
                    if let Some(j) = place_at(to) {
                        let across = graph.add_edge(edge("Across"), places[i], places[j]);
                        *graph.edge_value_mut(across, along) = id.into();
                    }
                }
                id
            })
            .collect();
        let scraps: Vec<Option<NodeId>> = (0..SIZE * SIZE * 4)
            .map(|i| {
                let (x, y) = (i / 4 % SIZE, i / 4 / SIZE);
                if sheet.ground(true, x, y) == b'o' {
                    return None;
                }
                let id = graph.add_node(scrap);
                for (name, front) in [("front", true), ("back", false)] {
                    let kind = match sheet.ground(front, x, y) {
                        b'~' => "WATER",
                        b'S' => "SEAL",
                        _ => "LAND",
                    };
                    *graph.node_value_mut(id, slot(scrap, name)) = item("Ground", kind);
                }
                let place = place_at(scrap_middle(i)).expect("the page is on the desk");
                graph.add_edge(edge("At"), id, places[place]);
                Some(id)
            })
            .collect();
        let half = node("Half");
        let halves: Vec<NodeId> = sheet
            .halves
            .iter()
            .map(|h| {
                let id = graph.add_node(half);
                *graph.node_value_mut(id, slot(half, "front")) = h.front.into();
                let picture = match h.picture {
                    Picture::Bridge => "BRIDGE",
                    Picture::Key => "KEY",
                    Picture::Moth => "MOTH",
                };
                *graph.node_value_mut(id, slot(half, "picture")) = item("Picture", picture);
                let first = (h.at[1] * SIZE + h.at[0]) * 4;
                for q in 0..4 {
                    let scrap = scraps[first + q].expect("halves are not in holes");
                    graph.add_edge(edge("On"), id, scrap);
                    if q == h.rim {
                        graph.add_edge(edge("Rim"), id, scrap);
                    }
                }
                id
            })
            .collect();
        let on = (sheet.start[1] * SIZE + sheet.start[0]) * 4;
        graph.add_edge(edge("Stands"), you, scraps[on].expect("you start on land"));
        let types = Types {
            at: edge("At"),
            shows: edge("Shows"),
            way: edge("Way"),
            of: edge("Of"),
            stands: edge("Stands"),
        };
        let mut world = Self {
            graph,
            engine: Mutex::new(Engine::new(program)).into(),
            types: types.into(),
            scraps: scraps.into(),
            creases: creases.into(),
            halves: halves.into(),
            page,
            you,
            sheet,
            lines: lines.into(),
            lies: Vec::new(),
            ways: HashSet::new(),
            turned: false,
            folds: Vec::new(),
            whole: Vec::new(),
            on,
        };
        world.lies = (world.scraps.iter())
            .map(|s| {
                s.map(|_| Lies {
                    place: 0,
                    level: 0,
                    up: true,
                    shown: true,
                    to: Affine2::IDENTITY,
                })
            })
            .collect();
        world.apply("Settle", &[]);
        world.read();
        Ok(world)
    }

    /// A snapshot that another thread can work on.
    pub fn split(&self) -> Result<Self, Failure> {
        Ok(Self {
            engine: Mutex::new(Engine::new(program()?)).into(),
            ..self.clone()
        })
    }

    fn apply(&mut self, rule: &str, on: &[Value]) -> bool {
        let mut engine = self.engine.lock().expect("rules do not panic");
        let done = engine.apply(&mut self.graph, rule, on);
        done.expect("the rules are right").is_some()
    }

    /// Copies what is needed out of the graph.
    fn read(&mut self) {
        let (graph, types) = (&self.graph, &self.types);
        let node = |class: &str, name: &str| {
            let nodes = &graph.model().nodes;
            let class = nodes.find(class).expect("the rules define it");
            nodes[class].slot(name).expect("it has it")
        };
        let (up, turned) = (node("Scrap", "up"), node("Page", "turned"));
        let place_x = node("Place", "x");
        let place_y = node("Place", "y");
        let numbers: HashMap<NodeId, usize> = (self.scraps.iter().enumerate())
            .filter_map(|(i, s)| Some(((*s)?, i)))
            .collect();
        for (i, scrap) in self.scraps.iter().enumerate() {
            let (Some(scrap), Some(lies)) = (scrap, &mut self.lies[i]) else {
                continue;
            };
            let mut edges = graph.outgoing(*scrap);
            let at = edges.find(|&e| graph.edge_class(e) == types.at);
            let at = at.expect("every scrap lies somewhere");
            let place = graph.target(at);
            let number = |slot| match graph.node_value(place, slot) {
                Value::Double(v) => *v as f32,
                _ => 0.0,
            };
            let level = match graph.edge_value(at, 0) {
                Value::Int(level) => *level,
                _ => 0,
            };
            let mut shows = graph.incoming(*scrap);
            *lies = Lies {
                place: place_at(vec2(number(place_x), number(place_y))).expect("it is on the desk"),
                level,
                up: *graph.node_value(*scrap, up) == Value::Boolean(true),
                shown: shows.any(|e| graph.edge_class(e) == types.shows),
                to: lies.to,
            };
        }
        self.ways = graph
            .edges_of(types.way)
            .map(|e| (numbers[&graph.source(e)], numbers[&graph.target(e)]))
            .collect();
        self.turned = *graph.node_value(self.page, turned) == Value::Boolean(true);
        let wholes = graph.nodes_of(graph.model().nodes.find("Whole").expect("defined"));
        self.whole = wholes
            .map(|w| {
                let of = graph.outgoing(w);
                let of = of.filter(|&e| graph.edge_class(e) == types.of);
                let halves = of.map(|e| {
                    let half = graph.target(e);
                    let mut all = self.halves.iter();
                    all.position(|&h| h == half).expect("it is one of them")
                });
                let halves: Vec<usize> = halves.collect();
                [halves[0], halves[1]]
            })
            .collect();
    }

    fn has(&self, name: &str) -> bool {
        let class = self.graph.node_class(self.you);
        let slot = self.graph.model().nodes[class].slot(name);
        *self.graph.node_value(self.you, slot.expect("you do")) == Value::Boolean(true)
    }

    pub fn has_key(&self) -> bool {
        self.has("key")
    }

    pub fn has_moth(&self) -> bool {
        self.has("moth")
    }

    /// Whether half of a picture has not been used up.
    pub fn is_left(&self, half: usize) -> bool {
        self.graph.has_node(self.halves[half])
    }

    /// Whether one would see a side of a scrap from above.
    pub fn sees(&self, scrap: usize, front: bool) -> bool {
        self.lies[scrap].is_some_and(|l| l.shown && (l.up != self.turned) == front)
    }

    /// The side of the scrap under your feet that you are on.
    pub fn on_front(&self) -> bool {
        self.sees(self.on, true)
    }

    fn moving(&self, crease: usize, side: f32) -> impl Iterator<Item = usize> + '_ {
        let line = self.lines[crease];
        (self.lies.iter().enumerate())
            .filter(move |(_, lies)| {
                lies.is_some_and(|l| line.beyond(place_middle(l.place)) * side > 0.0)
            })
            .map(|(i, _)| i)
    }

    pub fn outcome(&self, crease: usize) -> Outcome {
        let line = self.lines[crease];
        let here = place_middle(self.lies[self.on].expect("you stand on it").place);
        let side = -line.beyond(here).signum();
        let mirrored = place_at(line.mirror().transform_point2(here));
        let mut any = false;
        for i in self.moving(crease, side) {
            any = true;
            if self.lies[i].map(|l| l.place) == mirrored {
                return Outcome::OnYou;
            }
        }
        if any {
            Outcome::Folds(side)
        } else {
            Outcome::Nothing
        }
    }

    /// Folds the far side of a crease over.
    pub fn fold(&mut self, crease: usize) -> bool {
        let Outcome::Folds(side) = self.outcome(crease) else {
            return false;
        };
        let moved: Vec<usize> = self.moving(crease, side).collect();
        let on = [self.creases[crease].into(), f64::from(side).into()];
        let before = self.clone();
        self.apply("Fold", &on);
        self.carry(crease, &moved);
        self.folds.push((crease, moved));
        self.read();
        self.keep_dry(before)
    }

    /// Goes back to a snapshot if you would now be in the water, as happens when
    /// the bridge you are on comes apart. Says if all is well.
    fn keep_dry(&mut self, before: Self) -> bool {
        let front = self.on_front();
        let (x, y) = (self.on / 4 % SIZE, self.on / 4 / SIZE);
        let bridged = self.whole.iter().flatten().any(|&h| {
            let half = self.half(h);
            half.picture == Picture::Bridge && half.at == [x, y]
        });
        let dry = bridged || self.sheet.ground(front, x, y) != b'~';
        if !dry {
            *self = before;
        }
        dry
    }

    /// Whether you are on the part that the last fold brought over.
    pub fn rides(&self) -> bool {
        (self.folds.last()).is_some_and(|(_, moved)| moved.contains(&self.on))
    }

    pub fn unfold(&mut self) -> bool {
        let (ride, before) = (self.rides(), self.clone());
        let Some((crease, moved)) = self.folds.pop() else {
            return false;
        };
        self.apply("Unfold", &[ride.into()]);
        self.carry(crease, &moved);
        self.read();
        self.keep_dry(before)
    }

    fn carry(&mut self, crease: usize, moved: &[usize]) {
        let mirror = self.lines[crease].mirror();
        for &i in moved {
            if let Some(lies) = &mut self.lies[i] {
                lies.to = mirror * lies.to;
            }
        }
    }

    /// The scrap on top at a point of the desk.
    pub fn top(&self, p: Vec2) -> Option<usize> {
        let place = place_at(p)?;
        let mut all = self.lies.iter();
        all.position(|l| l.is_some_and(|l| l.shown && l.place == place))
    }

    fn next(&self, from: usize) -> impl Iterator<Item = usize> + '_ {
        let place = self.lies[from].map_or(0, |l| l.place);
        let here = place_middle(place);
        // Those that touch are never far off, so only a few need asking.
        (self.lies.iter().enumerate())
            .filter(move |(_, l)| {
                l.is_some_and(|l| l.shown && place_middle(l.place).distance_squared(here) < 0.5)
            })
            .map(|(i, _)| i)
            .filter(move |&i| self.ways.contains(&(from, i)))
    }

    /// Every scrap one can walk to, each with the one before it on the way.
    pub fn reach(&self) -> HashMap<usize, usize> {
        let mut from = HashMap::from([(self.on, self.on)]);
        let mut queue = vec![self.on];
        let mut k = 0;
        while let Some(&here) = queue.get(k) {
            k += 1;
            for next in self.next(here) {
                from.entry(next).or_insert_with(|| {
                    queue.push(next);
                    here
                });
            }
        }
        from
    }

    /// Whether a short step can end on a scrap, and by way of which others.
    pub fn route(&self, to: usize) -> Option<Vec<usize>> {
        if to == self.on {
            return Some(Vec::new());
        }
        if self.ways.contains(&(self.on, to)) {
            return Some(vec![to]);
        }
        // Around a corner.
        for a in self.next(self.on) {
            if self.ways.contains(&(a, to)) {
                return Some(vec![a, to]);
            }
        }
        for a in self.next(self.on) {
            if let Some(b) = self.next(a).find(|&b| self.ways.contains(&(b, to))) {
                return Some(vec![a, b, to]);
            }
        }
        None
    }

    /// Steps onto a scrap next to this one. The rule says whether one can.
    pub fn step(&mut self, to: usize) -> bool {
        let Some(scrap) = self.scraps[to] else {
            return false;
        };
        let done = self.apply("Step", &[scrap.into()]);
        if done {
            self.on = to;
        }
        done
    }

    /// Takes a key, and lets moths go. Says if either happened.
    pub fn take(&mut self) -> bool {
        if self.whole.is_empty() {
            return false;
        }
        let done = self.apply("Take", &[]) | self.apply("Free", &[]);
        if done {
            self.read();
        }
        done
    }

    pub fn at_seal(&mut self) -> bool {
        self.apply("Sealed", &[])
    }

    pub fn half(&self, half: usize) -> Half {
        self.sheet.halves[half]
    }

    /// For the solver, which does not walk but only knows where one could.
    fn put(&mut self, scrap: usize) {
        let mut mine = self.graph.outgoing(self.you);
        let edge = mine.find(|&e| self.graph.edge_class(e) == self.types.stands);
        let edge = edge.expect("you stand somewhere");
        let node = self.scraps[scrap].expect("it is not a hole");
        drop(mine);
        self.graph.set_target(edge, node);
        self.on = scrap;
    }

    /// What tells apart situations that matter: all that is folded, and the land
    /// one is on.
    fn key(&self, reach: &HashMap<usize, usize>) -> (Vec<(usize, usize)>, bool, bool, usize) {
        let folds = self.folds.iter().map(|(c, moved)| (*c, moved[0])).collect();
        let land = *reach.keys().min().expect("you are there");
        (folds, self.turned, self.has_key(), land)
    }

    /// Picks up what can be had without folding.
    fn gather(&mut self) {
        let wanted: Vec<usize> = self.whole.iter().flatten().copied().collect();
        let here = self.on;
        for half in wanted {
            if self.is_left(half) && self.half(half).picture == Picture::Key {
                let at = self.half(half).at;
                let scrap = (at[1] * SIZE + at[0]) * 4;
                if self.reach().contains_key(&scrap) {
                    self.put(scrap);
                    self.take();
                    self.put(here);
                }
            }
        }
    }

    fn done(&self, reach: &HashMap<usize, usize>) -> bool {
        let locked =
            (0..self.halves.len()).any(|h| self.is_left(h) && self.half(h).picture == Picture::Key);
        !locked
            && reach.keys().any(|&s| {
                let front = self.sees(s, true);
                self.sheet.ground(front, s / 4 % SIZE, s / 4 / SIZE) == b'S'
            })
    }

    /// Every situation that one move leads to. There is one for each separate
    /// piece of land on which it could leave you.
    fn moves(&self, reach: &HashMap<usize, usize>) -> Vec<(Move, Self)> {
        let mut found = Vec::new();
        let mut stands: Vec<usize> = reach.keys().copied().collect();
        stands.sort_unstable();
        for choice in 0..=self.lines.len() {
            let mut seen = HashSet::new();
            let mut lands: HashSet<(usize, bool)> = HashSet::new();
            for &stand in &stands {
                // Folding the same way leaves the same paper, so it is only done
                // again for land not yet known to belong with some other.
                let mut next = self.clone();
                next.put(stand);
                let (kind, side) = if choice == self.lines.len() {
                    if next.folds.is_empty() {
                        break;
                    }
                    (Move::Unfold(stand), next.rides())
                } else {
                    let Outcome::Folds(side) = next.outcome(choice) else {
                        continue;
                    };
                    (Move::Fold(choice, stand), side > 0.0)
                };
                if lands.contains(&(stand, side)) {
                    continue;
                }
                let done = match kind {
                    Move::Fold(crease, _) => next.fold(crease),
                    Move::Unfold(_) => next.unfold(),
                };
                if !done {
                    continue;
                }
                next.gather();
                let reach = next.reach();
                lands.extend(reach.keys().map(|&s| (s, side)));
                if seen.insert(next.key(&reach)) {
                    found.push((kind, next));
                }
            }
        }
        found
    }

    /// The shortest way to the seal, found by trying moves on snapshots.
    pub fn solve(&self) -> Option<Vec<Move>> {
        let mut first = self.clone();
        first.gather();
        let mut seen = HashSet::new();
        let mut queue = vec![(first, usize::MAX, Move::Unfold(0))];
        let mut k = 0;
        while k < queue.len() {
            let world = queue[k].0.clone();
            let reach = world.reach();
            if world.done(&reach) {
                let mut moves = Vec::new();
                while queue[k].1 != usize::MAX {
                    moves.push(queue[k].2);
                    k = queue[k].1;
                }
                moves.reverse();
                return Some(moves);
            }
            if seen.insert(world.key(&reach)) {
                let next = world.moves(&reach);
                queue.extend(next.into_iter().map(|(kind, next)| (next, k, kind)));
            }
            k += 1;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::PAGES;

    #[test]
    fn pages_take_as_many_moves_as_they_should() {
        for (page, moves) in PAGES.iter().zip([1, 3, 3, 6]) {
            let world = World::new(page).unwrap();
            assert_eq!(world.solve().map(|m| m.len()), Some(moves));
        }
    }

    /// However one folds, there is still a way to the seal, and one to the moth.
    #[test]
    fn one_cannot_get_stuck() {
        for page in &PAGES {
            let mut seen = HashSet::new();
            let mut queue = vec![World::new(page).unwrap()];
            let mut moth = false;
            while let Some(world) = queue.pop() {
                let reach = world.reach();
                let mut after = world.clone();
                after.take();
                moth |= after.has_moth();
                if seen.insert(world.key(&reach)) {
                    assert!(world.solve().is_some(), "stuck after {:?}", world.folds);
                    queue.extend(world.moves(&reach).into_iter().map(|(_, w)| w));
                }
            }
            assert!(seen.len() > 3);
            assert!(moth, "the moth cannot be freed");
        }
    }

    #[test]
    fn unfolding_puts_everything_back() {
        for page in &PAGES {
            let start = World::new(page).unwrap();
            for crease in 0..start.lines.len() {
                let mut world = start.clone();
                if !world.fold(crease) {
                    continue;
                }
                assert!(world.lies.iter().flatten().any(|l| !l.shown));
                world.unfold();
                for (now, then) in world.lies.iter().zip(&start.lies) {
                    let same = |l: &Option<Lies>| l.map(|l| (l.place, l.level, l.up, l.shown));
                    assert_eq!(same(now), same(then));
                }
                assert!(world.ways == start.ways);
            }
        }
    }
}
