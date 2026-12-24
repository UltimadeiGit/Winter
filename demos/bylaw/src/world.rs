//! The world and its laws as one graph.

use std::{collections::HashMap, sync::Arc};

use glam::{Vec2, vec2};
use winter::graph::{Engine, Graph, NodeId, Program, TypeId, Value, syntax};

use crate::law::{self, KINDS, Kind, Law};

const MODEL: &str = include_str!("../rules/bylaw.gm");
const RULES: &str = include_str!("../rules/bylaw.grg");
const ROW: f32 = 1.732_050_8;
/// How much further a law reaches with each step.
const SWEEP: f64 = 2.6;

pub type Failure = Box<dyn std::error::Error + Send + Sync>;

/// The picture, seen from above, with north at the top. Every other row is half a
/// plot further right.
const MAP: &str = "\
#################
#################
#...............#
#...S.......S...#
#.......5.......#
#..S............#
#...........S...#
#...............#
#SSSSSSSSSSSSSSS#
#SSSSSSSSSSSSSSS#
#SSSSSSSSSSSSSSS#
#..SSS.....SSS..#
#...............#
#.....4.........#
#...............#
#...............#
#...............#
#...FF.....FFF..#
#FFFFFFFFFFFFFFF#
#FFFFFFFFFFFFFFF#
#FFFFFFFFFFFFFFF#
#..FFF...FF.....#
#...............#
#.........3.....#
#...............#
#...............#
#WWW........WWWW#
#WWWWWWWWWWWWWWW#
#WWWWWWWWWWWWWWW#
#WWWWWWWWWWWWWWW#
#TTTWWWWWWWTTTTT#
#TTTTTTTTTTTTTTT#
#TTTTT2TTTTTTTTT#
#TTTTTTTTTTTTTTT#
#TTTTTTTTTTTTTTT#
#TTTTTTTTTTTTTTT#
#TTTTTTTTTTTTTTT#
#TTTTTTT1TTTTTTT#
#TTTTTTTT@TTTTTT#
#TTTTTTTTTTTTTTT#
#TTTTTTTTTTTTTTT#
#################
#################";

pub const BLOCKS: usize = 5;

/// What the blocks show at first.
const LAWS: [Law; BLOCKS] = {
    use Kind::*;
    [
        [Tree, Nothing, Tree, Tree],
        [Water, Nothing, Water, Nothing],
        [Fire, Tree, Fire, Fire],
        [You, You, Stone, Nothing],
        [Frame, Frame, Frame, Frame],
    ]
};

#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub plot: NodeId,
    pub at: Vec2,
    pub kind: Kind,
}

pub struct World {
    graph: Graph,
    pub you: NodeId,
    /// In the order of the plots, which are never made or destroyed.
    pub cells: Vec<Cell>,
    places: Arc<HashMap<(i32, i32), usize>>,
    by_plot: Arc<HashMap<NodeId, usize>>,
    pub blocks: [NodeId; BLOCKS],
    /// How often each law has been obeyed.
    pub fired: [u32; BLOCKS],
    now: i32,
    classes: Arc<[(TypeId, Kind)]>,
    program: Arc<Program>,
    engine: Engine,
}

fn compile(laws: &[Law]) -> Result<Arc<Program>, Failure> {
    let written = laws.iter().enumerate().map(|(i, l)| law::write(i, *l));
    let text = RULES.to_string() + &written.collect::<String>();
    let files = [("bylaw.grg", &*text), ("bylaw.gm", MODEL)];
    Ok(Arc::new(Program::new(&syntax::parse(&files)?)?))
}

