use winter_graph::{Direction, Graph, Model, Value, syntax};

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/town.grg");

fn model(text: &str) -> Result<Model, syntax::Error> {
    Model::new(&syntax::parse(&[("test.gm", text)])?.model)
}

/// The place and problem of whatever is wrong with a model.
fn mistake(text: &str) -> String {
    model(text).expect_err("this should be refused").to_string()
}

#[test]
fn reads_every_kind_of_declaration() {
    let rules = syntax::load(FIXTURE).unwrap_or_else(|e| panic!("{e}"));
    let names: Vec<&str> = rules.rules.iter().map(|r| &*r.name.text).collect();
    assert_eq!(names, ["Look", "Tidy", "Extend"]);
    assert_eq!(
        (
            rules.subpatterns.len(),
            rules.functions.len(),
            rules.procedures.len()
        ),
        (2, 1, 1)
    );
    assert_eq!(rules.globals.len(), 2);
    // Both rule files use the model, which must still only count once.
    assert_eq!(rules.model.classes.len(), 9);
}

#[test]
fn defaults_are_inherited_and_overridden() {
    let rules = syntax::load(FIXTURE).unwrap();
    let model = Model::new(&rules.model).unwrap_or_else(|e| panic!("{e}"));
    let inn = model.nodes.find("Inn").unwrap();
    let mut graph = Graph::new(model.into());
    let node = graph.add_node(inn);
    let value = |name| {
        graph
            .node_value(node, graph.model().nodes[inn].slot(name).unwrap())
            .clone()
    };
    assert_eq!(value("height"), Value::Int(2));
    assert_eq!(value("glow"), Value::Double(-0.5));
    assert_eq!(
        value("best"),
        graph.model().enum_item("Season", "WINTER").unwrap()
    );
    assert_eq!(value("name"), Value::Null);
    assert_eq!(value("neighbour"), Value::Null);
    assert_eq!(value("seasons"), Value::Array(Default::default()));
}

#[test]
fn classes_know_what_they_derive_from() {
    let model = Model::new(&syntax::load(FIXTURE).unwrap().model).unwrap();
    let node = |name| model.nodes.find(name).unwrap();
    assert!(
        model.nodes.is_a(node("Inn"), node("Place")) && model.nodes.is_a(node("Inn"), node("Lit"))
    );
    assert!(!model.nodes.is_a(node("House"), node("Lit")));
    assert_eq!(
        model.nodes.subclasses(node("Place")),
        [node("House"), node("Inn")]
    );
    let edge = |name| &model.edges[model.edges.find(name).unwrap()];
    assert_eq!(edge("Beside").direction, Direction::Undirected);
    assert!(edge("Bridge").is_const);
    // Inn has both, so they must not share a slot; its parents agree with it.
    for (class, name) in [("House", "deed"), ("Lit", "glow")] {
        assert_eq!(
            model.nodes[node(class)].slot(name),
            model.nodes[node("Inn")].slot(name)
        );
    }
    assert_ne!(
        model.nodes[node("Inn")].slot("deed"),
        model.nodes[node("Inn")].slot("glow")
    );
}

#[test]
fn model_mistakes_say_where_they_are() {
    assert_eq!(
        mistake("node class A extends B;"),
        "test.gm:1:22: 'B': there is no class with this name"
    );
    assert!(
        mistake("node class A extends B;\nnode class B extends A;").contains("derives from itself")
    );
    assert!(mistake("node class A { x:int = \"no\"; }").contains("does not suit"));
    assert!(
        mistake("node class A { x:int; }\nnode class B extends A { y = 1; }")
            .contains("test.gm:2:26")
    );
    assert!(
        mistake("node class A { x:int; } node class B { x:int; } node class C extends A, B;")
            .contains("two different")
    );
    assert!(mistake("undirected edge class A extends Edge;").contains("cannot derive"));
    assert!(mistake("node class A { x int; }").contains("expected '=', found 'int'"));
}

#[test]
fn a_test_that_changes_things_is_refused() {
    let error = syntax::parse(&[("a.grg", "test T { modify { x:Node; } }")]).unwrap_err();
    assert!(error.to_string().contains("cannot change the graph"));
}
