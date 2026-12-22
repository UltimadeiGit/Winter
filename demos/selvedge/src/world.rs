//! The knitting as a graph, and a plain copy of it to draw and walk on.

use std::{collections::HashMap, sync::Arc};

use glam::{Vec3, vec3};
use winter::graph::{Engine, Graph, NodeId, Program, TypeId, Value, syntax};

use crate::land::{self, Sheet};

const RULES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/rules/selvedge.grg");

pub type Failure = Box<dyn std::error::Error + Send + Sync>;

/// Width and height of a stitch of the land, in metres.
pub const GAUGE: f32 = 0.28;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pattern {
    #[default]
    Plain,
    Rib,
    Lace,
    Cable,
    /// Everything at once, at the end.
    Whole,
}

pub const PATTERNS: [(Pattern, &str); 4] = [
    (Pattern::Plain, "PLAIN"),
    (Pattern::Rib, "RIB"),
    (Pattern::Lace, "LACE"),
    (Pattern::Cable, "CABLE"),
];

/// What a stitch looks like from the front.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Face {
    #[default]
    Knit,
    Purl,
    /// A stitch with nothing behind it.
    Open,
}

/// Where a stitch is. Its three directions are as long as the stitch is large.
#[derive(Clone, Copy, Debug, Default)]
pub struct Place {
    pub at: Vec3,
    /// Along the row, towards the next row, and out of the cloth.
    pub right: Vec3,
    pub up: Vec3,
    pub out: Vec3,
    pub face: Face,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    Cloth(usize),
    You,
    Moth,
}

#[derive(Clone, Copy, Debug)]
pub struct Stitch {
    pub node: NodeId,
    pub dye: u8,
    pub owner: Owner,
    pub place: Place,
    /// When it was knitted, in seconds.
    pub born: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// What the game is played on.
    Land,
    Sea,
    Sky,
    Hill,
    Tree,
    Knoll,
    Made(Pattern),
}

#[derive(Clone, Debug)]
pub struct Cloth {
    pub node: NodeId,
    pub kind: Kind,
    /// In the order they were worked.
    pub stitches: Vec<usize>,
    /// Whether it can be pulled before the end.
    pub loose: bool,
    pub bound: bool,
    pub middle: Vec3,
}

pub struct World {
    graph: Graph,
    engine: Engine,
    model: [TypeId; 3],
    you: NodeId,
    moth: NodeId,
    pub stitches: Vec<Stitch>,
    pub cloths: Vec<Cloth>,
    /// The yarn you have, the last bit wound last. And what the moth has eaten.
    pub yours: Vec<usize>,
    pub eaten: Vec<usize>,
    /// Where each flower stands, and the height it holds something at.
    pub flowers: Vec<(NodeId, Vec3, Option<f32>)>,
    numbers: HashMap<NodeId, usize>,
    /// The stitches that can be stood on, by where they are.
    ground: HashMap<(i32, i32), Vec<usize>>,
}

fn square(at: Vec3) -> (i32, i32) {
    ((at.x / 0.5).floor() as i32, (at.z / 0.5).floor() as i32)
}

impl World {
    pub fn new() -> Result<Self, Failure> {
        let program = Arc::new(Program::new(&syntax::load(RULES)?)?);
        let model = program.model();
        let node = |name: &str| model.nodes.find(name).expect("the rules define it");
        let classes = ["Stitch", "Cloth", "Flower"].map(node);
        let mut graph = program.new_graph();
        let (you, moth) = (graph.add_node(node("You")), graph.add_node(node("Moth")));
        let mut world = Self {
            graph,
            engine: Engine::new(program.clone()),
            model: classes,
            you,
            moth,
            stitches: Vec::new(),
            cloths: Vec::new(),
            yours: Vec::new(),
            eaten: Vec::new(),
            flowers: Vec::new(),
            numbers: HashMap::new(),
            ground: HashMap::new(),
        };
        for sheet in land::sheets() {
            world.add(&program, sheet);
        }
        for at in land::flowers() {
            let flower = world.graph.add_node(world.model[2]);
            world.flowers.push((flower, at, None));
        }
        Ok(world)
    }