impl World {
    pub fn new() -> Result<Self, Failure> {
        let program = compile(&LAWS)?;
        let model = program.model().clone();
        let node = |name: &str| model.nodes.find(name).expect("the rules define it");
        let edge = |name: &str| model.edges.find(name).expect("the rules define it");
        let mut graph = program.new_graph();
        let (mut cells, mut places) = (Vec::new(), HashMap::new());
        let mut by_plot = HashMap::new();
        let you = graph.add_node(node("You"));
        let blocks = [(); BLOCKS].map(|()| graph.add_node(node("Block")));
        for (r, line) in MAP.lines().enumerate() {
            for (c, letter) in line.chars().enumerate() {
                let kind = match letter {
                    'T' => Kind::Tree,
                    'F' => Kind::Fire,
                    'W' => Kind::Water,
                    'S' => Kind::Stone,
                    '#' => Kind::Frame,
                    _ => Kind::Nothing,
                };
                let at = middle(r as i32, c as i32);
                let plot = graph.add_node(node(kind.class()));
                let body = match letter {
                    '@' => Some(you),
                    '1'..='5' => Some(blocks[letter as usize - '1' as usize]),
                    _ => None,
                };
                let placed = body.filter(|b| *b != you);
                for (on, name, value) in [(plot, "x", at.x), (plot, "z", at.y)].into_iter().chain(
                    placed
                        .iter()
                        .flat_map(|b| [(*b, "x", at.x), (*b, "z", at.y)]),
                ) {
                    let class = graph.node_class(on);
                    let slot = model.nodes[class].slot(name).expect("it has a place");
                    *graph.node_value_mut(on, slot) = f64::from(value).into();
                }
                if let Some(body) = body {
                    graph.add_edge(edge("At"), body, plot);
                }
                places.insert((r as i32, c as i32), cells.len());
                by_plot.insert(plot, cells.len());
                cells.push(Cell { plot, at, kind });
            }
        }
        // Always in the same order, so that the same laws do the same every time.
        let mut sites: Vec<_> = places.iter().map(|(at, i)| (*i, *at)).collect();
        sites.sort_unstable();
        for (i, (r, c)) in sites {
            let below = c + r.rem_euclid(2);
            for near in [(r, c + 1), (r + 1, below - 1), (r + 1, below)] {
                if let Some(&j) = places.get(&near) {
                    graph.add_edge(edge("Beside"), cells[i].plot, cells[j].plot);
                }
            }
        }
        for (block, law) in blocks.iter().zip(LAWS) {
            for (place, kind) in law.iter().enumerate() {
                let picture = graph.add_node(node("Picture"));
                *graph.node_value_mut(picture, 0) = (*kind as i32).into();
                let shows = graph.add_edge(edge("Shows"), *block, picture);
                *graph.edge_value_mut(shows, 0) = (place as i32).into();
            }
        }
        let classes = KINDS.map(|k| (node(k.class()), k));
        let mut world = Self {
            graph,
            you,
            cells,
            places: Arc::new(places),
            by_plot: Arc::new(by_plot),
            blocks,
            fired: [0; BLOCKS],
            now: 0,
            classes: classes.into(),
            engine: Engine::new(program.clone()),
            program,
        };
        // The laws have held for a long time.
        for _ in 0..80 {
            world.step();
        }
        world.fired = [0; BLOCKS];
        Ok(world)
    }

    /// A copy, to try things in or to come back to.
    pub fn split(&self) -> Self {
        Self {
            graph: self.graph.snapshot(),
            you: self.you,
            cells: self.cells.clone(),
            places: self.places.clone(),
            by_plot: self.by_plot.clone(),
            blocks: self.blocks,
            fired: self.fired,
            now: self.now,
            classes: self.classes.clone(),
            program: self.program.clone(),
            engine: Engine::new(self.program.clone()),
        }
    }

    /// Lets every law be obeyed once, everywhere that it reaches.
    pub fn step(&mut self) {
        self.now += 1;
        self.apply("Sweep", &[SWEEP.into()]);
        self.engine.record(true);
        for (i, block) in self.blocks.into_iter().enumerate() {
            let rule = format!("Obey{i}");
            if self.program.rule_names().any(|r| r == rule) {
                self.apply(&rule, &[block.into(), self.now.into()]);
                let history = self.engine.take_history();
                let laws = history.iter().filter(|f| f.rule.starts_with("Law"));
                self.fired[i] += laws.count() as u32;
            }
        }
        self.engine.record(false);
        self.read();
    }

    fn apply(&mut self, rule: &str, on: &[Value]) -> bool {
        let done = self.engine.apply(&mut self.graph, rule, on);
        done.expect("the rules are right").is_some()
    }

    fn read(&mut self) {
        for cell in &mut self.cells {
            let class = self.graph.node_class(cell.plot);
            let kind = self.classes.iter().find(|k| k.0 == class);
            cell.kind = kind.expect("every plot is one of these").1;
        }
    }

