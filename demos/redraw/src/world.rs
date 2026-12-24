//! The world as a graph, and a plain copy of it to draw and walk on.

use std::{collections::HashMap, sync::Arc};

use glam::{Vec2, Vec3, vec2, vec3};
use winter::graph::{Engine, Graph, NodeId, Program, TypeId, Value, syntax};

const RULES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/rules/redraw.grg");
const ROW: f32 = 1.732_050_8;
const SIZE: f32 = 36.0;

pub type Failure = Box<dyn std::error::Error + Send + Sync>;

pub const ASCII: u8 = 1;
pub const PIXEL: u8 = 2;
pub const PENCIL: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Wall,
    Water,
    Tree,
    Star,
}

pub const KINDS: [(Kind, &str); 4] = [
    (Kind::Wall, "Wall"),
    (Kind::Water, "Water"),
    (Kind::Tree, "Tree"),
    (Kind::Star, "Star"),
];

#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub plot: NodeId,
    pub at: Vec3,
    pub medium: u8,
    pub thing: Option<(NodeId, Kind)>,
}

impl Cell {
    /// Where feet would rest. This is all that the media do to the world.
    pub fn floor(&self) -> f32 {
        self.at.y
            + match (self.thing, self.medium) {
                (Some((_, Kind::Wall)), PIXEL | PENCIL) => 5.2,
                (Some((_, Kind::Water)), PENCIL) => -0.15,
                (Some((_, Kind::Water)), _) => -1.6,
                _ => 0.0,
            }
    }

    pub fn drowns(&self) -> bool {
        matches!(self.thing, Some((_, Kind::Water))) && self.medium != PENCIL
    }
}

pub struct World {
    pub graph: Graph,
    pub you: NodeId,
    /// In the order of the plots, which are never made or destroyed.
    pub cells: Vec<Cell>,
    places: Arc<HashMap<(i32, i32), usize>>,
    program: Arc<Program>,
    engine: Engine,
}

/// The middles of the three regions, and the medium each begins in.
pub fn regions() -> [(Vec2, u8); 3] {
    [(-6, -10, ASCII), (-6, 10, PIXEL), (12, 0, PENCIL)]
        .map(|(r, c, medium)| (middle(r, c), medium))
}

impl World {
    pub fn new() -> Result<Self, Failure> {
        let program = Arc::new(Program::new(&syntax::load(RULES)?)?);
        let model = program.model();
        let node = |name: &str| model.nodes.find(name).expect("the rules define it");
        let edge = |name: &str| model.edges.find(name).expect("the rules define it");
        let mut graph = program.new_graph();
        graph.seed(5);
        let you = graph.add_node(node("You"));
        let (plot, beside, on) = (node("Plot"), edge("Beside"), edge("On"));
        let slot = |name: &str| model.nodes[plot].slot(name).expect("plots have it");
        let (mut cells, mut places) = (Vec::new(), HashMap::new());
        let rows = (SIZE / ROW) as i32;
        for r in -rows..=rows {
            for c in -20..=20 {
                let p = middle(r, c);
                if p.length() > SIZE - noise(p * 0.2) * 5.0 {
                    continue;
                }
                let (medium, base, kind) = premade(p);
                let node_id = graph.add_node(plot);
                for (name, value) in [("x", p.x), ("z", p.y), ("base", base)] {
                    *graph.node_value_mut(node_id, slot(name)) = f64::from(value).into();
                }
                *graph.node_value_mut(node_id, slot("medium")) = i32::from(medium).into();
                if let Some(kind) = kind {
                    let name = KINDS.iter().find(|k| k.0 == kind).expect("all are there").1;
                    let thing = graph.add_node(node(name));
                    if kind == Kind::Star {
                        let gives = model.nodes[node(name)].slot("gives").expect("stars do");
                        *graph.node_value_mut(thing, gives) = i32::from(medium).into();
                    }
                    graph.add_edge(on, thing, node_id);
                }
                places.insert((r, c), cells.len());
                cells.push(Cell {
                    plot: node_id,
                    at: vec3(p.x, base, p.y),
                    medium,
                    thing: None,
                });
            }
        }
        // Always in the same order, so that the war at the end goes the same way.
        let mut sites: Vec<_> = places.iter().map(|(at, i)| (*i, *at)).collect();
        sites.sort_unstable();
        for (i, (r, c)) in sites {
            // The others are seen from there.
            let below = c + r.rem_euclid(2);
            for near in [(r, c + 1), (r + 1, below - 1), (r + 1, below)] {
                if let Some(&j) = places.get(&near) {
                    graph.add_edge(beside, cells[i].plot, cells[j].plot);
                }
            }
        }
        let engine = Engine::new(program.clone());
        let mut world = Self {
            graph,
            you,
            cells,
            places: Arc::new(places),
            program,
            engine,
        };
        world.read();
        Ok(world)
    }