    /// Adds a cloth that was there before the game began.
    fn add(&mut self, program: &Program, sheet: Sheet) {
        let edge = |name: &str| {
            program
                .model()
                .edges
                .find(name)
                .expect("the rules define it")
        };
        let node = |name: &str| {
            program
                .model()
                .nodes
                .find(name)
                .expect("the rules define it")
        };
        let slot = |class: TypeId, name: &str| {
            let slot = program.model().nodes[class].slot(name);
            slot.expect("the rules define it")
        };
        let [then, hangs, within, above, of, tip, last] =
            ["Then", "Hangs", "In", "Above", "Of", "Tip", "Last"].map(edge);
        let (stitch, row_class) = (self.model[0], node("Row"));
        let cloth = self.graph.add_node(self.model[1]);
        let loose = slot(self.model[1], "loose");
        *self.graph.node_value_mut(cloth, loose) = Value::Boolean(sheet.loose);
        let (mut all, mut middle): (Vec<usize>, Vec3) = (Vec::new(), Vec3::ZERO);
        let mut below: Option<(NodeId, Vec<usize>)> = None;
        for (r, places) in sheet.rows.into_iter().enumerate() {
            let row = self.graph.add_node(row_class);
            self.graph.add_edge(of, row, cloth);
            let mut made: Vec<usize> = Vec::new();
            for (place, dye) in places {
                let n = self.stitches.len();
                let id = self.graph.add_node(stitch);
                *self.graph.node_value_mut(id, slot(stitch, "n")) = Value::Int(n as i32);
                *self.graph.node_value_mut(id, slot(stitch, "dye")) = Value::Int(dye.into());
                self.graph.add_edge(within, id, row);
                self.numbers.insert(id, n);
                self.stitches.push(Stitch {
                    node: id,
                    dye,
                    owner: Owner::Cloth(self.cloths.len()),
                    place,
                    born: -9.0,
                });
                middle += place.at;
                made.push(n);
            }
            if let Some((under, stitches)) = &below {
                self.graph.add_edge(above, row, *under);
                for (k, &n) in made.iter().enumerate() {
                    // Rows can differ in length, where the cloth narrows.
                    let on = stitches[k * stitches.len() / made.len()];
                    let (from, to) = (self.stitches[n].node, self.stitches[on].node);
                    self.graph.add_edge(hangs, from, to);
                }
            }
            // One row is worked to the right and the next to the left.
            let mut order = made.clone();
            if r % 2 == 1 {
                order.reverse();
            }
            for n in order {
                if let Some(&before) = all.last() {
                    let (from, to) = (self.stitches[n].node, self.stitches[before].node);
                    self.graph.add_edge(then, from, to);
                }
                all.push(n);
            }
            below = Some((row, made));
        }
        if let (Some((row, _)), Some(&end)) = (below, all.last()) {
            self.graph.add_edge(last, cloth, row);
            self.graph.add_edge(tip, cloth, self.stitches[end].node);
        }
        if matches!(sheet.kind, Kind::Land | Kind::Knoll) {
            for &n in &all {
                let cell = square(self.stitches[n].place.at);
                self.ground.entry(cell).or_default().push(n);
            }
        }
        self.cloths.push(Cloth {
            node: cloth,
            kind: sheet.kind,
            middle: middle / all.len().max(1) as f32,
            stitches: all,
            loose: sheet.loose,
            bound: false,
        });
    }

    /// Applies a rule. Gives back what it returned, if it could be applied.
    fn apply(&mut self, rule: &str, on: &[Value]) -> Option<Vec<Value>> {
        let done = self.engine.apply(&mut self.graph, rule, on);
        done.expect("the rules are right")
    }

    fn number(&self, returned: &[Value]) -> usize {
        match returned {
            [Value::Node(id)] => self.numbers[id],
            _ => panic!("the rule returns one stitch"),
        }
    }

    /// Pulls the loose end of a cloth by one stitch, for yourself or the moth.
    pub fn pull(&mut self, cloth: usize, moth: bool) -> Option<usize> {
        let who = if moth { self.moth } else { self.you };
        let done = self.apply("Pull", &[who.into(), self.cloths[cloth].node.into()])?;
        let n = self.number(&done);
        let popped = self.cloths[cloth].stitches.pop();
        debug_assert_eq!(popped, Some(n));
        self.cloths[cloth].bound = false;
        if let Some(cell) = self.ground.get_mut(&square(self.stitches[n].place.at)) {
            cell.retain(|&s| s != n);
        }
        if moth {
            self.stitches[n].owner = Owner::Moth;
            self.eaten.push(n);
        } else {
            self.stitches[n].owner = Owner::You;
            self.yours.push(n);
        }
        self.settle();
        Some(n)
    }

    /// Lets go of what no longer rests on a flower.
    fn settle(&mut self) {
        for flower in &mut self.flowers {
            if flower.2.is_some() && self.graph.outgoing(flower.0).next().is_none() {
                flower.2 = None;
            }
        }
    }