    fn edge(&self, name: &str) -> TypeId {
        let edges = &self.program.model().edges;
        edges.find(name).expect("the rules define it")
    }

    /// The pictures on a block, before and then after.
    pub fn pictures(&self, block: usize) -> [NodeId; 4] {
        let shows = self.edge("Shows");
        let mut found = [self.you; 4];
        for edge in self.graph.outgoing(self.blocks[block]) {
            if self.graph.edge_class(edge) == shows
                && let Value::Int(place) = self.graph.edge_value(edge, 0)
            {
                found[*place as usize] = self.graph.target(edge);
            }
        }
        found
    }

    pub fn law(&self, block: usize) -> Law {
        self.pictures(block)
            .map(|p| match self.graph.node_value(p, 0) {
                Value::Int(kind) => KINDS[*kind as usize],
                _ => unreachable!("pictures are numbered"),
            })
    }

    fn laws(&self) -> [Law; BLOCKS] {
        std::array::from_fn(|i| self.law(i))
    }

    /// Reads the laws off the blocks, and makes them the program.
    fn enact(&mut self) {
        self.program = compile(&self.laws()).expect("every law can be written");
        self.engine = Engine::new(self.program.clone());
    }

    pub fn turn(&mut self, block: usize) {
        self.apply("Turn", &[self.blocks[block].into()]);
        self.enact();
    }

    /// Lets two pictures change places. Each is a block and a place on it.
    pub fn swap(&mut self, one: (usize, usize), other: (usize, usize)) {
        let picture = |(block, place): (usize, usize)| self.pictures(block)[place];
        let (one, other) = (picture(one), picture(other));
        self.apply("Swap", &[one.into(), other.into()]);
        self.enact();
    }

    pub fn walk(&mut self, to: usize) {
        self.apply("Walk", &[self.you.into(), self.cells[to].plot.into()]);
    }

    pub fn leave(&mut self) {
        self.apply("Leave", &[self.you.into()]);
    }

    pub fn lift(&mut self, block: usize) -> bool {
        self.apply("Lift", &[self.you.into(), self.blocks[block].into()])
    }

    pub fn put(&mut self, on: usize) -> bool {
        self.apply("Put", &[self.you.into(), self.cells[on].plot.into()])
    }

    fn linked(&self, from: NodeId, by: &str) -> Option<NodeId> {
        let class = self.edge(by);
        let mut edges = self.graph.outgoing(from);
        let edge = edges.find(|&e| self.graph.edge_class(e) == class)?;
        Some(self.graph.target(edge))
    }

    /// Where a block stands, unless it is carried.
    pub fn site(&self, block: usize) -> Option<usize> {
        let plot = self.linked(self.blocks[block], "At")?;
        self.by_plot.get(&plot).copied()
    }

    pub fn carried(&self) -> Option<usize> {
        let block = self.linked(self.you, "Carries")?;
        self.blocks.iter().position(|b| *b == block)
    }

    pub fn is_free(&self) -> bool {
        self.linked(self.you, "At").is_none()
    }

    pub fn cell(&self, at: Vec2) -> Option<usize> {
        let r = (at.y / ROW).round() as i32;
        let near = (r - 1..=r + 1).flat_map(|r| {
            let c = ((at.x - r.rem_euclid(2) as f32) / 2.0).round() as i32;
            [(r, c), (r, c - 1), (r, c + 1)]
        });
        let gap = |&(r, c): &(i32, i32)| middle(r, c).distance_squared(at);
        let nearest = near.min_by(|a, b| gap(a).total_cmp(&gap(b)))?;
        self.places.get(&nearest).copied()
    }

    /// Counted from the north.
    pub fn row(&self, at: Vec2) -> usize {
        (at.y / ROW).round().max(0.0) as usize
    }

    /// Where you stand, unless you are out.
    pub fn start(&self) -> Option<Vec2> {
        let plot = self.linked(self.you, "At")?;
        Some(self.cells[self.by_plot[&plot]].at)
    }

