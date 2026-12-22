//! Meshes as graphs, so that rules can build and change them.
//!
//! [`add_mesh`] turns a mesh into points and faces in a graph. A [`Skin`] turns
//! them back into triangles, and afterwards redoes only what a rule has touched.
//! The maths is explained in `docs/meshes.md`.

mod skin;

use winter_graph::{Graph, NodeId, TypeId};
use winter_render::Mesh;

pub use skin::{Skin, Work};

/// Adds a mesh to a graph, with points of the given class. Vertices become
/// points one for one, so those that a mesh keeps apart stay apart. Returns the
/// points and the faces.
pub fn add_mesh(graph: &mut Graph, mesh: &Mesh, point: TypeId) -> (Vec<NodeId>, Vec<NodeId>) {
    let model = graph.model().clone();
    let names = skin::Names::new(&model);
    let points: Vec<NodeId> = mesh
        .vertices
        .iter()
        .map(|vertex| {
            let node = graph.add_node(point);
            for (slot, value) in names.at.into_iter().zip(vertex.position) {
                *graph.node_value_mut(node, slot) = f64::from(value).into();
            }
            let [r, g, b, glow] = vertex.color.map(i32::from);
            *graph.node_value_mut(node, names.color) = (r << 16 | g << 8 | b).into();
            *graph.node_value_mut(node, names.glow) = (f64::from(glow) / 255.0).into();
            node
        })
        .collect();
    let faces = mesh.indices.as_chunks::<3>().0.iter().map(|corners| {
        let face = graph.add_node(names.face);
        for (at, &point) in corners.iter().enumerate() {
            let corner = graph.add_edge(names.corner, face, points[point as usize]);
            *graph.edge_value_mut(corner, names.corner_at) = (at as i32).into();
        }
        face
    });
    let faces = faces.collect();
    (points, faces)
}
