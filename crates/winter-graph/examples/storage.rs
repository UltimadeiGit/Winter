//! Times the storage on a large graph: `cargo run --release --example storage`.

use std::{hint::black_box, sync::Arc, time::Instant};

use winter_graph::{Graph, Model, NodeId, syntax};

const NODES: usize = 200_000;
const EDGES: usize = 600_000;

fn time<T>(what: &str, count: usize, work: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let result = black_box(work());
    let taken = start.elapsed();
    let each = taken.as_secs_f64() * 1e9 / count as f64;
    println!(
        "{what:<44}{:>10.3} ms{each:>10.1} ns each",
        taken.as_secs_f64() * 1e3
    );
    result
}

fn main() {
    let text = "node class N { v:int; } edge class E { w:int; }";
    let model = Model::new(&syntax::parse(&[("m.gm", text)]).unwrap().model).unwrap();
    let (n, e) = (
        model.nodes.find("N").unwrap(),
        model.edges.find("E").unwrap(),
    );
    let v = model.nodes[n].slot("v").unwrap();
    let mut graph = Graph::new(Arc::new(model));
    println!("{NODES} nodes, {EDGES} edges");

    let nodes: Vec<NodeId> = time("add nodes", NODES, || {
        (0..NODES).map(|_| graph.add_node(n)).collect()
    });
    let mut at = 1usize;
    let mut pick = || {
        at = at
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        nodes[(at >> 33) % NODES]
    };
    time("add edges between random nodes", EDGES, || {
        for _ in 0..EDGES {
            graph.add_edge(e, pick(), pick());
        }
    });
    time("follow every edge", EDGES, || {
        nodes
            .iter()
            .flat_map(|&n| graph.outgoing(n))
            .filter(|&e| graph.has_node(graph.target(e)))
            .count()
    });
    time("write an attribute on every node", NODES, || {
        for (i, &n) in nodes.iter().enumerate() {
            *graph.node_value_mut(n, v) = (i as i32).into();
        }
    });
    let old = time("snapshot", 1, || graph.snapshot());
    time("first 100 writes after a snapshot", 100, || {
        for _ in 0..100 {
            *graph.node_value_mut(pick(), v) = 1.into();
        }
    });
    time("next 100 writes", 100, || {
        for _ in 0..100 {
            *graph.node_value_mut(pick(), v) = 2.into();
        }
    });
    time("drop the snapshot", 1, || drop(old));

    for size in [100, 1_000, 10_000] {
        let around = pick();
        let job = graph.in_background(move |graph| {
            for _ in 0..size {
                let new = graph.add_node(n);
                graph.add_edge(e, around, new);
            }
        });
        while !job.is_finished() {
            std::thread::yield_now();
        }
        // The game has carried on in the meantime.
        graph.add_node(n);
        time(
            &format!("merge a job that added {size} nodes and edges"),
            size,
            || {
                job.merge_into(&mut graph).unwrap();
            },
        );
    }
    time("delete every node and its edges", NODES, || {
        nodes.iter().for_each(|&n| graph.delete_node(n))
    });
}
