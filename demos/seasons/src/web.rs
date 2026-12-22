//! The graph itself, drawn where the things it stands for are.

use std::collections::HashMap;

use glam::{Mat4, Quat, Vec3, vec3};
use winter::{
    graph::{EdgeId, NodeId, TypeId, Value},
    render::Instance,
};

use crate::{
    look::{Look, MOTES, Shapes},
    world::{World, number},
};

pub const BACKGROUND: Vec3 = vec3(0.010, 0.012, 0.022);
pub const PLAYER: Vec3 = vec3(0.9, 0.9, 1.0);
/// How long something stays bright after a rule has made it, in seconds.
const FLASH: f32 = 1.2;

/// Where a node is, and which of the floating plants it moves with.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub at: Vec3,
    pub floats: Option<usize>,
}

/// An element and its class, as changing class counts as being made anew.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    Node(NodeId, TypeId),
    Edge(EdgeId, TypeId),
}

struct Dot {
    key: Key,
    place: Place,
    size: f32,
    color: Vec3,
}

struct Line {
    key: Key,
    ends: [Place; 2],
    width: f32,
    color: Vec3,
}

/// Every node and edge there is, except those of the player, who moves between
/// ticks.
pub struct Web {
    dots: Vec<Dot>,
    lines: Vec<Line>,
    pub nodes: usize,
    pub edges: usize,
}

impl Web {
    pub fn new(world: &World, look: &Look) -> Self {
        let (graph, names) = (&world.graph, &*world.names);
        let mut dots = Vec::new();
        for (&node, &place) in &look.places {
            let class = graph.node_class(node);
            let of = |name| names.of(graph, node, name) as f32;
            let (size, color) = if class == names.plot {
                (0.13, look.land.cell(node).color * 0.9)
            } else if class == names.lamp {
                (0.24, vec3(1.0, 0.85, 0.5))
            } else if class == names.seed {
                (0.12, vec3(0.95, 0.9, 0.3))
            } else if class == names.plant {
                (0.2, vec3(0.85, 0.2, 1.0))
            } else if class == names.bulb {
                (0.08 + of("swell").max(0.0) * 0.2, vec3(1.0, 0.4, 0.65))
            } else if class == names.tip {
                (0.09, vec3(0.6, 1.0, 0.4))
            } else {
                (0.07, vec3(0.1, 0.6, 0.25))
            };
            let key = Key::Node(node, class);
            dots.push(Dot {
                key,
                place,
                size,
                color,
            });
        }
        let mut lines = Vec::new();
        for class in names.edges() {
            for edge in graph.edges_of(class) {
                let ends = [graph.source(edge), graph.target(edge)].map(|n| look.places.get(&n));
                let [Some(&a), Some(&b)] = ends else { continue };
                let of = |slot| match graph.edge_value(edge, slot) {
                    value @ Value::Double(_) => number(value) as f32,
                    _ => 0.0,
                };
                let (width, color) = if class == names.joined {
                    // Turns from blue to orange as it gets closer to breaking.
                    let strain = (of(names.strain) / of(names.grain).max(0.1)).clamp(0.0, 1.0);
                    let calm = vec3(0.05, 0.12, 0.28);
                    (
                        0.018 + strain * 0.02,
                        calm.lerp(vec3(1.0, 0.5, 0.05), strain),
                    )
                } else if class == names.rift {
                    (0.025 + of(names.gap) * 0.03, vec3(0.9, 0.05, 0.05))
                } else if class == names.fold {
                    (0.03 + of(names.size) * 0.09, vec3(1.0, 0.75, 0.15))
                } else if class == names.tether {
                    (0.03, vec3(0.1, 0.8, 1.0))
                } else if class == names.rooted {
                    (0.03, vec3(0.7, 0.35, 0.1))
                } else if class == names.bears {
                    (0.03, vec3(0.1, 0.7, 0.25))
                } else if class == names.of {
                    (0.009, vec3(0.35, 0.1, 0.45))
                } else {
                    (0.03, vec3(1.0, 0.85, 0.5))
                };
                let key = Key::Edge(edge, class);
                lines.push(Line {
                    key,
                    ends: [a, b],
                    width,
                    color,
                });
            }
        }
        Self {
            dots,
            lines,
            nodes: graph.node_count(),
            edges: graph.edge_count(),
        }
    }

    fn keys(&self) -> impl Iterator<Item = Key> + '_ {
        let dots = self.dots.iter().map(|d| d.key);
        dots.chain(self.lines.iter().map(|l| l.key))
    }

    /// Adds what there is to draw. `fallen` is how far below its place each
    /// floating plant is just now.
    pub fn draw(
        &self,
        shapes: &Shapes,
        fallen: &[f32],
        news: &News,
        now: f32,
        into: &mut Vec<Instance>,
    ) {
        let at = |place: &Place| {
            let fallen = place.floats.map_or(0.0, |i| fallen[i]);
            place.at - Vec3::Y * fallen
        };
        for dot in &self.dots {
            let fresh = news.fresh(dot.key, now);
            into.push(Instance {
                color: dot.color.lerp(Vec3::ONE, fresh),
                glow: 1.0,
                shadow: false,
                ..Instance::new(
                    shapes.ball,
                    Mat4::from_translation(at(&dot.place))
                        * Mat4::from_scale(Vec3::splat(dot.size * (1.0 + fresh))),
                    MOTES,
                )
            });
        }
        for l in &self.lines {
            let fresh = news.fresh(l.key, now);
            let color = l.color.lerp(Vec3::ONE, fresh);
            let ends = [at(&l.ends[0]), at(&l.ends[1])];
            into.extend(line(shapes, ends, l.width * (1.0 + fresh * 2.0), color));
        }
    }
}

/// A straight line, unless it would have no length.
pub fn line(shapes: &Shapes, [a, b]: [Vec3; 2], width: f32, color: Vec3) -> Option<Instance> {
    let way = (b - a).try_normalize()?;
    Some(Instance {
        color,
        glow: 1.0,
        shadow: false,
        ..Instance::new(
            shapes.rod,
            Mat4::from_translation(a)
                * Mat4::from_quat(Quat::from_rotation_arc(Vec3::Y, way))
                * Mat4::from_scale(vec3(width, a.distance(b), width)),
            MOTES,
        )
    })
}

/// What rules have made lately, and when.
#[derive(Default)]
pub struct News(HashMap<Key, f32>);

impl News {
    pub fn update(&mut self, before: &Web, after: &Web, now: f32) {
        self.0.retain(|_, made| now - *made < FLASH);
        let known: std::collections::HashSet<Key> = before.keys().collect();
        let new = after.keys().filter(|key| !known.contains(key));
        self.0.extend(new.map(|key| (key, now)));
    }

    /// From 1 for something just made down to 0.
    fn fresh(&self, key: Key, now: f32) -> f32 {
        let made = self.0.get(&key);
        made.map_or(0.0, |made| (1.0 - (now - made) / FLASH).clamp(0.0, 1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_every_node_and_edge() {
        let mut world = World::new(240.0).unwrap();
        world.leave();
        // Late enough for there to be some of nearly everything.
        while world.year() < 0.62 {
            world.tick().unwrap();
        }
        let shapes = Shapes::new(&mut winter::render::Scene::default());
        let look = Look::new(&world, &shapes, true);
        let web = look.web.as_ref().unwrap();
        // All but the player's own node.
        assert_eq!(web.dots.len(), web.nodes - 1);
        assert_eq!(web.lines.len(), web.edges);
    }
}
