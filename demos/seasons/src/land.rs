//! The ground, worked out from the graph: where each plot's edges are, now that
//! some of its seams have opened.

use std::collections::HashMap;

use glam::{Vec2, Vec3, vec2, vec3};
use winter::{
    graph::{Graph, NodeId, Value},
    render::Mesh,
};

use crate::world::{Names, noise, number};

/// How far each side draws back from a rift that is fully open.
const DRAW_BACK: f32 = 0.62;
/// Half the distance between plots.
const HALF: f32 = 1.0;

pub struct Cell {
    pub plot: NodeId,
    pub middle: Vec3,
    /// Clockwise from above, the first between east and south-east.
    pub corners: [Vec3; 6],
    pub color: Vec3,
    /// Spring to winter.
    pub seasons: [f32; 4],
    depth: f32,
}

#[derive(Default)]
pub struct Land {
    pub cells: Vec<Cell>,
    by_plot: HashMap<NodeId, usize>,
    by_place: HashMap<(i32, i32), Vec<usize>>,
}

/// What is across one of a plot's edges.
#[derive(Clone, Copy)]
struct Across {
    height: f32,
    /// From 1 where the ground is whole to 0 where it has come apart.
    joined: f32,
    inset: f32,
}

const COLORS: [Vec3; 4] = [
    vec3(0.24, 0.52, 0.20),
    vec3(0.80, 0.56, 0.16),
    vec3(0.52, 0.16, 0.07),
    vec3(0.66, 0.75, 0.88),
];

/// Mixes something seasonal. Weights are sharpened, so that every place clearly
/// has a season while the change from one to the next stays smooth.
pub fn mix(seasons: [f32; 4], of: [Vec3; 4]) -> Vec3 {
    let weights = seasons.map(|s| s * s + 1e-6);
    let total: f32 = weights.iter().sum();
    of.iter().zip(weights).map(|(c, w)| *c * (w / total)).sum()
}

impl Land {
    pub fn new(graph: &Graph, names: &Names) -> Self {
        let slot = |name| names.slot(names.plot, name);
        let read = |plot: NodeId, slot: usize| number(graph.node_value(plot, slot)) as f32;
        let (x, z, base, sink) = (slot("x"), slot("z"), slot("base"), slot("sink"));
        let (water, seasons) = (
            slot("water"),
            ["spring", "summer", "autumn", "winter"].map(slot),
        );

        let plots: Vec<NodeId> = graph.nodes_of(names.plot).collect();
        let by_plot: HashMap<_, _> = plots.iter().enumerate().map(|(i, &p)| (p, i)).collect();
        let place = |plot| vec2(read(plot, x), read(plot, z));
        let height = |plot| read(plot, base) - read(plot, sink);

        let mut across = vec![[None; 6]; plots.len()];
        let gap = names.gap;
        for (class, open) in [(names.joined, false), (names.rift, true)] {
            for edge in graph.edges_of(class) {
                let (a, b) = (graph.source(edge), graph.target(edge));
                let gap = match graph.edge_value(edge, gap) {
                    Value::Double(gap) if open => gap.max(0.0) as f32,
                    _ => 0.0,
                };
                let angle = (place(b) - place(a)).to_angle();
                let side = (angle / std::f32::consts::FRAC_PI_3).round() as i32;
                let joined = 1.0 - (gap * 5.0).min(1.0);
                for (from, to, side) in [(a, b, side), (b, a, side + 3)] {
                    across[by_plot[&from]][side.rem_euclid(6) as usize] = Some(Across {
                        height: height(to),
                        joined,
                        inset: gap * DRAW_BACK,
                    });
                }
            }
        }

        let cells: Vec<Cell> = plots
            .iter()
            .zip(&across)
            .map(|(&plot, across)| {
                let at = place(plot);
                let top = height(plot);
                let side = |k: usize| across[k % 6];
                let normal = |k: usize| Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_3);
                let corners = std::array::from_fn(|k| {
                    let (one, two) = (side(k), side(k + 1));
                    let reach = |a: Option<Across>| HALF - a.map_or(0.0, |a| a.inset);
                    // Where the two edges cross.
                    let (r, s) = (reach(one), reach(two));
                    let corner = (normal(k) * (r - s * 0.5) + normal(k + 1) * (s - r * 0.5)) / 0.75;
                    // Moved by an amount that all three plots here agree on.
                    let shared = at + (normal(k) + normal(k + 1)) * (HALF / 1.5);
                    let corner = at + corner + jitter(shared);
                    let (mut sum, mut weight) = (top, 1.0);
                    for near in [one, two].into_iter().flatten() {
                        sum += near.height * near.joined;
                        weight += near.joined;
                    }
                    vec3(corner.x, sum / weight, corner.y)
                });
                let seasons = seasons.map(|s| read(plot, s));
                let grain = noise(f64::from(at.x) * 0.9, f64::from(at.y) * 0.9) as f32;
                let wet = 1.12 - read(plot, water).clamp(0.0, 1.0) * 0.22;
                Cell {
                    plot,
                    middle: vec3(at.x, top, at.y),
                    corners,
                    color: mix(seasons, COLORS) * (0.86 + grain * 0.22) * wet,
                    seasons,
                    depth: 3.0 + 5.0 * noise(f64::from(at.x) * 0.11, f64::from(at.y) * 0.11) as f32,
                }
            })
            .collect();

