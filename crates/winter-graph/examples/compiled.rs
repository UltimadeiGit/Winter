//! How much faster rules are as Rust: `cargo run --release -p winter-graph --example compiled`

use std::{sync::Arc, time::Instant};

use winter_graph::{Engine, Program, Value, syntax};

#[allow(warnings, clippy::all)]
#[rustfmt::skip]
#[path = "../tests/fixtures/sums.rs"]
mod sums;

fn program() -> Program {
    let file = format!("{}/tests/fixtures/sums.grg", env!("CARGO_MANIFEST_DIR"));
    Program::new(&syntax::load(file).unwrap()).unwrap()
}

/// How long one use of a rule takes, in microseconds, on a garden of some days.
fn time(program: &Arc<Program>, rule: &str, size: i32) -> f64 {
    let (mut engine, mut graph) = (Engine::new(program.clone()), program.new_graph());
    for n in 1..=size {
        let n = [Value::Int(n)];
        engine.apply(&mut graph, "Plant", &n).unwrap();
    }
    for rule in ["Reach", "Grow"] {
        engine.apply_all(&mut graph, rule, &[]).unwrap();
    }
    let mut took = 0.0;
    for _ in 0..200 {
        let mut graph = graph.snapshot();
        // Whatever this writes to first has to be copied, which isn't what is asked here.
        engine.apply_all(&mut graph, "Nudge", &[]).unwrap();
        let start = Instant::now();
        engine.apply_all(&mut graph, rule, &[]).unwrap();
        took += start.elapsed().as_secs_f64();
    }
    took * 1e6 / 200.0
}

fn main() {
    let start = Instant::now();
    let (ready, fit) = program().with_compiled(&sums::COMPILED);
    println!("loaded with {} pieces in {:?}", fit.pieces, start.elapsed());
    let (ready, long) = (Arc::new(ready), Arc::new(program()));
    for (rule, what) in [
        ("Reach", "every pair of plants, a distance as the condition"),
        ("Grow", "sums for every plant"),
    ] {
        // By turns, and the best of each, so that whatever else the computer does matters less.
        let mut best = [f64::MAX; 2];
        for _ in 0..7 {
            for (best, program) in best.iter_mut().zip([&long, &ready]) {
                *best = best.min(time(program, rule, 60));
            }
        }
        let [long, ready] = best;
        let times = long / ready;
        println!(
            "{rule} ({what}): {long:.0} µs interpreted, {ready:.0} µs compiled, {times:.1} times"
        );
    }
}
