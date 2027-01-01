use std::sync::Arc;

use winter_graph::{Engine, Event, Graph, Program, Value, syntax};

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

const BALLS: &str = "
    node class Ball { n:int; } node class Red extends Ball;
    node class Box { a:int; b:int; c:int; inside:graph; weight:double; knows:Ball; } node class Bare;
    edge class Rope { w:int; } edge class Wire extends Rope;
";

/// Rules about balls and boxes, given as text.
fn balls(rules: &str) -> Result<Arc<Program>, String> {
    let rules = format!("#using \"balls.gm\"\n{rules}");
    let source = syntax::parse(&[("balls.grg", &rules), ("balls.gm", BALLS)]);
    let program = Program::new(&source.map_err(|e| e.to_string())?);
    program.map(Arc::new).map_err(|e| e.to_string())
}

/// What rules print when each is applied once, one after another. All must match.
fn said(rules: &str, apply: &[&str]) -> String {
    let program = balls(rules).unwrap();
    let mut engine = Engine::new(program.clone());
    let mut graph = program.new_graph();
    for rule in apply {
        let applied = engine.apply(&mut graph, rule, &[]).unwrap();
        assert!(applied.is_some(), "{rule}");
    }
    engine.output
}

/// How often a pattern is found where a red ball 1 and a ball 2 have a rope each,
/// and a box has a wire.
fn times_found(pattern: &str) -> usize {
    let program = balls(&format!(
        "rule Begin {{ modify {{
            :Red@(n=1) -:Rope-> :Bare; :Ball@(n=2) -:Rope-> :Bare; :Box -:Wire-> :Bare;
        }} }}
        test Find {{ {pattern} }}"
    ))
    .unwrap();
    let mut engine = Engine::new(program.clone());
    let mut graph = program.new_graph();
    engine.apply(&mut graph, "Begin", &[]).unwrap();
    engine.find(&mut graph, "Find", &[]).unwrap().len()
}

#[test]
fn an_edge_can_be_drawn_to_either_name_of_a_node() {
    for (pattern, times) in [
        ("a:Ball -:Rope-> :Bare; x:Red<a>;", 1),
        ("a:Ball; x:Red<a>; x -:Rope-> :Bare;", 1),
        ("a:Ball; x:Red<a>; :Bare <-:Rope- x;", 1),
        ("a:Ball; x:Red<a>; x -:Rope-> :Bare; if { a.n == 2; }", 0),
        ("a:Ball; x:Red<a>; y:Ball<x>; y -:Rope-> :Bare;", 1),
        (
            "a:Ball; x:Red<a>; c:Bare; c <-e:Rope- x; if { e.w == 0; }",
            1,
        ),
        ("a:Ball; b:Ball; x:Red<a>; x -:Rope-> :Bare;", 1),
        ("a:Ball; b:Ball; hom(a, b); x:Red<a>; x -:Rope-> :Bare;", 2),
        ("-e:Rope->; a:Box -w:Wire<e>->;", 1),
    ] {
        assert_eq!(times_found(pattern), times, "{pattern}");
    }
}

#[test]
fn an_element_can_stand_alone_in_a_negative() {
    for (pattern, times) in [
        ("a:Ball; negative { a; b:Red; }", 1),
        ("a:Ball; independent { a; b:Red; }", 1),
        ("a:Ball; negative { a; b:Ball; }", 0),
        ("-e:Rope->; negative { -e->; -:Wire->; }", 1),
        ("a:Ball; negative { negative { a; b:Red; } }", 1),
    ] {
        assert_eq!(times_found(pattern), times, "{pattern}");
    }
}

