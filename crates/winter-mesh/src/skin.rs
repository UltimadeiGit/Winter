//! Turns a graph of points and faces into triangles, and keeps them up to date.

use glam::Vec3;
use winter_graph::{EdgeId, Graph, Model, NodeId, TypeId, Value};
use winter_render::{Mesh, Motion, Patch, Vertex};

/// Gaps shorter than this are sent along, as many small writes cost more.
const GAP: u32 = 16;
const NOWHERE: u32 = u32::MAX;

/// Where the model keeps what makes up a mesh.
#[derive(Clone, Debug)]
pub(crate) struct Names {
    pub point: TypeId,
    pub mover: TypeId,
    pub face: TypeId,
    pub corner: TypeId,
    pub at: [usize; 3],
    pub color: usize,
    pub glow: usize,
    pub corner_at: usize,
    to: [usize; 3],
    leaves: [usize; 3],
    arrives: [usize; 3],
    start: usize,
    lasts: usize,
}

impl Names {
    pub fn new(model: &Model) -> Self {
        let node = |name| model.nodes.find(name).expect("the model includes mesh.gm");
        let mover = node("Mover");
        let slot = |name: &str| model.nodes[mover].slot(name).expect("mesh.gm defines it");
        let corner = model.edges.find("Corner").expect("mesh.gm defines it");
        Self {
            point: node("Point"),
            mover,
            face: node("Face"),
            corner,
            at: ["x", "y", "z"].map(slot),
            color: slot("color"),
            glow: slot("glow"),
            corner_at: model.edges[corner].slot("at").expect("mesh.gm defines it"),
            to: ["tx", "ty", "tz"].map(slot),
            leaves: ["vx", "vy", "vz"].map(slot),
            arrives: ["wx", "wy", "wz"].map(slot),
            start: slot("start"),
            lasts: slot("lasts"),
        }
    }
}

/// Which vertex or triangle each node has. Nodes that go leave theirs to the
/// next that comes.
#[derive(Clone, Debug, Default)]
struct Places {
    /// By the place of the node.
    of: Vec<u32>,
    free: Vec<u32>,
    count: u32,
}

impl Places {
    fn get(&self, node: u32) -> Option<u32> {
        let place = self.of.get(node as usize).copied();
        place.filter(|&p| p != NOWHERE)
    }

    fn give(&mut self, node: u32) -> u32 {
        if let Some(place) = self.get(node) {
            return place;
        }
        let place = self.free.pop().unwrap_or(self.count);
        self.count = self.count.max(place + 1);
        if self.of.len() <= node as usize {
            self.of.resize(node as usize + 1, NOWHERE);
        }
        self.of[node as usize] = place;
        place
    }

    fn take(&mut self, node: u32) -> Option<u32> {
        let place = self.get(node)?;
        self.of[node as usize] = NOWHERE;
        self.free.push(place);
        Some(place)
    }
}

/// How much the last update had to work out again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    pub points: usize,
    pub normals: usize,
    pub faces: usize,
}

#[derive(Clone)]
pub struct Skin {
    names: Names,
    /// The graph as it was at the last update.
    seen: Graph,
    vertices: Places,
    triangles: Places,
    mesh: Mesh,
    work: Work,
}

impl Skin {
    /// Works out the whole mesh, as it is at a time.
    pub fn new(graph: &Graph, time: f32) -> Self {
        let mut skin = Self {
            names: Names::new(graph.model()),
            seen: Graph::new(graph.model().clone()),
            vertices: Places::default(),
            triangles: Places::default(),
            mesh: Mesh {
                two_sided: true,
                ..Mesh::default()
            },
            work: Work::default(),
        };
        skin.update(graph, time);
        skin
    }

    pub fn mesh(&self) -> &Mesh {
        &self.mesh
    }

    pub fn work(&self) -> Work {
        self.work
    }

    /// The vertex a point became.
    pub fn vertex(&self, point: NodeId) -> Option<u32> {
        self.vertices.get(point.place())
    }

    pub fn triangle(&self, face: NodeId) -> Option<u32> {
        self.triangles.get(face.place())
    }