    /// Starts something new on the edge that a stitch is part of.
    pub fn cast_on(&mut self, edge: usize, pattern: Pattern) -> Option<usize> {
        let edge = self.stitches[edge].node;
        let done = self.apply("CastOn", &[edge.into(), Value::Int(pattern as i32)])?;
        let [Value::Node(node)] = done[..] else {
            panic!("the rule returns a cloth");
        };
        self.cloths.push(Cloth {
            node,
            kind: Kind::Made(pattern),
            stitches: Vec::new(),
            loose: true,
            bound: false,
            middle: Vec3::ZERO,
        });
        Some(self.cloths.len() - 1)
    }

    /// Starts the one cloth that everything becomes.
    pub fn begin(&mut self) -> usize {
        let done = self.apply("Begin", &[]).expect("it needs nothing");
        let [Value::Node(node)] = done[..] else {
            panic!("the rule returns a cloth");
        };
        self.cloths.push(Cloth {
            node,
            kind: Kind::Made(Pattern::Whole),
            stitches: Vec::new(),
            loose: true,
            bound: false,
            middle: Vec3::ZERO,
        });
        self.cloths.len() - 1
    }

    /// Begins another row, if the pattern can hold itself up that far.
    pub fn next_row(&mut self, cloth: usize, pattern: Pattern) -> bool {
        let on = [self.cloths[cloth].node.into(), Value::Int(pattern as i32)];
        self.apply("NextRow", &on).is_some()
    }

    /// Works the end of your yarn into the last row of a cloth.
    pub fn knit(&mut self, cloth: usize, place: Place, under: Option<usize>, now: f32) -> bool {
        let on = [self.you.into(), self.cloths[cloth].node.into()];
        let Some(done) = self.apply("Knit", &on) else {
            return false;
        };
        let n = self.number(&done);
        let popped = self.yours.pop();
        debug_assert_eq!(popped, Some(n));
        if let Some(under) = under {
            let on = [
                self.stitches[n].node.into(),
                self.stitches[under].node.into(),
            ];
            self.apply("Hang", &on);
        }
        let stitch = &mut self.stitches[n];
        stitch.owner = Owner::Cloth(cloth);
        stitch.place = place;
        stitch.born = now;
        self.ground.entry(square(place.at)).or_default().push(n);
        self.cloths[cloth].stitches.push(n);
        true
    }

    pub fn bind(&mut self, cloth: usize) {
        self.apply("Bind", &[self.cloths[cloth].node.into()]);
        self.cloths[cloth].bound = true;
    }

    /// Lets a flower grow up through the last row of a cloth, if it gets light.
    pub fn bloom(&mut self, flower: usize, cloth: usize, height: f32) -> bool {
        let on = [
            self.flowers[flower].0.into(),
            self.cloths[cloth].node.into(),
        ];
        let done = self.apply("Bloom", &on).is_some();
        if done {
            self.flowers[flower].2 = Some(height);
        }
        done
    }

    /// Takes back a stitch that the moth has eaten.
    pub fn give_back(&mut self) -> Option<usize> {
        let done = self.apply("Give", &[self.moth.into(), self.you.into()])?;
        let n = self.number(&done);
        self.eaten.pop();
        self.stitches[n].owner = Owner::You;
        self.yours.push(n);
        Some(n)
    }

    /// Brings a stitch from inside your ball to its end.
    pub fn splice(&mut self, place: usize) {
        if place + 1 == self.yours.len() {
            return;
        }
        let n = self.yours[place];
        let done = self.apply("Splice", &[self.you.into(), self.stitches[n].node.into()]);
        assert!(done.is_some(), "what you have is on one thread");
        self.yours.remove(place);
        self.yours.push(n);
    }

    pub fn loosen(&mut self) {
        while self.apply("Loosen", &[]).is_some() {}
        for cloth in &mut self.cloths {
            cloth.loose = true;
        }
    }