/// The old name of something that has been retyped has the old values, wherever
/// in the rewrite it is read.
#[test]
fn what_was_retyped_can_still_be_read() {
    let begin = "rule Begin { modify { :Box@(a=1, b=2, c=3) -:Rope@(w=4)-> :Bare; } }";
    for (rewrite, says) in [
        ("n:Ball<x>@(n = x.c); --- emit(n.n);", "3"),
        ("n:Bare<x>; m:Ball@(n = x.b); --- emit(m.n);", "2"),
        ("n:Bare<x>; n -r:Rope@(w = x.c)-> n; --- emit(r.w);", "3"),
        ("n:Ball<x>; m:Ball<y>@(n = x.a + x.c); --- emit(m.n);", "4"),
        ("n:Ball<x>; --- eval { n.n = x.b; } emit(n.n);", "2"),
        ("m:Ball<x, y>@(n = x.b); --- emit(m.n);", "2"),
    ] {
        let rules = format!("{begin} rule R {{ x:Box; y:Bare; modify {{ {rewrite} }} }}");
        assert_eq!(said(&rules, &["Begin", "R"]), says, "{rewrite}");
    }
    let nested = "rule R {
        x:Box;
        iterated { x -r:Rope->; modify { m:Ball@(n = x.b); eval { r.w = x.c + m.n; } --- emit(r.w, x.a); } }
        modify { n:Bare<x>; }
    }";
    assert_eq!(said(&format!("{begin} {nested}"), &["Begin", "R"]), "51");
}

/// Only these systems are asked how much stack there is.
#[cfg(any(windows, all(target_os = "linux", target_env = "gnu")))]
#[test]
fn endless_recursion_is_an_error() {
    let rules = "
        function deep(var n:int) : int { return (n <= 0 ? 0 : 1 + deep(n - 1)); }
        function endless(var n:int) : int { return (endless(n + 1)); }
        procedure around(var n:int) { exec(Around(n)); return; }
        pattern Chain(x:Ball) { optional { x -:Rope-> y:Ball; :Chain(y); } }
        rule Around(var n:int) { modify { --- eval { around(n + 1); } } }
        rule Function { modify { --- emit(endless(0)); } }
        rule Procedure { modify { --- eval { around(0); } } }
        rule Again { modify { --- exec($[Again]); } }
        rule Begin { modify { :Ball; } }
        rule Longer { x:Ball; negative { x -:Rope->; } modify { x -:Rope-> :Ball; } }
        rule Lengthen(var n:int) { modify { --- eval { for (i:int in [1:n]) { exec(Longer); } } } }
        test Follow { x:Ball; negative { :Ball -:Rope-> x; } :Chain(x); }
        rule Deep(var n:int) { modify { --- emit(deep(n)); } }";
    let program = balls(rules).unwrap();
    let mut engine = Engine::new(program.clone());
    let mut graph = program.new_graph();
    for rule in ["Function", "Procedure", "Again"] {
        let error = engine.apply(&mut graph, rule, &[]).unwrap_err();
        assert!(error.to_string().contains("too deep"), "{rule}: {error}");
    }
    // The engine is fit for use after it, and what is only deep still works.
    engine.apply(&mut graph, "Deep", &[50.into()]).unwrap();
    assert_eq!(engine.output, "50");
    engine.apply(&mut graph, "Begin", &[]).unwrap();
    engine.apply(&mut graph, "Lengthen", &[100.into()]).unwrap();
    assert!(engine.apply(&mut graph, "Follow", &[]).unwrap().is_some());
    engine
        .apply(&mut graph, "Lengthen", &[20_000.into()])
        .unwrap();
    let error = engine.apply(&mut graph, "Follow", &[]).unwrap_err();
    assert!(error.to_string().contains("too deep"), "{error}");
    // There is more room in a job.
    let job = graph.in_background(move |graph| {
        let mut engine = Engine::new(program);
        engine.apply(graph, "Deep", &[3000.into()]).unwrap();
        let error = engine.apply(graph, "Function", &[]).unwrap_err();
        assert!(error.to_string().contains("too deep"), "{error}");
        engine.output
    });
    assert_eq!(job.into_result().unwrap().1, "3000");
}