        let mut by_place: HashMap<_, Vec<usize>> = HashMap::new();
        for (i, cell) in cells.iter().enumerate() {
            by_place.entry(square(cell.middle)).or_default().push(i);
        }
        Self {
            cells,
            by_plot,
            by_place,
        }
    }

    pub fn cell(&self, plot: NodeId) -> &Cell {
        &self.cells[self.by_plot[&plot]]
    }

    /// Cells whose middles may be within 2 metres or so.
    pub fn near(&self, at: Vec3) -> impl Iterator<Item = &Cell> {
        let (i, j) = square(at);
        (-1..=1)
            .flat_map(move |di| (-1..=1).map(move |dj| (i + di, j + dj)))
            .filter_map(|square| self.by_place.get(&square))
            .flatten()
            .map(|&i| &self.cells[i])
    }

    /// The plot nearest to a place, seen from above.
    pub fn nearest(&self, at: Vec3) -> Option<&Cell> {
        let distance = |cell: &Cell| (cell.middle - at).with_y(0.0).length_squared();
        self.near(at)
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
    }

    /// How high the ground is at a place, unless there is none.
    pub fn height(&self, at: Vec3) -> Option<f32> {
        let flat = |p: Vec3| vec2(p.x, p.z);
        self.near(at).find_map(|cell| {
            (0..6).find_map(|k| {
                let (a, b, c) = (cell.middle, cell.corners[k], cell.corners[(k + 1) % 6]);
                let (u, v, w) = (flat(b - a), flat(c - a), flat(at - a));
                let area = u.perp_dot(v);
                let (s, t) = (w.perp_dot(v) / area, u.perp_dot(w) / area);
                (s >= 0.0 && t >= 0.0 && s + t <= 1.0)
                    .then_some(a.y + (b.y - a.y) * s + (c.y - a.y) * t)
            })
        })
    }

    /// The ground as one mesh, of all cells or some of them.
    pub fn mesh<'a>(cells: impl IntoIterator<Item = &'a Cell>) -> Mesh {
        let mut mesh = Mesh::default();
        for cell in cells {
            let top = paint(cell.color, 0.0);
            let side = paint(cell.color * 0.55, 0.0);
            let under = paint(cell.color * 0.22, 0.0);
            let root = cell.middle.with_y(cell.middle.y - cell.depth);
            let low = cell.corners.map(|c| {
                let c = c.lerp(cell.middle, 0.45);
                c.with_y(root.y)
            });
            // A band of earth part of the way down breaks up the long drop.
            let band = cell.corners.map(|c| {
                let c = c.lerp(cell.middle, 0.1);
                c.with_y(c.y - 0.9)
            });
            for k in 0..6 {
                let next = (k + 1) % 6;
                mesh.face(&[cell.middle, cell.corners[next], cell.corners[k]], top);
                mesh.face(
                    &[cell.corners[k], cell.corners[next], band[next], band[k]],
                    side,
                );
                mesh.face(&[band[k], band[next], low[next], low[k]], under);
            }
            mesh.face(&low, under);
        }
        mesh
    }
}

/// A colour and how much it glows, as vertices keep it.
pub fn paint(color: Vec3, glow: f32) -> [u8; 4] {
    color
        .extend(glow)
        .to_array()
        .map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8)
}

fn square(at: Vec3) -> (i32, i32) {
    ((at.x / 3.0).floor() as i32, (at.z / 3.0).floor() as i32)
}

/// Moves corners about, so that the plots do not look like a grid.
fn jitter(corner: Vec2) -> Vec2 {
    // Rounded, as each plot arrives at a slightly different sum.
    let at = (corner * 8.0).round().as_dvec2() / 8.0;
    let one = |o: f64| noise(at.x * 1.31 + o, at.y * 1.31 - o) as f32 - 0.5;
    vec2(one(11.0), one(47.0)) * 0.7
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::World;

    #[test]
    fn whole_ground_has_no_holes() {
        let world = World::new(240.0).unwrap();
        let land = Land::new(&world.graph, &world.names);
        let inner = land.cells.iter().filter(|cell| {
            let (graph, names) = (&world.graph, &world.names);
            graph
                .incident(cell.plot)
                .filter(|&e| graph.edge_class(e) == names.joined)
                .count()
                == 6
        });
        let mut tried = 0;
        for cell in inner {
            for angle in 0..12 {
                let step = Vec2::from_angle(angle as f32 * 0.52);
                let at = cell.middle + vec3(step.x, 0.0, step.y) * 1.05;
                assert!(land.height(at).is_some(), "a hole at {at}");
                tried += 1;
            }
        }
        assert!(tried > 1000);
    }
}