    /// Whether every law that is not asleep has got to all of the picture.
    pub fn has_spread(&self) -> bool {
        let class = self.graph.node_class(self.blocks[0]);
        let reach = self.program.model().nodes[class].slot("reach");
        let reach = reach.expect("the rules define it");
        (0..BLOCKS).all(|b| {
            let Some(site) = self.site(b) else {
                return true;
            };
            let far = |c: &Cell| f64::from(c.at.distance(self.cells[site].at));
            let furthest = self.cells.iter().map(far).fold(0.0, f64::max);
            matches!(self.graph.node_value(self.blocks[b], reach), Value::Double(r) if *r > furthest)
        })
    }

    /// Opposite corners of the picture.
    pub fn size(&self) -> (Vec2, Vec2) {
        let first = self.cells[0].at;
        self.cells
            .iter()
            .fold((first, first), |(lo, hi), c| (lo.min(c.at), hi.max(c.at)))
    }
}

fn middle(r: i32, c: i32) -> Vec2 {
    vec2(c as f32 * 2.0 + r.rem_euclid(2) as f32, r as f32 * ROW)
}

/// A number from 0 to 1 that is always the same for the same place.
pub fn chance(p: Vec2) -> f32 {
    ((p.x * 127.1 + p.y * 311.7).sin() * 4375.85).rem_euclid(1.0)
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    fn count(world: &World, kind: Kind) -> usize {
        world.cells.iter().filter(|c| c.kind == kind).count()
    }

    #[test]
    fn the_world_is_at_rest_until_a_law_is_changed() {
        let mut world = World::new().unwrap();
        for _ in 0..20 {
            world.step();
        }
        assert_eq!(world.fired, [0; BLOCKS]);
    }

    #[test]
    fn turning_a_law_makes_it_run_backwards() {
        let mut world = World::new().unwrap();
        let before = count(&world, Kind::Tree);
        world.turn(0);
        assert_eq!(world.law(0)[2..], [Kind::Tree, Kind::Nothing]);
        for _ in 0..60 {
            world.step();
        }
        assert!(count(&world, Kind::Tree) < before / 2);
    }

    #[test]
    fn a_copy_can_be_changed_without_the_world_noticing() {
        let mut world = World::new().unwrap();
        let mut copy = world.split();
        copy.swap((1, 0), (1, 3));
        for _ in 0..60 {
            copy.step();
        }
        assert!(count(&copy, Kind::Water) > 2 * count(&world, Kind::Water));
        world.step();
        assert_eq!(world.law(1), LAWS[1]);
        assert_eq!(world.fired, [0; BLOCKS]);
    }

    #[test]
    fn no_law_can_flood_or_hang_the_world() {
        let start = World::new().unwrap();
        let (mut steps, mut compiling) = (Vec::new(), Vec::new());
        for number in 0..7usize.pow(4) {
            let law: Law = std::array::from_fn(|i| KINDS[number / 7usize.pow(i as u32) % 7]);
            let mut world = start.split();
            let nodes = (world.graph.node_count(), world.graph.edge_count());
            // Another law that never rests is in force as well.
            let restless = [Kind::Water, Kind::Nothing, Kind::Nothing, Kind::Water];
            for (block, law) in [(3, restless), (4, law)] {
                for (picture, kind) in world.pictures(block).into_iter().zip(law) {
                    *world.graph.node_value_mut(picture, 0) = (kind as i32).into();
                }
            }
            let clock = Instant::now();
            world.enact();
            compiling.push(clock.elapsed());
            for step in 0..12 {
                // As if it had been in force for long.
                if step == 0 {
                    world.apply("Sweep", &[300.0.into()]);
                }
                let (before, clock) = (world.fired, Instant::now());
                world.step();
                steps.push(clock.elapsed());
                for (now, before) in world.fired.iter().zip(before) {
                    assert!((now - before) as usize <= world.cells.len());
                }
            }
            let after = (world.graph.node_count(), world.graph.edge_count());
            assert_eq!(nodes, after, "{law:?}");
        }
        for (what, mut times) in [("a step", steps), ("writing the laws", compiling)] {
            times.sort_unstable();
            let at = |part: usize| times[times.len() * part / 1000];
            println!("{what}: median {:?}, 99.9 % within {:?}", at(500), at(999));
        }
    }
}