/// Within a graph, the values of what was found outside are those it has outside.
#[test]
fn elements_from_outside_can_be_read_within() {
    let rules = |sequence: &str| {
        format!(
            "rule Begin {{ modify {{
                x:Box@(a=5) -:Rope-> b:Ball@(n=6); y:Box@(a=8);
                eval {{ x.knows = b; x.inside = copy(this); y.inside = copy(this); }}
            }} }}
            rule Change {{
                x:Box -:Rope-> b:Ball; y:Box;
                modify {{ eval {{ x.a = 77; b.n = 66; y.a = 88; }} }}
            }}
            rule Say(var n:int) {{ modify {{ --- emit(n, \" \"); }} }}
            rule SayBall(b:Ball) {{ modify {{ --- emit(b.n, \" \"); }} }}
            rule First : (Ball) {{ b:Ball; modify {{ return (b); }} }}
            rule Begun {{
                x:Box -:Rope-> b:Ball; y:Box; modify {{ --- exec({sequence}); }}
            }}"
        )
    };
    for (sequence, says) in [
        ("in x.inside { Say(x.a) ;> Say(b.n) }", "77 66 "),
        (
            "in x.inside { { emit(b.n); def var n:int = y.a; emit(n); } }",
            "6688",
        ),
        (
            "in x.inside { (c:Ball) = First ;> SayBall(c) ;> Say(c.n) ;> Say(b.n) }",
            "6 6 66 ",
        ),
        ("in x.inside { (b) = First ;> Say(b.n) }", "6 "),
        (
            "for { m:match<First> in [?First]; in x.inside { Say(m.b.n) } }",
            "66 ",
        ),
        (
            "in x.inside { (c:Ball) = First ;> { c.n = 1; } ;> Say(b.n) } ;> Say(b.n)",
            "66 66 ",
        ),
        // What an attribute remembers may well be of the graph gone into.
        (
            "c:Ball ;> { c = x.knows; } ;> in x.inside { SayBall(c) ;> Say(c.n) }",
            "6 6 ",
        ),
        // Null is only a mistake once something is read from it.
        (
            "z:Ball ;> in x.inside { n:int ;> { n = z == null ? 3 : z.n } ;> Say(n) }",
            "3 ",
        ),
    ] {
        let said = said(&rules(sequence), &["Begin", "Change", "Begun"]);
        assert_eq!(said, says, "{sequence}");
    }
    for sequence in [
        "in x.inside { SayBall(b) }",
        "c:Ball ;> { c = b; } ;> in x.inside { SayBall(c) }",
        "in x.inside { { b.n = 1; } }",
        "in x.inside { (c:Ball) = First ;> { c = b; } }",
        "in x.inside { in y.inside { First } }",
    ] {
        let mistake = balls(&rules(sequence)).unwrap_err();
        assert!(mistake.contains("graph outside"), "{sequence}: {mistake}");
    }
}

/// Looking for matches must leave the graph as it was.
#[test]
fn a_search_cannot_change_the_graph() {
    for (rule, problem) in [
        ("test T { a:Ball; yield { a.n = 3; } }", "a yield can only"),
        ("test T { a:Ball; yield { rem(a); } }", "a yield can only"),
        ("test T { yield { ::g = 3; } }", "a yield can only"),
        ("test T { yield { p(); } }", "a yield can only"),
        (
            "rule T { a:Ball; optional { yield { if (true) { exec(R); } } } modify { } }",
            "a yield can only",
        ),
        (
            "test T { a:Ball; optional { modify { delete(a); } } }",
            "a test cannot",
        ),
        (
            "test T { a:Ball; alternative { A { modify { eval { a.n = 1; } } } } }",
            "a test cannot",
        ),
        (
            "test T : (Ball) { a:Ball; replace { return (a); } }",
            "a test cannot",
        ),
    ] {
        let rules = format!("var ::g:int; procedure p() {{ return; }} rule R {{ :Ball; }} {rule}");
        let mistake = balls(&rules).unwrap_err();
        assert!(mistake.contains(problem), "{rule}: {mistake}");
    }
    for rule in [
        "test T { a:Ball; def var n:int; def ref l:array<int>; yield { yield n = a.n; l.add(n); emit(n); } }",
        "test T : (Ball) { a:Ball; optional { modify { } } modify { return (a); } }",
    ] {
        balls(rule).unwrap();
    }
}

/// A rule that asks for nothing is found once, however it is looked for.
#[test]
fn an_empty_pattern_is_one_match() {
    let program = balls(
        "test Empty { }
        rule Add { modify { :Ball; } }
        rule Each { modify { --- exec(for { m:match<Empty> in [?Empty]; Add }); } }",
    )
    .unwrap();
    let mut engine = Engine::new(program.clone());
    let mut graph = program.new_graph();
    assert_eq!(engine.find(&mut graph, "Empty", &[]).unwrap().len(), 1);
    engine.apply(&mut graph, "Each", &[]).unwrap();
    assert_eq!(graph.node_count(), 1);
}

#[test]
fn arithmetic_with_the_wrong_kind_of_value_says_so() {
    let rules = "rule Begin { modify { :Box; } }
        rule Weigh { b:Box; modify { eval { b.weight = b.weight * 2.0; } } }";
    let program = balls(rules).unwrap();
    let mut engine = Engine::new(program.clone());
    let mut graph = program.new_graph();
    engine.apply(&mut graph, "Begin", &[]).unwrap();
    let class = program.model().nodes.find("Box").unwrap();
    let weight = program.model().nodes[class].slot("weight").unwrap();
    let node = graph.nodes_of(class).next().unwrap();
    *graph.node_value_mut(node, weight) = 1.into();
    let error = engine.apply(&mut graph, "Weigh", &[]).unwrap_err();
    assert!(error.to_string().contains("Int(1)"), "{error}");
}

/// Applying a rule to one match can retype what another was found with.
#[test]
fn an_attribute_lost_to_an_earlier_match_is_an_error() {
    for use_it in ["b.c = 2;", "a.c = b.c;"] {
        let rules = format!(
            "rule Begin {{ modify {{ :Box; :Box; }} }}
            rule Bare {{ a:Box; b:Box; modify {{ :Bare<a>; --- eval {{ {use_it} }} }} }}"
        );
        let program = balls(&rules).unwrap();
        let mut engine = Engine::new(program.clone());
        let mut graph = program.new_graph();
        engine.apply(&mut graph, "Begin", &[]).unwrap();
        let error = engine.apply_all(&mut graph, "Bare", &[]).unwrap_err();
        assert!(error.to_string().contains("another class"), "{error}");
    }
}

/// A trace changes nothing, and says what happened step by step.
#[test]
fn a_trace_tells_the_steps_and_changes_nothing() {
    let model = "node class Dot { n:int; } node class Box { inside:graph; } edge class Next;";
    let rules = "#using \"trace.gm\"
        rule Stage(var name:string) { modify { } }
        rule Seed { modify { :Dot; :Dot; :Dot; } }
        rule Spawn { d:Dot; modify { d -:Next-> :Dot@(n = random(100)); } }
        rule Grow { d:Dot; modify { eval { d.n = d.n + 1; } } }
        rule Cull { d:Dot; if { d.n > 20; } replace { } }
        rule Never { d:Dot; if { d.n < 0; } modify { } }
        rule Make { modify { :Box; } }
        rule Pack { b:Box; modify { eval { b.inside = copy(this); } } }
        rule Into { b:Box; modify { --- exec(in b.inside { Stage(\"inner\") ;> [Grow] }); } }
        rule Main { modify { --- exec(Stage(\"seed\") ;> Seed ;> $2[Spawn] ;> Stage(\"grow\")
            ;> [Grow] ;> [Cull] ;> Never ;> Make ;> Pack ;> Into); } }";
    let source = syntax::parse(&[("trace.grg", rules), ("trace.gm", model)]).unwrap();
    let program = Arc::new(Program::new(&source).unwrap());
    let run = |tracing: bool| {
        let mut engine = Engine::new(program.clone());
        let mut graph = program.new_graph();
        graph.seed(7);
        engine.trace(tracing);
        let steps = Arc::new(std::sync::Mutex::new(0));
        let seen = steps.clone();
        engine.on_step(tracing.then(|| -> winter_graph::OnStep {
            Box::new(move |_, _: &Graph| *seen.lock().unwrap() += 1)
        }));
        engine.apply(&mut graph, "Main", &[]).unwrap();
        (
            engine.take_trace(),
            describe(&program, &graph),
            *steps.lock().unwrap(),
        )
    };
    let (none, plain, _) = run(false);
    let (trace, traced, called) = run(true);
    assert!(none.is_empty());
    assert_eq!(plain, traced);

    let mut said = Vec::new();
    for (at, event) in trace.iter().enumerate() {
        said.push(match event {
            Event::Step {
                rule,
                arguments,
                how,
                count,
                inside,
                events,
            } => {
                assert!(events.end == at && events.start <= at);
                let arguments: Vec<String> = arguments.iter().map(|a| format!("{a:?}")).collect();
                format!(
                    "step {rule}({}) {how:?} {count} in {} after {}",
                    arguments.join(","),
                    inside.len(),
                    events.len()
                )
            }
            Event::Fired(firing) => format!("fired {} in {}", firing.rule, firing.inside.len()),
            Event::Entered(_) => "entered".into(),
            Event::Left => "left".into(),
        });
    }
    let steps = trace.iter().filter(|e| matches!(e, Event::Step { .. }));
    assert_eq!(called, steps.count());
    // Main's own firing comes first: the rest is its `exec`, done after it.
    // Cull deletes one dot; Never and nothing else leave a step without firings.
    let expected = r#"
        fired Main in 0
        fired Stage in 0
        step Stage(String("seed")) First 1 in 0 after 1
        fired Seed in 0
        step Seed() First 1 in 0 after 1
        fired Spawn in 0
        fired Spawn in 0
        step Spawn() Random(2) 2 in 0 after 2
        fired Stage in 0
        step Stage(String("grow")) First 1 in 0 after 1
        fired Grow in 0
        fired Grow in 0
        fired Grow in 0
        fired Grow in 0
        fired Grow in 0
        step Grow() All 5 in 0 after 5
        fired Cull in 0
        step Cull() All 1 in 0 after 1
        step Never() First 0 in 0 after 0
        fired Make in 0
        step Make() First 1 in 0 after 1
        fired Pack in 0
        step Pack() First 1 in 0 after 1
        fired Into in 0
        entered
        fired Stage in 1
        step Stage(String("inner")) First 1 in 1 after 1
        fired Grow in 1
        fired Grow in 1
        fired Grow in 1
        fired Grow in 1
        step Grow() All 4 in 1 after 4
        left
        step Into() First 1 in 0 after 10
        step Main() First 1 in 0 after 34
    "#;
    let expected: Vec<&str> = expected
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    assert_eq!(said, expected);
}

/// Every node and edge with its class and attributes, graphs inside included.
fn describe(program: &Program, graph: &Graph) -> Vec<String> {
    let nodes = &program.model().nodes;
    let mut all = Vec::new();
    for (class, name) in [
        (nodes.find("Dot").unwrap(), "n"),
        (nodes.find("Box").unwrap(), "inside"),
    ] {
        let slot = nodes[class].slot(name).unwrap();
        for node in graph.nodes_of(class) {
            let value = graph.node_value(node, slot);
            all.push(format!("{node:?} {value:?}"));
            if let Value::Graph(inner) = value {
                all.extend(
                    describe(program, graph.graph(*inner))
                        .iter()
                        .map(|d| format!("  {d}")),
                );
            }
        }
    }
    let next = program.model().edges.find("Next").unwrap();
    for edge in graph.edges_of(next) {
        all.push(format!(
            "{edge:?} {:?}->{:?}",
            graph.source(edge),
            graph.target(edge)
        ));
    }
    all
}

/// To the last bit, whatever the system's own sines and powers are.
#[test]
fn sums_come_out_the_same_everywhere() {
    let program = balls(
        "rule Begin { modify { :Box; } }
        rule Stir(var x:double) { b:Box; modify { eval { b.weight = b.weight * 0.7
            + Math::sin(x) + Math::cos(x) + Math::tan(x) + Math::arctan(x)
            + Math::log(x + 20.0) + Math::pow(x * x, 0.3 + x * 0.05); } } }",
    )
    .unwrap();
    let mut engine = Engine::new(program.clone());
    let mut graph = program.new_graph();
    engine.apply(&mut graph, "Begin", &[]).unwrap();
    for i in 0..1000 {
        let x = f64::from(i) * 0.0317 - 15.0;
        engine.apply(&mut graph, "Stir", &[x.into()]).unwrap();
    }
    let class = program.model().nodes.find("Box").unwrap();
    let node = graph.nodes_of(class).next().unwrap();
    let weight = program.model().nodes[class].slot("weight").unwrap();
    let &Value::Double(weight) = graph.node_value(node, weight) else {
        panic!("it is a number");
    };
    assert_eq!(weight.to_bits(), 0x409e_00b8_9ac0_a923, "{weight}");
}

/// A pattern in which this is a condition is searched the long way, as each number drawn
/// has to be. It never keeps anything from matching.
const LONG: &str = "if { random() < 2.0; }";

/// Rules that find something rare without trying everything find the same, in the same
/// order, and carry on from the same place.
#[test]
fn what_is_rare_is_found_in_the_usual_order() {
    let rules = |more: &str| {
        let mut rules = String::from(
            "rule Begin { modify { --- eval { for (i:int in [1:120]) { exec(Pair(i)); } } } }
            rule Pair(var i:int) { modify { :Ball@(n=i) -:Rope@(w=i)-> :Bare; } }
            rule Box(var i:int) {
                a:Ball -:Rope-> b:Bare; if { a.n == i; }
                modify { b -:Wire-> :Box@(a=i); a <-:Wire- :Box@(a=1000+i); }
            }
            rule Drop(var i:int) { a:Ball; if { a.n == i; } modify { delete(a); } }",
        );
        for (i, pattern) in RARE.iter().enumerate() {
            rules +=
                &format!("rule R{i} {{ {pattern} {more} modify {{ --- emit(a.n, \" \"); }} }}");
        }
        balls(&rules).unwrap()
    };
    const RARE: [&str; 7] = [
        "a:Ball -:Rope-> b:Bare; b -:Wire-> c:Box;",
        "a:Ball -:Rope-> b:Bare -:Wire-> c:Box; if { c.a > 5; }",
        "a:Ball; c:Box; a <-:Wire- c;",
        "a:Ball -r:Rope- b:Bare; b ?--? c:Box;",
        "a:Ball -:Rope-> b:Bare; c:Box -:Wire-> a; b -:Wire-> d:Box;",
        "a:Ball -:Rope-> b:Bare; negative { b -:Wire-> :Box; } negative { :Red; }",
        "a:Ball -:Rope-> b:Bare; independent { b -:Wire-> :Box; }",
    ];
    let play = |program: Arc<Program>| {
        let mut engine = Engine::new(program.clone());
        let mut graph = program.new_graph();
        let n = program.model().nodes[program.model().nodes.find("Ball").unwrap()].slot("n");
        engine.apply(&mut graph, "Begin", &[]).unwrap();
        for step in 0..60 {
            // Nothing is rare at first, as there is nothing of it at all.
            for i in 0..RARE.len() {
                engine.apply(&mut graph, &format!("R{i}"), &[]).unwrap();
                let found = engine.find(&mut graph, &format!("R{i}"), &[]).unwrap();
                for m in found.iter().take(9) {
                    let &Value::Node(a) = m.get("a") else {
                        panic!("it is a node");
                    };
                    engine.output += &format!("{:?},", graph.node_value(a, n.unwrap()));
                }
            }
            engine.output += "\n";
            let (some, other) = (1 + step * 37 % 120, 1 + step * 53 % 120);
            engine.apply(&mut graph, "Box", &[some.into()]).unwrap();
            engine.apply(&mut graph, "Drop", &[other.into()]).unwrap();
            engine.apply(&mut graph, "Pair", &[other.into()]).unwrap();
        }
        engine.output
    };
    let (quick, long) = (play(rules("")), play(rules(LONG)));
    for (i, (quick, long)) in quick.lines().zip(long.lines()).enumerate() {
        assert_eq!(quick, long, "step {i}");
    }
    assert_eq!(quick.len(), long.len());
}

/// Leaving out what cannot matter leaves out no random number.
#[test]
fn a_shorter_search_draws_as_many_random_numbers() {
    let rules = "rule Begin { modify { :Box; } }
        function first(var a:double, var b:double) : double { return (a); }
        rule Nothing { modify { } }
        rule Draw { modify { --- eval { def var x:double = random(); } } }
        test Missing { r:Red; if { random() < 0.5; } }
        test Absent { b:Box; negative { :Red; if { random() < 0.5; } } }
        test Unused { b:Box; if { first(b.weight, random()) < 5.0; } }
        rule Say { modify { --- emit(random()); } }";
    let program = balls(rules).unwrap();
    let next = |rule: &str| {
        let mut engine = Engine::new(program.clone());
        let mut graph = program.new_graph();
        graph.seed(7);
        engine.apply(&mut graph, "Begin", &[]).unwrap();
        engine.apply(&mut graph, rule, &[]).unwrap();
        engine.apply(&mut graph, "Say", &[]).unwrap();
        engine.output
    };
    assert_ne!(next("Nothing"), next("Draw"));
    for rule in ["Missing", "Absent", "Unused"] {
        assert_eq!(next(rule), next("Draw"), "{rule}");
    }
}

/// Conditions that can be worked out over plain numbers come out as they do otherwise.
#[test]
fn a_quick_condition_means_the_same() {
    let conditions = [
        "b.weight * 2.0 > 1.0",
        "b.weight == b.weight",
        "b.weight != 0.0",
        "b.a == 3",
        "b.a != b.b && b.a < b.c",
        "!(b.a <= b.b) || b.weight >= 0.5",
        "b.a / 2.0 < b.weight - b.c",
        "Math::min(b.weight, 1.0) == Math::max(b.weight, 1.0)",
        "Math::abs(b.weight) < Math::sqrt(b.weight * b.weight + 1.0)",
        "(b.a > 0 ? b.weight : -b.weight) > (b.b > 0 ? 0.0 : 1.0)",
        "(b.a > 0 ? b.weight > 0.0 : b.c > 0)",
        "b.weight % 2.0 > 0.5",
        "1.0 / (b.weight * 0.0) > 1.0 / (b.weight * -0.0)",
        "b.weight / 0.0 > b.weight / -0.0",
        "near(b.weight, b.a, 2.5)",
        "near(b.a, b.weight, half(half(b.c))) && !near(b.weight, b.weight, 0.0)",
        "half(b.b > 0 ? half(b.weight) : 3.0) < half(b.weight)",
        "(b.a > 0 && b.b > 0) == (b.c > 0)",
        "b.knows == null",
    ];
    let mut rules = String::from(
        "function half(var x:double) : double { return (x * 0.5); }
        function near(var x:double, var y:double, var far:double) : boolean {
            return ((x - y) * (x - y) < far * far);
        }
        rule Add(var a:int, var b:int, var c:int, var w:double) {
            modify { :Box@(a=a, b=b, c=c, weight=w); }
        }",
    );
    for (i, condition) in conditions.iter().enumerate() {
        rules += &format!("test Quick{i} {{ b:Box; if {{ {condition}; }} }}");
        // Not split, as it would be at `&&`.
        rules += &format!("test Long{i} {{ b:Box; if {{ ({condition}) || random() > 2.0; }} }}");
    }
    let program = balls(&rules).unwrap();
    let mut engine = Engine::new(program.clone());
    let mut graph = program.new_graph();
    let weights = [0.0, -0.0, 0.5, 1.0, -3.25, 1e300, f64::INFINITY, f64::NAN];
    for i in 0..27 {
        for w in weights {
            let [a, b, c] = [i % 3, i / 3 % 3, i / 9].map(|i| Value::Int(i * 3 - 3));
            engine
                .apply(&mut graph, "Add", &[a, b, c, w.into()])
                .unwrap();
        }
    }
    for (i, condition) in conditions.iter().enumerate() {
        let mut found = |rule: String| -> Vec<Value> {
            let all = engine.find(&mut graph, &rule, &[]).unwrap();
            all.iter().map(|m| m.get("b").clone()).collect()
        };
        assert_eq!(
            found(format!("Quick{i}")),
            found(format!("Long{i}")),
            "{condition}"
        );
    }
}

#[test]
fn a_quick_condition_reports_mistakes() {
    let rules = "rule Begin { modify { :Box; } }
        function twice(var n:double) : double { return (twice(n) + twice(n)); }
        test Weigh { b:Box; if { b.weight * 2.0 > 1.0; } }
        test Endless { b:Box; if { twice(b.weight) > 1.0; } }";
    let program = balls(rules).unwrap();
    let mut engine = Engine::new(program.clone());
    let mut graph = program.new_graph();
    engine.apply(&mut graph, "Begin", &[]).unwrap();
    let error = engine.apply(&mut graph, "Endless", &[]).unwrap_err();
    assert!(error.to_string().contains("too deep"), "{error}");
    let class = program.model().nodes.find("Box").unwrap();
    let weight = program.model().nodes[class].slot("weight").unwrap();
    let node = graph.nodes_of(class).next().unwrap();
    *graph.node_value_mut(node, weight) = 1.into();
    let error = engine.apply(&mut graph, "Weigh", &[]).unwrap_err();
    assert!(error.to_string().contains("Int(1)"), "{error}");
}