    /// A copy in which things can be tried out.
    pub fn split(&self) -> Self {
        Self {
            graph: self.graph.snapshot(),
            you: self.you,
            cells: self.cells.clone(),
            places: self.places.clone(),
            program: self.program.clone(),
            engine: Engine::new(self.program.clone()),
        }
    }

    /// Applies a rule. Says whether it did anything.
    pub fn apply(&mut self, rule: &str, on: &[Value]) -> bool {
        let done = self.engine.apply(&mut self.graph, rule, on);
        let done = done.expect("the rules are right").is_some();
        self.read();
        done
    }

    fn read(&mut self) {
        let model = self.program.model();
        let on = self.edge("On");
        let plot = model.nodes.find("Plot").expect("the rules define it");
        let medium = model.nodes[plot].slot("medium").expect("plots have it");
        let kinds = KINDS.map(|(kind, name)| (model.nodes.find(name), kind));
        for cell in &mut self.cells {
            if let Value::Int(m) = self.graph.node_value(cell.plot, medium) {
                cell.medium = *m as u8;
            }
            let mut edges = self.graph.incoming(cell.plot);
            let edge = edges.find(|&e| self.graph.edge_class(e) == on);
            cell.thing = edge.map(|e| {
                let thing = self.graph.source(e);
                let class = Some(self.graph.node_class(thing));
                let kind = kinds.iter().find(|k| k.0 == class);
                (thing, kind.expect("every thing is one of these").1)
            });
        }
    }

    fn edge(&self, name: &str) -> TypeId {
        let edges = &self.program.model().edges;
        edges.find(name).expect("the rules define it")
    }

    /// The word you carry.
    pub fn carried(&self) -> Option<&'static str> {
        let class = self.edge("Carries");
        let mut mine = self.graph.outgoing(self.you);
        let edge = mine.find(|&e| self.graph.edge_class(e) == class)?;
        let thing = self.graph.node_class(self.graph.target(edge));
        let nodes = &self.program.model().nodes;
        let kind = KINDS.iter().find(|k| nodes.find(k.1) == Some(thing));
        kind.map(|k| k.1)
    }

    /// Finds every star at once.
    pub fn find_all(&mut self) {
        let stars: Vec<_> = self.cells.iter().filter_map(|c| c.thing).collect();
        for (star, _) in stars.into_iter().filter(|t| t.1 == Kind::Star) {
            self.apply("Collect", &[self.you.into(), star.into()]);
        }
    }

    /// Which media have had their star found.
    pub fn found(&self) -> [bool; 3] {
        let class = self.edge("Has");
        let mut found = [false; 3];
        for edge in self.graph.outgoing(self.you) {
            if self.graph.edge_class(edge) == class
                && let Value::Int(m) = self.graph.node_value(self.graph.target(edge), 0)
            {
                found[*m as usize - 1] = true;
            }
        }
        found
    }

    pub fn cell(&self, at: Vec3) -> Option<usize> {
        let r = (at.z / ROW).round() as i32;
        let near = (r - 1..=r + 1).flat_map(|r| {
            let c = ((at.x - r.rem_euclid(2) as f32) / 2.0).round() as i32;
            [(r, c), (r, c - 1), (r, c + 1)]
        });
        let gap = |&(r, c): &(i32, i32)| middle(r, c).distance_squared(vec2(at.x, at.z));
        let nearest = near.min_by(|a, b| gap(a).total_cmp(&gap(b)))?;
        self.places.get(&nearest).copied()
    }
}

fn middle(r: i32, c: i32) -> Vec2 {
    vec2(c as f32 * 2.0 + r.rem_euclid(2) as f32, r as f32 * ROW)
}

