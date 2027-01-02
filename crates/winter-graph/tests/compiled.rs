use std::{fs, sync::Arc};

use winter_graph::{
    Engine, Program, Value,
    compiled::{Compiled, Fit, Piece, Work},
    syntax,
};

#[allow(warnings, clippy::all)]
#[rustfmt::skip]
#[path = "fixtures/meaning.rs"]
mod meaning;
#[allow(warnings, clippy::all)]
#[rustfmt::skip]
#[path = "fixtures/sums.rs"]
mod sums;

fn fixture(name: &str) -> String {
    format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))
}

fn program(name: &str) -> Program {
    Program::new(&syntax::load(fixture(name)).unwrap()).unwrap()
}

/// If it should be another from now on, `examples/write_rust.rs` says how to make it again.
#[test]
fn writes_the_same_rust_as_before() {
    for name in ["meaning", "sums"] {
        let program = program(&format!("{name}.grg"));
        let rust = program.write_rust(program.rule_names(), "winter_graph");
        let file = fixture(&format!("{name}.rs"));
        let before = fs::read_to_string(&file).unwrap().replace('\r', "");
        assert!(
            before == rust,
            "{name}.rs is out of date: see examples/write_rust.rs"
        );
    }
}

/// Goes on for some steps, and says what there is after each: the whole graph, and what was said.
fn run(program: Program, steps: &[(&str, &[Value])]) -> Vec<(Vec<u8>, String, bool)> {
    let program = Arc::new(program);
    let (mut engine, mut graph) = (Engine::new(program.clone()), program.new_graph());
    let after = steps.iter().map(|(rule, arguments)| {
        let worked = engine.apply_all(&mut graph, rule, arguments);
        let said = format!("{} {worked:?}", engine.output);
        (graph.to_bytes(), said, worked.is_err())
    });
    after.collect()
}

fn same(name: &str, compiled: &Compiled, steps: &[(&str, &[Value])]) -> usize {
    let (ready, fit) = program(name).with_compiled(compiled);
    assert_eq!(fit.changed, [""; 0], "everything fits");
    let (twins, _) = program(name).with_compiled(compiled);
    let long = run(program(name), steps);
    for ready in [run(ready, steps), run(twins.compare_compiled(), steps)] {
        for (i, (ready, long)) in ready.iter().zip(&long).enumerate() {
            assert_eq!(ready.1, long.1, "what {} says, step {i}", steps[i].0);
            assert!(
                ready.0 == long.0,
                "the graph after {}, step {i}",
                steps[i].0
            );
        }
    }
    long.iter().filter(|(.., failed)| *failed).count()
}

#[test]
fn compiled_rules_do_the_same() {
    let steps = [
        "Basics", "Chainlet", "Counts", "Total", "Walk", "Copy", "Turn", "Retype", "Merge",
        "Clear", "Star", "Gather", "Least",
    ];
    same(
        "meaning.grg",
        &meaning::COMPILED,
        &steps.map(|rule| (rule, &[][..])),
    );
}

/// Errors too: where a rule goes wrong the interpreter is asked, which says what it always does.
#[test]
fn compiled_sums_come_to_the_same() {
    let numbers: Vec<[Value; 1]> = (1..25).map(|n| [Value::Int(n)]).collect();
    let mut steps: Vec<(&str, &[Value])> = numbers.iter().map(|n| ("Plant", &n[..])).collect();
    // Nothing is heaviest yet, and some have two buds, which is a division by zero.
    steps.extend(["Fence", "Wrong", "Divide"].map(|rule| (rule, &[][..])));
    for _ in 0..12 {
        let all = [
            "Reach", "Grow", "Prune", "Lean", "Wrong", "Divide", "Wake", "Day",
        ];
        steps.extend(all.map(|rule| (rule, &[][..])));
    }
    let failed = same("sums.grg", &sums::COMPILED, &steps);
    assert!(failed >= 2, "no rule went wrong, so that wasn't tried");
}

/// Rust that does something else is found out. This has the marks of the real one, and a wrong sum.
#[test]
fn a_rule_that_differs_is_named() {
    let wrong: fn(&mut Work) = |work| work.put_global(0, Value::Int(7));
    let pieces = sums::COMPILED
        .pieces
        .iter()
        .map(|(mark, piece)| match piece {
            Piece::Body(_) => (*mark, Piece::Body(wrong)),
            piece => (*mark, *piece),
        });
    let wrong = Compiled {
        rules: &["Grow"],
        pieces: pieces.collect::<Vec<_>>().leak(),
    };
    let (ready, _) = program("sums.grg").with_compiled(&wrong);
    let program = Arc::new(ready.compare_compiled());
    let (mut engine, mut graph) = (Engine::new(program.clone()), program.new_graph());
    engine.apply(&mut graph, "Plant", &[Value::Int(1)]).unwrap();
    let wrong = engine.apply(&mut graph, "Grow", &[]).unwrap_err();
    assert_eq!(wrong.0, "in Grow: the Rust for Grow leaves another graph");
}

/// What was compiled is only used where the rule still says the same, with all that it calls.
#[test]
fn a_changed_rule_is_interpreted() {
    let changed = |from: &str, to: &str| -> Fit {
        let read = |name| fs::read_to_string(fixture(name)).unwrap();
        let rules = read("sums.grg");
        assert!(rules.contains(from));
        let rules = rules.replace(from, to);
        let files = [("sums.grg", &*rules), ("sums.gm", &read("sums.gm"))];
        let program = Program::new(&syntax::parse(&files).unwrap()).unwrap();
        program.with_compiled(&sums::COMPILED).1
    };
    let none: [&str; 0] = [];
    assert_eq!(changed("+ 100", "+ 100").changed, none);
    // It calls itself, so it is interpreted anyway.
    assert_eq!(changed("1 + deep", "2 + deep").changed, none);
    assert_eq!(changed("p.y * 0.99", "p.y * 0.98").changed, ["Grow"]);
    // A function that two rules call.
    assert_eq!(
        changed("x * x + y * y", "x * x + y * y * y").changed,
        ["Reach"]
    );
}
