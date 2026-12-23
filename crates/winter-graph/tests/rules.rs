use std::sync::Arc;

use winter_graph::{Engine, Program, Value, syntax};

fn program(name: &str) -> Arc<Program> {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    Arc::new(Program::new(&syntax::load(path).unwrap()).unwrap())
}

/// Every rule must behave as it does in GrGen.
#[test]
fn means_the_same_as_in_grgen() {
    let program = program("meaning.grg");
    let mut engine = Engine::new(program.clone());
    let mut graph = program.new_graph();
    for rule in [
        "Basics", "Chainlet", "Counts", "Total", "Walk", "Copy", "Turn", "Retype", "Merge",
    ] {
        assert!(
            engine.apply(&mut graph, rule, &[]).unwrap().is_some(),
            "{rule}"
        );
    }
    engine.apply_all(&mut graph, "Clear", &[]).unwrap();
    assert_eq!((graph.node_count(), graph.edge_count()), (0, 0));
    engine.apply(&mut graph, "Star", &[]).unwrap();
    engine.apply(&mut graph, "Gather", &[]).unwrap();
    let least = engine.apply(&mut graph, "Least", &[]).unwrap();
    assert!(least.is_none(), "all the balls are gone");

    let expected = include_str!("fixtures/meaning.txt");
    let said: Vec<&str> = engine.output.lines().collect();
    assert_eq!(said, expected.lines().collect::<Vec<_>>());
}

#[test]
fn a_copy_develops_like_the_original() {
    let program = program("meaning.grg");
    let mut engine = Engine::new(program.clone());
    let mut graph = program.new_graph();
    engine.apply(&mut graph, "Chainlet", &[]).unwrap();
    let mut copy = graph.snapshot();
    let mut other = Engine::new(program);
    for (engine, graph) in [(&mut engine, &mut graph), (&mut other, &mut copy)] {
        for rule in ["Counts", "Walk", "Copy", "Turn", "Retype", "Merge"] {
            engine.apply(graph, rule, &[]).unwrap();
        }
    }
    assert_eq!(engine.output, other.output);
}

#[test]
fn records_why_things_exist() {
    let program = program("meaning.grg");
    let mut engine = Engine::new(program.clone());
    let mut graph = program.new_graph();
    engine.apply(&mut graph, "Chainlet", &[]).unwrap();
    engine.record(true);
    engine.apply(&mut graph, "Copy", &[]).unwrap();
    let history = engine.take_history();
    assert_eq!(&*history[0].rule, "Copy");
    let (matched, made) = (&history[0].matched[0], &history[0].made[0]);
    let (&Value::Node(matched), &Value::Node(made)) = (matched, made) else {
        panic!("both are nodes");
    };
    let v = program.model().nodes[graph.node_class(made)]
        .slot("v")
        .unwrap();
    assert_eq!(graph.node_value(matched, v), &Value::Int(1));
    assert_eq!(graph.node_value(made, v), &Value::Int(51));
}

/// What a record says was matched is all that was, and nothing that was only
/// looked at.
#[test]
fn records_nested_matches_and_no_leftovers() {
    let program = program("meaning.grg");
    let mut engine = Engine::new(program.clone());
    let mut graph = program.new_graph();
    engine.record(true);
    let mut matched = |graph: &mut _, rule: &str| {
        engine.take_history();
        engine.apply_all(graph, rule, &[]).unwrap();
        let history = engine.take_history();
        let counts = history.iter().map(|firing| firing.matched.len());
        counts.collect::<Vec<_>>()
    };
    let mut again = program.new_graph();
    matched(&mut graph, "Chainlet");
    // Three things are not at the start of a chain. One that is was tried as well.
    assert_eq!(matched(&mut graph, "CountNot"), [1; 3]);
    // The parts of a chain of three, found by a pattern that uses itself.
    assert_eq!(matched(&mut graph, "Total"), [7]);
    matched(&mut again, "Star");
    // The middle, three balls and one box, and a rope to each.
    assert_eq!(matched(&mut again, "Gather"), [9]);
}

#[test]
fn mistakes_are_reported_and_not_fatal() {
    let program = program("meaning.grg");
    let mut engine = Engine::new(program.clone());
    let mut graph = program.new_graph();
    assert!(engine.apply(&mut graph, "Nonsense", &[]).is_err());
    assert!(engine.apply(&mut graph, "Say", &[]).is_err());
    assert!(engine.apply(&mut graph, "Zero", &[]).is_ok());
}

/// Graphs inside graphs, against GrGen's own output.
#[test]
fn nested_graphs_mean_the_same_as_in_grgen() {
    let program = program("nested.grg");
    let mut engine = Engine::new(program.clone());
    let mut graph = program.new_graph();
    for (rule, all) in [
        ("Begin", false),
        ("Unset", false),
        ("Fill", false),
        ("InFirst", false),
        ("Report", true),
        ("ReportAll", true),
        ("InVariable", false),
        ("ReportAll", true),
        ("Deeper", false),
        ("Failing", false),
        ("Total", false),
    ] {
        engine.output += &format!("== {rule}\n");
        let matched = if all {
            engine.apply_all(&mut graph, rule, &[]).unwrap() > 0
        } else {
            engine.apply(&mut graph, rule, &[]).unwrap().is_some()
        };
        assert!(matched, "{rule}");
    }
    let expected = include_str!("fixtures/nested.txt").replace('\r', "");
    assert_eq!(engine.output, expected);
}

/// However many rules follow one another, they take no more of the stack than two do.
#[test]
fn long_sequences_fit_on_the_stack() {
    let steps = vec!["[More]"; 3000].join(" ;> ");
    let rules = format!(
        "#using \"long.gm\"
        rule Begin {{ modify {{ :Ball; }} }}
        rule More {{ b:Ball; modify {{ eval {{ b.n = b.n + 1; }} }} }}
        rule Never {{ b:Ball; if {{ b.n < 0; }} }}
        rule All {{ modify {{ --- exec({steps} ;> Never && More); }} }}"
    );
    let model = "node class Ball { n:int; }";
    let source = syntax::parse(&[("long.grg", &rules), ("long.gm", model)]).unwrap();
    let program = Arc::new(Program::new(&source).unwrap());
    let mut engine = Engine::new(program.clone());
    let mut graph = program.new_graph();
    for rule in ["Begin", "All"] {
        engine.apply(&mut graph, rule, &[]).unwrap().unwrap();
    }
    let class = program.model().nodes.find("Ball").unwrap();
    let n = program.model().nodes[class].slot("n").unwrap();
    let ball = graph.nodes_of(class).next().unwrap();
    assert_eq!(graph.node_value(ball, n), &Value::Int(3000));
}