/// The medium, the height and what is there, as the world begins.
fn premade(p: Vec2) -> (u8, f32, Option<Kind>) {
    let far = p.length();
    // Regions that wind around the middle a little.
    let turned = Vec2::from_angle(-far * 0.012).rotate(p);
    let of = regions();
    let near = |a: &&(Vec2, u8), b: &&(Vec2, u8)| turned.dot(a.0).total_cmp(&turned.dot(b.0));
    let medium = of.iter().max_by(near).expect("there are three").1;
    let hills = ((noise(p * 0.11) * 4.5).floor() * 0.4).min(1.2);
    let base = if far < 6.0 { 0.4 } else { hills };
    let (region, own) = of
        .iter()
        .min_by(|a, b| a.0.distance(p).total_cmp(&b.0.distance(p)))
        .expect("there are three");
    let d = region.distance(p);
    if d < 1.0 {
        let base = match *own {
            ASCII => 4.4,
            PIXEL => 0.6,
            _ => 0.8,
        };
        return (medium, base, Some(Kind::Star));
    }
    match *own {
        // A walled garden.
        PENCIL if d < 7.2 => {
            let kind = if d > 5.0 {
                Some(Kind::Wall)
            } else {
                (d > 3.5 && noise(p * 3.1) > 0.55).then_some(Kind::Tree)
            };
            return (medium, 0.8, kind);
        }
        // A high table.
        ASCII if d < 4.6 => return (medium, 4.4, None),
        // An island in a lake.
        PIXEL if d < 13.0 => {
            let kind = if d > 2.4 { Some(Kind::Water) } else { None };
            return (medium, if d > 2.4 { 0.4 } else { 0.6 }, kind);
        }
        _ => {}
    }
    let kind = if far > 9.0 && noise(p * 2.3 + 60.0) > 0.85 {
        Some(Kind::Tree)
    } else if far > 9.0 && noise(p * 1.7 + 20.0) > 0.88 {
        Some(Kind::Wall)
    } else {
        None
    };
    (medium, base, kind)
}

/// Smooth noise between 0 and 1.
pub fn noise(p: Vec2) -> f32 {
    let hash = |p: Vec2| ((p.x * 127.1 + p.y * 311.7).sin() * 4375.85).rem_euclid(1.0);
    let (i, f) = (p.floor(), p - p.floor());
    let u = f * f * (3.0 - 2.0 * f);
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let top = mix(hash(i), hash(i + Vec2::X), u.x);
    mix(top, mix(hash(i + Vec2::Y), hash(i + Vec2::ONE), u.x), u.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redrawing_twice_opens_every_way() {
        for (region, start) in regions() {
            let mut world = World::new().unwrap();
            let edge = region * (1.0 - 14.0 / region.length());
            let here = world.cell(vec3(edge.x, 0.0, edge.y)).unwrap();
            assert_eq!(world.cells[here].medium, start);
            for _ in 0..2 {
                assert!(world.apply("Cast", &[world.cells[here].plot.into()]));
                for _ in 0..10 {
                    world.apply("Tick", &[]);
                }
            }
            // Beaten twice is the third medium, which lets one through here.
            assert_eq!(world.cells[here].medium, start % 3 + 1);
        }
    }

    /// Which plots a neighbour could take over.
    fn at_war(world: &World) -> Vec<usize> {
        let beats = |a: u8, b: u8| a == (b + 1) % 3 + 1;
        let cells = &world.cells;
        let near = |a: &Cell, b: &Cell| a.at.with_y(0.0).distance(b.at.with_y(0.0)) < 2.1;
        let all = cells.iter().enumerate();
        all.filter(|(_, b)| {
            cells
                .iter()
                .any(|a| near(a, b) && beats(a.medium, b.medium))
        })
        .map(|(i, _)| i)
        .collect()
    }

    fn media(world: &World) -> Vec<u8> {
        world.cells.iter().map(|c| c.medium).collect()
    }

    #[test]
    fn in_a_war_each_pair_has_luck_of_its_own() {
        let mut world = World::new().unwrap();
        for _ in 0..12 {
            let (front, before) = (at_war(&world), media(&world));
            world.apply("Turn", &[]);
            let after = media(&world);
            let taken = front.iter().filter(|i| before[**i] != after[**i]).count();
            assert!(
                taken > 0 && taken < front.len(),
                "{taken} of {}",
                front.len()
            );
        }
    }

    #[test]
    fn a_war_goes_the_same_way_in_every_game() {
        let [one, other] = [(); 2].map(|()| {
            let mut world = World::new().unwrap();
            for _ in 0..30 {
                world.apply("Turn", &[]);
            }
            media(&world)
        });
        assert_eq!(one, other);
    }

    #[test]
    fn words_can_only_be_taken_from_text() {
        let mut world = World::new().unwrap();
        let you = world.you;
        let wall = |w: &World, m| {
            let mut all = w.cells.iter();
            let found = all.find(|c| c.medium == m && matches!(c.thing, Some((_, Kind::Wall))));
            found.unwrap().thing.unwrap().0
        };
        let (drawn, written) = (wall(&world, PENCIL), wall(&world, ASCII));
        assert!(!world.apply("Take", &[you.into(), drawn.into()]));
        assert!(world.apply("Take", &[you.into(), written.into()]));
        assert_eq!(world.carried(), Some("Wall"));
    }
}