    /// Catches up with the graph, and says what became different.
    ///
    /// A normal is the sum of the cross products of the faces around a point, so
    /// a point that moves alters its own and those of its neighbours. Neighbours
    /// on the move are left to their own next change, which comes soon.
    pub fn update(&mut self, graph: &Graph, time: f32) -> Patch {
        let changed = graph.changes_since(&self.seen);
        let model = graph.model().clone();
        let is = |node: Option<NodeId>, class| {
            node.is_some_and(|n| model.nodes.is_a(graph.node_class(n), class))
        };
        let (point, face) = (self.names.point, self.names.face);
        let (mut points, mut faces, mut relit) = (Vec::new(), Vec::new(), Vec::new());
        // Everything that goes makes room before anything new takes it.
        let mut dirty_triangles = Vec::new();
        for &place in &changed.nodes {
            let now = graph.node_at(place);
            if is(now, point) {
                points.push(place);
            } else {
                self.vertices.take(place);
            }
            if is(now, face) {
                faces.push(place);
            } else if let Some(triangle) = self.triangles.take(place) {
                let start = triangle as usize * 3;
                self.mesh.indices[start..start + 3].fill(0);
                dirty_triangles.push(triangle);
            }
        }
        for &place in &changed.edges {
            for version in [&self.seen, graph] {
                let Some(edge) = version.edge_at(place) else {
                    continue;
                };
                if !self.is_corner(version, edge) {
                    continue;
                }
                let (from, to) = (version.source(edge).place(), version.target(edge).place());
                if is(graph.node_at(from), face) {
                    faces.push(from);
                }
                if is(graph.node_at(to), point) {
                    relit.push(to);
                }
            }
        }
        tidy(&mut faces);
        for &place in &points {
            let vertex = self.vertices.give(place) as usize;
            if self.mesh.vertices.len() <= vertex {
                let blank = Vertex::new(Vec3::ZERO, Vec3::Y);
                self.mesh.vertices.resize(vertex + 1, blank);
                self.mesh.motion.resize(vertex + 1, Motion::default());
            }
            let node = graph.node_at(place).expect("checked above");
            if self.read(graph, node, vertex) {
                relit.push(place);
                relit.extend(self.still_neighbours(graph, node));
            }
        }
        for &place in &faces {
            let triangle = self.triangles.give(place);
            let start = triangle as usize * 3;
            if self.mesh.indices.len() < start + 3 {
                self.mesh.indices.resize(start + 3, 0);
            }
            let node = graph.node_at(place).expect("checked above");
            let corners = self.corners(graph, node);
            self.mesh.indices[start..start + 3].copy_from_slice(&corners);
            let edges = graph.outgoing(node);
            let to = edges.map(|edge| graph.target(edge));
            relit.extend(to.filter(|&n| is(Some(n), point)).map(NodeId::place));
            dirty_triangles.push(triangle);
        }
        tidy(&mut relit);
        for &place in &relit {
            let node = graph.node_at(place).expect("checked above");
            let vertex = self.vertices.get(place).expect("every point has one") as usize;
            let motion = self.mesh.motion[vertex];
            let (from, to) = if motion.duration > 0.0 {
                (motion.start, motion.start + motion.duration)
            } else {
                (time, time)
            };
            self.mesh.vertices[vertex].normal = self.normal(graph, node, from).into();
            if to > from {
                self.mesh.motion[vertex].normal = self.normal(graph, node, to).into();
            }
        }
        self.work = Work {
            points: points.len(),
            normals: relit.len(),
            faces: faces.len(),
        };
        self.seen = graph.snapshot();

        let mut dirty: Vec<u32> = points
            .iter()
            .chain(&relit)
            .filter_map(|&place| self.vertices.get(place))
            .collect();
        tidy(&mut dirty);
        tidy(&mut dirty_triangles);
        Patch {
            vertices: runs(&dirty, 1, &self.mesh.vertices),
            motion: runs(&dirty, 1, &self.mesh.motion),
            indices: runs(&dirty_triangles, 3, &self.mesh.indices),
        }
    }

