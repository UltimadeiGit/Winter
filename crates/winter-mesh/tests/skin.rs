use std::{sync::Arc, time::Instant};

use glam::Vec3;
use winter_graph::{Graph, Model, NodeId, Value, syntax};
use winter_mesh::{Skin, Work, add_mesh};
use winter_render::Mesh;

const MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/mesh.gm");

struct Land {
    graph: Graph,
    points: Vec<NodeId>,
    faces: Vec<NodeId>,
}

fn land(cells: u32) -> Land {
    let model = Model::new(&syntax::load(MODEL).unwrap().model).unwrap();
    let mut graph = Graph::new(Arc::new(model));
    let mesh = Mesh::heightfield(cells, |x, z| (x * 9.0).sin() * (z * 7.0).cos() * 0.05);
    let mover = graph.model().nodes.find("Mover").unwrap();
    let (points, faces) = add_mesh(&mut graph, &mesh, mover);
    Land {
        graph,
        points,
        faces,
    }
}

impl Land {
    fn set(&mut self, point: usize, name: &str, value: f64) {
        let mover = self.graph.model().nodes.find("Mover").unwrap();
        let slot = self.graph.model().nodes[mover].slot(name).unwrap();
        *self.graph.node_value_mut(self.points[point], slot) = Value::Double(value);
    }
}

/// Every triangle as the vertices it is drawn from, whatever their order.
fn drawn(mesh: &Mesh) -> Vec<String> {
    let mut all: Vec<String> = (mesh.indices.as_chunks::<3>().0.iter())
        .filter(|t| t[0] != t[1])
        .map(|t| {
            let corner = |i: &u32| (mesh.vertices[*i as usize], mesh.motion[*i as usize]);
            format!("{:.4?}", t.each_ref().map(corner))
        })
        .collect();
    all.sort();
    all
}

#[test]
fn moving_a_point_redoes_only_what_is_around_it() {
    let mut land = land(100);
    let mut skin = Skin::new(&land.graph, 0.0);
    assert!(skin.update(&land.graph, 0.0).is_empty());
    land.set(50 * 101 + 50, "y", 3.0);
    let patch = skin.update(&land.graph, 0.0);
    let work = Work {
        points: 1,
        normals: 7,
        faces: 0,
    };
    assert_eq!(skin.work(), work);
    assert!(patch.indices.is_empty());
}

#[test]
fn patches_lead_to_what_starting_over_gives() {
    let mut land = land(24);
    let mut skin = Skin::new(&land.graph, 0.0);
    let mut copy = skin.mesh().clone();
    let first = drawn(&copy);
    let mut undo = Vec::new();
    let mut random = 7_usize;
    let mut next = |below: usize| {
        random = random
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695);
        (random >> 33) % below
    };
    for _ in 0..60 {
        for _ in 0..next(6) {
            let point = next(land.points.len());
            land.set(point, "y", next(100) as f64 * 0.01);
        }
        for _ in 0..next(4) {
            let face = land.faces.swap_remove(next(land.faces.len()));
            land.graph.delete_node(face);
        }
        // A new face between some old points, and one point fewer.
        let model = land.graph.model().clone();
        let class = |name| model.nodes.find(name).unwrap();
        let corner = model.edges.find("Corner").unwrap();
        let face = land.graph.add_node(class("Face"));
        for at in 0..3 {
            let to = land.points[(next(100) * 3 + at) % land.points.len()];
            let edge = land.graph.add_edge(corner, face, to);
            *land.graph.edge_value_mut(edge, 0) = (at as i32).into();
        }
        land.faces.push(face);
        let gone = land.points.swap_remove(next(land.points.len()));
        land.graph.delete_node(gone);
        undo.push(copy.apply(&skin.update(&land.graph, 0.0)));
        assert_eq!(drawn(&copy), drawn(Skin::new(&land.graph, 0.0).mesh()));
    }
    for patch in undo.iter().rev() {
        copy.apply(patch);
    }
    assert_eq!(
        drawn(&copy),
        first,
        "undoing everything goes back to the start"
    );
}

#[test]
fn points_follow_their_cubic() {
    let mut land = land(4);
    for (name, value) in [
        ("ty", 1.0),
        ("vy", 0.0),
        ("wy", 0.0),
        ("lasts", 2.0),
        ("start", 1.0),
    ] {
        land.set(12, name, value);
    }
    land.set(12, "y", 0.0);
    let skin = Skin::new(&land.graph, 1.0);
    let vertex = skin.vertex(land.points[12]).unwrap() as usize;
    let from = Vec3::from(skin.mesh().vertices[vertex].position);
    let at = |time| skin.mesh().motion[vertex].at(from, time).y;
    assert_eq!([at(1.0), at(2.0), at(3.0)], [0.0, 0.5, 1.0]);
    assert!((at(1.5) - 0.15625).abs() < 1e-6);
}

#[test]
fn corners_may_be_of_a_class_of_their_own() {
    let own = "#using \"mesh.gm\";\nedge class Sharp extends Corner;";
    let mesh_gm = std::fs::read_to_string(MODEL).unwrap();
    let rules = syntax::parse(&[("own.gm", own), ("mesh.gm", &mesh_gm)]).unwrap();
    let model = Arc::new(Model::new(&rules.model).unwrap());
    let point = model.nodes.find("Point").unwrap();
    let grid = Mesh::heightfield(2, |x, z| x * 0.5 + z * z);
    let with = |corner: &str| {
        let corner = model.edges.find(corner).unwrap();
        let mut graph = Graph::new(model.clone());
        let (points, _) = add_mesh(&mut graph, &Mesh::default(), point);
        assert!(points.is_empty());
        let points: Vec<_> = (grid.vertices.iter())
            .map(|vertex| {
                let node = graph.add_node(point);
                for (name, value) in ["x", "y", "z"].into_iter().zip(vertex.position) {
                    let slot = model.nodes[point].slot(name).unwrap();
                    *graph.node_value_mut(node, slot) = Value::Double(value.into());
                }
                node
            })
            .collect();
        for corners in grid.indices.as_chunks::<3>().0 {
            let face = graph.add_node(model.nodes.find("Face").unwrap());
            for (at, &to) in corners.iter().enumerate() {
                let edge = graph.add_edge(corner, face, points[to as usize]);
                *graph.edge_value_mut(edge, 0) = (at as i32).into();
            }
        }
        let mut skin = Skin::new(&graph, 0.0);
        let slot = model.nodes[point].slot("y").unwrap();
        *graph.node_value_mut(points[4], slot) = Value::Double(2.0);
        skin.update(&graph, 0.0);
        (drawn(skin.mesh()), skin.work())
    };
    let (plain, work) = with("Corner");
    assert_eq!((plain.len(), work.normals), (8, 7));
    assert_eq!(with("Sharp"), (plain, work));
}

/// cargo test --release -p winter-mesh -- --ignored --nocapture
#[test]
#[ignore = "only measures"]
fn how_long_changes_take() {
    for cells in [50, 200, 700] {
        let mut land = land(cells);
        let start = Instant::now();
        let mut skin = Skin::new(&land.graph, 0.0);
        let whole = start.elapsed();
        let middle = land.points.len() / 2;
        let mut times: Vec<_> = (0..200)
            .map(|i| {
                land.set(middle, "y", f64::from(i));
                let start = Instant::now();
                skin.update(&land.graph, 0.0);
                start.elapsed()
            })
            .collect();
        times.sort();
        println!(
            "{} points, {} faces: whole {whole:?}, moving one point {:?}",
            land.points.len(),
            land.faces.len(),
            times[100]
        );
    }
}