    /// The stitches that can be stood on within a distance, seen from above.
    pub fn near(&self, at: Vec3, far: f32) -> impl Iterator<Item = usize> + '_ {
        let (lo, hi) = (square(at - Vec3::splat(far)), square(at + Vec3::splat(far)));
        let cells = (lo.0..=hi.0).flat_map(move |x| (lo.1..=hi.1).map(move |z| (x, z)));
        let all = cells.filter_map(|cell| self.ground.get(&cell)).flatten();
        all.copied().filter(move |&n| {
            let way = self.stitches[n].place.at - at;
            way.x * way.x + way.z * way.z < far * far
        })
    }

    /// The height of the ground there, looking down from a height.
    pub fn floor(&self, at: Vec3, from: f32) -> Option<f32> {
        let under = |n: &usize| self.stitches[*n].place.at.y <= from;
        let close: Vec<Vec3> = self
            .near(at, 0.36)
            .filter(under)
            .map(|n| self.stitches[n].place.at)
            .collect();
        let top = close.iter().map(|p| p.y).max_by(f32::total_cmp)?;
        let (mut sum, mut of) = (0.0, 0.0);
        for p in close.iter().filter(|p| p.y > top - 0.3) {
            let weight = 0.4 - vec3(p.x - at.x, 0.0, p.z - at.z).length();
            sum += p.y * weight;
            of += weight;
        }
        Some(sum / of)
    }

    pub fn count(&self) -> usize {
        self.graph.exactly_nodes(self.model[0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Follows the yarn from its end.
    fn thread(world: &World, holder: NodeId) -> Vec<usize> {
        let edges = &world.graph.model().edges;
        let (winds, then) = (edges.find("Winds").unwrap(), edges.find("Then").unwrap());
        let step = |from: NodeId, class| {
            let mut out = world.graph.outgoing(from);
            let edge = out.find(|&e| world.graph.edge_class(e) == class)?;
            Some(world.graph.target(edge))
        };
        let first = step(holder, winds);
        let all = std::iter::successors(first, |&s| step(s, then));
        all.map(|s| world.numbers[&s]).collect()
    }

    #[test]
    fn yarn_is_never_made_or_lost() {
        let mut world = World::new().unwrap();
        let all = world.count();
        let tree = world
            .cloths
            .iter()
            .position(|c| c.kind == Kind::Tree)
            .unwrap();
        let size = world.cloths[tree].stitches.len();
        for _ in 0..size {
            assert!(world.pull(tree, false).is_some());
        }
        assert_eq!(world.pull(tree, false), None);
        world.splice(3);
        let mut wound = thread(&world, world.you);
        wound.reverse();
        assert_eq!(wound, world.yours);

        let edge = world.near(Vec3::new(4.0, 0.0, 0.0), 0.5).next().unwrap();
        let cloth = world.cast_on(edge, Pattern::Plain).unwrap();
        for k in 0..12 {
            assert!(world.knit(cloth, Place::default(), Some(edge), 0.0));
            assert_eq!(world.next_row(cloth, Pattern::Plain), k < 11);
        }
        assert_eq!(world.count(), all);
        assert_eq!(world.yours.len(), size - 12);
        assert_eq!(thread(&world, world.you).len(), size - 12);
        // The moth's share comes back too.
        assert!(world.pull(cloth, true).is_some());
        assert_eq!(world.eaten.len(), 1);
        assert!(world.give_back().is_some());
        assert_eq!(world.yours.len(), size - 11);
    }

    #[test]
    fn nothing_can_be_pulled_from_under_something_else() {
        let mut world = World::new().unwrap();
        let tree = world
            .cloths
            .iter()
            .position(|c| c.kind == Kind::Tree)
            .unwrap();
        for _ in 0..20 {
            world.pull(tree, false);
        }
        let end = *world.cloths[tree].stitches.last().unwrap();
        let cloth = world.cast_on(end, Pattern::Plain).unwrap();
        world.knit(cloth, Place::default(), Some(end), 0.0);
        assert_eq!(world.pull(tree, false), None);
        assert!(world.pull(cloth, false).is_some());
        assert!(world.pull(tree, false).is_some());
    }

    #[test]
    fn only_lace_lets_flowers_grow() {
        let mut world = World::new().unwrap();
        let knoll = world
            .cloths
            .iter()
            .position(|c| c.kind == Kind::Knoll)
            .unwrap();
        for _ in 0..40 {
            world.pull(knoll, false);
        }
        let edge = world.near(Vec3::new(4.0, 0.0, 0.0), 0.5).next().unwrap();
        for (pattern, grows) in [(Pattern::Plain, false), (Pattern::Lace, true)] {
            let cloth = world.cast_on(edge, pattern).unwrap();
            world.knit(cloth, Place::default(), Some(edge), 0.0);
            assert_eq!(world.bloom(0, cloth, 1.0), grows);
            while world.pull(cloth, false).is_some() {}
            assert_eq!(world.flowers[0].2, None);
        }
    }
}