    /// Copies a point, and says whether it is or goes elsewhere now.
    fn read(&mut self, graph: &Graph, node: NodeId, vertex: usize) -> bool {
        let names = &self.names;
        let number = |slot| match graph.node_value(node, slot) {
            Value::Double(value) => *value as f32,
            _ => 0.0,
        };
        let color = match graph.node_value(node, names.color) {
            Value::Int(color) => *color as u32,
            _ => 0,
        };
        let glow = (number(names.glow).clamp(0.0, 1.0) * 255.0) as u32;
        let old = self.mesh.vertices[vertex];
        let new = Vertex {
            color: (color << 8 | glow).to_be_bytes(),
            position: names.at.map(number),
            normal: old.normal,
        };
        let old_motion = self.mesh.motion[vertex];
        let mut motion = Motion::default();
        let moves = graph
            .model()
            .nodes
            .is_a(graph.node_class(node), names.mover);
        if moves && number(names.lasts) > 0.0 {
            motion = Motion {
                to: names.to.map(number),
                start: number(names.start),
                leaves: names.leaves.map(number),
                duration: number(names.lasts),
                arrives: names.arrives.map(number),
                normal: old_motion.normal,
                ..motion
            };
        }
        self.mesh.vertices[vertex] = new;
        self.mesh.motion[vertex] = motion;
        new.position != old.position || motion != old_motion
    }

    /// Whether an edge leads from a face to one of its corners.
    fn is_corner(&self, graph: &Graph, edge: EdgeId) -> bool {
        let edges = &graph.model().edges;
        edges.is_a(graph.edge_class(edge), self.names.corner)
    }

    fn faces_at<'a>(&'a self, graph: &'a Graph, node: NodeId) -> impl Iterator<Item = NodeId> + 'a {
        graph
            .incoming(node)
            .filter(|&edge| self.is_corner(graph, edge))
            .map(|edge| graph.source(edge))
    }

    fn still_neighbours(&self, graph: &Graph, node: NodeId) -> Vec<u32> {
        let around = self
            .faces_at(graph, node)
            .flat_map(|face| graph.outgoing(face))
            .filter(|&edge| self.is_corner(graph, edge))
            .map(|edge| graph.target(edge).place());
        around
            .filter(|&place| match self.vertices.get(place) {
                Some(v) => (self.mesh.motion.get(v as usize)).is_none_or(|m| m.duration <= 0.0),
                None => true,
            })
            .collect()
    }

    /// The vertices of a face, or the same one three times if it lacks a corner,
    /// so that nothing is drawn.
    fn corners(&self, graph: &Graph, face: NodeId) -> [u32; 3] {
        let mut corners = [NOWHERE; 3];
        for edge in graph.outgoing(face) {
            if self.is_corner(graph, edge)
                && let Value::Int(at @ 0..=2) = graph.edge_value(edge, self.names.corner_at)
                && let Some(vertex) = self.vertices.get(graph.target(edge).place())
            {
                corners[*at as usize] = vertex;
            }
        }
        if corners.contains(&NOWHERE) {
            [0; 3]
        } else {
            corners
        }
    }

    fn normal(&self, graph: &Graph, node: NodeId, time: f32) -> Vec3 {
        let place = |vertex: u32| {
            let from = Vec3::from(self.mesh.vertices[vertex as usize].position);
            self.mesh.motion[vertex as usize].at(from, time)
        };
        let faces = self.faces_at(graph, node);
        let sum: Vec3 = faces
            .filter_map(|face| self.triangles.get(face.place()))
            .map(|triangle| {
                let start = triangle as usize * 3;
                let [a, b, c] = [0, 1, 2].map(|k| place(self.mesh.indices[start + k]));
                (b - a).cross(c - a)
            })
            .sum();
        sum.normalize_or(Vec3::Y)
    }
}

fn tidy(places: &mut Vec<u32>) {
    places.sort_unstable();
    places.dedup();
}

/// The parts of a list to send, given which items changed. Each item is `wide`
/// entries.
fn runs<T: Clone>(changed: &[u32], wide: usize, all: &[T]) -> Vec<(u32, Vec<T>)> {
    changed
        .chunk_by(|a, b| b - a <= GAP)
        .map(|run| {
            let start = run[0] as usize * wide;
            let end = (run[run.len() - 1] as usize + 1) * wide;
            (start as u32, all[start..end].to_vec())
        })
        .collect()
}
