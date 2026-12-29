use std::sync::Arc;

use winter_graph::{
    Conflict, EdgeId, Graph, JobError, Losses, Model, NodeId, Program, Value, syntax,
};

const MODEL: &str = "
    abstract node class Thing { tag:int; }
    node class A extends Thing { a:string = \"a\"; }
    node class B extends Thing { b:int = 5; link:Thing; many:array<Thing>; }
    edge class E { w:int; }
    edge class F extends E;
    undirected edge class U;
    class Note { about:Thing; }
";

fn empty() -> Graph {
    let model = Model::new(&syntax::parse(&[("m.gm", MODEL)]).unwrap().model).unwrap();
    Graph::new(Arc::new(model))
}

struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % limit as u64) as usize
    }
}

/// An edge, its class, and the nodes it joins.
type PlainEdge = (EdgeId, &'static str, NodeId, NodeId);

/// The same graph kept as plain lists, to check the real one against.
#[derive(Clone, Default)]
struct Plain {
    nodes: Vec<(NodeId, &'static str, i32)>,
    edges: Vec<PlainEdge>,
}

const NODES: [&str; 2] = ["A", "B"];
const EDGES: [&str; 3] = ["E", "F", "U"];

fn change(graph: &mut Graph, plain: &mut Plain, random: &mut Random) {
    let model = graph.model().clone();
    let node_class = |name| model.nodes.find(name).unwrap();
    let edge_class = |name| model.edges.find(name).unwrap();
    let tag = model.nodes[node_class("Thing")].slot("tag").unwrap();
    let action = random.below(16);
    if action < 4 || plain.nodes.is_empty() {
        let class = NODES[random.below(2)];
        plain
            .nodes
            .push((graph.add_node(node_class(class)), class, 0));
        return;
    }
    let n = random.below(plain.nodes.len());
    let node = plain.nodes[n].0;
    match action {
        4..9 => {
            let class = EDGES[random.below(3)];
            let other = plain.nodes[random.below(plain.nodes.len())].0;
            plain.edges.push((
                graph.add_edge(edge_class(class), node, other),
                class,
                node,
                other,
            ));
        }
        9 => {
            graph.delete_node(node);
            plain.nodes.remove(n);
            plain.edges.retain(|e| e.2 != node && e.3 != node);
        }
        10 => {
            let class = NODES[random.below(2)];
            graph.retype_node(node, node_class(class));
            plain.nodes[n].1 = class;
        }
        11 | 12 => {
            let value = random.below(1000) as i32;
            *graph.node_value_mut(node, tag) = value.into();
            plain.nodes[n].2 = value;
        }
        _ if plain.edges.is_empty() => {}
        action => {
            let e = random.below(plain.edges.len());
            let edge = plain.edges[e].0;
            match action {
                13 => {
                    graph.delete_edge(edge);
                    plain.edges.remove(e);
                }
                14 => {
                    graph.set_target(edge, node);
                    plain.edges[e].3 = node;
                }
                _ => {
                    graph.set_source(edge, node);
                    plain.edges[e].2 = node;
                }
            }
        }
    }
}

fn compare(graph: &Graph, plain: &Plain) {
    let model = graph.model();
    let tag = model.nodes[model.nodes.find("Thing").unwrap()]
        .slot("tag")
        .unwrap();
    assert_eq!(
        (graph.node_count(), graph.edge_count()),
        (plain.nodes.len(), plain.edges.len())
    );
    for name in NODES {
        let mut found: Vec<_> = graph.nodes_of(model.nodes.find(name).unwrap()).collect();
        let mut wanted: Vec<_> = plain
            .nodes
            .iter()
            .filter(|n| n.1 == name)
            .map(|n| n.0)
            .collect();
        found.sort();
        wanted.sort();
        assert_eq!(found, wanted);
    }
    for &(node, _, value) in &plain.nodes {
        assert_eq!(graph.node_value(node, tag), &Value::Int(value));
        let check = |found: Vec<EdgeId>, wanted: &dyn Fn(&PlainEdge) -> bool| {
            let mut found = found;
            let mut wanted: Vec<_> = plain
                .edges
                .iter()
                .filter(|e| wanted(e))
                .map(|e| e.0)
                .collect();
            found.sort();
            wanted.sort();
            assert_eq!(found, wanted);
        };
        check(graph.outgoing(node).collect(), &|e| {
            e.1 != "U" && e.2 == node
        });
        check(graph.incoming(node).collect(), &|e| {
            e.1 != "U" && e.3 == node
        });
        check(graph.incident(node).collect(), &|e| {
            e.2 == node || e.3 == node
        });
    }
    for &(edge, class, source, target) in &plain.edges {
        assert_eq!(&*model.edges[graph.edge_class(edge)].name, class);
        assert_eq!((graph.source(edge), graph.target(edge)), (source, target));
    }
}

#[test]
fn random_changes_match_a_plain_list_and_leave_snapshots_alone() {
    for seed in 1..30 {
        let (mut graph, mut plain, mut random) = (empty(), Plain::default(), Random(seed * 7919));
        let mut kept = Vec::new();
        for step in 0..1500 {
            change(&mut graph, &mut plain, &mut random);
            if step % 300 == 0 {
                kept.push((graph.snapshot(), plain.clone()));
            }
        }
        compare(&graph, &plain);
        for (graph, plain) in &kept {
            compare(graph, plain);
        }
        // Going back and trying something else must work too.
        let (mut graph, mut plain) = kept.swap_remove(2);
        (0..300).for_each(|_| change(&mut graph, &mut plain, &mut random));
        compare(&graph, &plain);
    }
}

#[test]
fn a_job_alone_gives_the_same_graph_as_working_directly() {
    for seed in 1..30 {
        let (mut live, mut plain, mut random) = (empty(), Plain::default(), Random(seed * 104729));
        (0..800).for_each(|_| change(&mut live, &mut plain, &mut random));
        let job = live.in_background(move |graph| {
            (0..400).for_each(|_| change(graph, &mut plain, &mut random));
            plain
        });
        let (mut plain, moved) = job.merge_into(&mut live).unwrap();
        for node in &mut plain.nodes {
            node.0 = moved.node(node.0);
        }
        for edge in &mut plain.edges {
            *edge = (
                moved.edge(edge.0),
                edge.1,
                moved.node(edge.2),
                moved.node(edge.3),
            );
        }
        compare(&live, &plain);
    }
}

/// Not only the same graph: what comes next, in which order and under which ids, is the same too.
#[test]
fn a_graph_read_back_goes_on_like_the_first() {
    let program = Program::new(&syntax::parse(&[("m.gm", MODEL)]).unwrap()).unwrap();
    for seed in 1..30 {
        let mut graph = program.new_graph();
        let (mut plain, mut random) = (Plain::default(), Random(seed * 15485863));
        (0..600).for_each(|_| change(&mut graph, &mut plain, &mut random));
        let image = program.image(&graph);
        let (mut again, losses) = program.restore(&image).unwrap();
        assert_eq!(losses, Losses::default());
        compare(&again, &plain);
        assert_eq!(program.image(&again), image);
        let (mut other, mut same) = (plain.clone(), Random(random.0));
        for _ in 0..300 {
            change(&mut graph, &mut plain, &mut random);
            change(&mut again, &mut other, &mut same);
        }
        compare(&again, &plain);
        assert_eq!(program.image(&again), program.image(&graph));
    }
}

/// Two nodes of class B joined by an E, and the numbers of some slots.
struct Pair {
    graph: Graph,
    nodes: [NodeId; 2],
    edge: EdgeId,
    tag: usize,
    link: usize,
    many: usize,
}

fn pair() -> Pair {
    let mut graph = empty();
    let model = graph.model().clone();
    let b = model.nodes.find("B").unwrap();
    let nodes = [graph.add_node(b), graph.add_node(b)];
    let edge = graph.add_edge(model.edges.find("E").unwrap(), nodes[0], nodes[1]);
    let slot = |name| model.nodes[b].slot(name).unwrap();
    Pair {
        graph,
        nodes,
        edge,
        tag: slot("tag"),
        link: slot("link"),
        many: slot("many"),
    }
}

#[test]
fn says_exactly_what_changed() {
    let Pair {
        mut graph, nodes, ..
    } = pair();
    let class = graph.node_class(nodes[0]);
    let many: Vec<_> = (0..1000).map(|_| graph.add_node(class)).collect();
    let before = graph.snapshot();
    assert!(graph.changes_since(&before).nodes.is_empty());
    graph.delete_node(many[700]);
    let changed = graph.changes_since(&before);
    assert_eq!(changed.nodes, [many[700].place()]);
    // What takes its place is something else.
    let new = graph.add_node(class);
    assert_eq!(new.place(), many[700].place());
    assert_eq!(graph.changes_since(&before).nodes, [new.place()]);
}

#[test]
fn both_sides_changes_survive_a_merge() {
    let Pair {
        graph: mut live,
        nodes: [x, y],
        edge,
        tag,
        link,
        many,
    } = pair();
    let model = live.model().clone();
    let (a, e) = (
        model.nodes.find("A").unwrap(),
        model.edges.find("E").unwrap(),
    );
    let note = model.objects.find("Note").unwrap();
    let counter = live.add_global(0.into());
    let job = live.in_background(move |graph| {
        let short_lived = graph.add_node(a);
        let new = graph.add_node(a);
        graph.add_edge(e, x, new);
        graph.delete_edge(edge);
        let object = graph.add_object(note);
        *graph.object_value_mut(object, 0) = new.into();
        *graph.node_value_mut(x, link) = new.into();
        *graph.node_value_mut(x, many) = Value::Array(Arc::new(vec![
            y.into(),
            new.into(),
            short_lived.into(),
            object.into(),
        ]));
        graph.delete_node(short_lived);
        *graph.global_mut(counter) = 9.into();
        (new, object)
    });
    // Meanwhile the live graph hands out the same numbers for other things.
    let others: Vec<_> = (0..3).map(|_| live.add_node(a)).collect();
    let bystander = live.add_edge(e, y, others[1]);
    live.add_object(note);
    *live.node_value_mut(y, tag) = 42.into();

    let ((new, object), moved) = job.merge_into(&mut live).unwrap();
    let (new, object) = (moved.node(new), moved.object(object));
    assert!(!others.contains(&new) && live.has_node(new));
    assert!(!live.has_edge(edge) && live.has_edge(bystander));
    assert_eq!(
        live.outgoing(x).map(|e| live.target(e)).collect::<Vec<_>>(),
        [new]
    );
    assert_eq!(live.node_value(y, tag), &Value::Int(42));
    assert_eq!(live.node_value(x, link), &new.into());
    assert_eq!(live.object_value(object, 0), &new.into());
    let expected = vec![y.into(), new.into(), Value::Null, object.into()];
    assert_eq!(live.node_value(x, many), &Value::Array(Arc::new(expected)));
    assert_eq!(live.global(counter), &Value::Int(9));
}

#[test]
fn a_conflict_is_reported_and_changes_nothing() {
    type Change = fn(&mut Graph, &Pair);
    type Case<'a> = (Change, Change, &'a dyn Fn(&Pair) -> Conflict);
    let set_tag: Change = |g, p| *g.node_value_mut(p.nodes[0], p.tag) = 1.into();
    let set_other: Change = |g, p| *g.node_value_mut(p.nodes[0], p.tag) = 2.into();
    let delete: Change = |g, p| g.delete_node(p.nodes[0]);
    let delete_edge: Change = |g, p| g.delete_edge(p.edge);
    let attach: Change = |g, p| {
        let class = g.edge_class(p.edge);
        g.add_edge(class, p.nodes[0], p.nodes[1]);
    };
    let turn: Change = |g, p| g.set_target(p.edge, p.nodes[0]);
    let node = |p: &Pair| Conflict::Node(p.nodes[0]);
    let edge = |p: &Pair| Conflict::Edge(p.edge);
    let cases: [Case; 6] = [
        (set_tag, set_other, &node),
        (set_tag, delete, &node),
        (delete, set_tag, &node),
        (delete, attach, &node),
        (attach, delete, &node),
        (turn, delete_edge, &edge),
    ];
    for (i, (in_job, in_live, expected)) in cases.into_iter().enumerate() {
        let mut pair = pair();
        let start = pair.graph.snapshot();
        let mut live = start.snapshot();
        in_live(&mut live, &pair);
        let expected = expected(&pair);
        let before = (live.node_count(), live.edge_count());
        pair.graph = start.snapshot();
        let job = start.in_background(move |graph| in_job(graph, &pair));
        match job.merge_into(&mut live) {
            Err(JobError::Conflict(found)) => assert_eq!(found, expected, "case {i}"),
            other => panic!("case {i}: {:?}", other.map(|_| ())),
        }
        assert_eq!((live.node_count(), live.edge_count()), before, "case {i}");
    }
}

#[test]
fn an_edge_moved_onto_a_node_the_job_deleted_is_a_conflict() {
    let Pair {
        graph: mut live,
        nodes: [x, _],
        edge,
        ..
    } = pair();
    let spare = live.add_node(live.node_class(x));
    let job = live.in_background(move |graph| graph.delete_node(spare));
    live.set_target(edge, spare);
    match job.merge_into(&mut live) {
        Err(JobError::Conflict(found)) => assert_eq!(found, Conflict::Node(spare)),
        _ => panic!("this should conflict"),
    }
    assert!(live.has_node(spare));
}

#[test]
fn a_job_can_move_an_edge_away_and_delete_the_node() {
    let Pair {
        graph: mut live,
        nodes: [x, y],
        edge,
        ..
    } = pair();
    let job = live.in_background(move |graph| {
        let new = graph.add_node(graph.node_class(x));
        graph.set_target(edge, new);
        graph.delete_node(y);
        new
    });
    let (new, moved) = job.merge_into(&mut live).unwrap();
    assert!(!live.has_node(y));
    assert_eq!((live.source(edge), live.target(edge)), (x, moved.node(new)));
}

#[test]
fn a_job_that_panics_leaves_the_graph_alone() {
    let Pair {
        graph: mut live,
        nodes: [x, _],
        ..
    } = pair();
    let job = live.in_background(move |graph| {
        graph.delete_node(x);
        panic!("on purpose");
    });
    let error = job.merge_into(&mut live).map(|((), _)| ()).unwrap_err();
    assert_eq!(error.to_string(), "a background job failed: on purpose");
    assert!(live.has_node(x));
}

/// Going into a graph inside is no change to it. Changing it on both sides is.
#[test]
fn only_a_changed_inner_graph_is_a_conflict() {
    type Change = fn(&mut Graph);
    let look: Change = |g| assert!(g.node_count() > 0);
    let add: Change = |g| {
        let class = g.model().nodes.find("A").unwrap();
        g.add_node(class);
    };
    let set: Change = |g| {
        let thing = g.model().nodes.find("Thing").unwrap();
        let tag = g.model().nodes[thing].slot("tag").unwrap();
        let node = g.nodes_of(thing).next().unwrap();
        *g.node_value_mut(node, tag) = 7.into();
    };
    for (in_job, in_live, conflicts, nodes) in [
        (look, look, false, 2),
        (look, add, false, 3),
        (add, look, false, 3),
        (set, look, false, 2),
        (add, add, true, 3),
        (add, set, true, 2),
    ] {
        let mut live = empty();
        let inside = live.add_graph(pair().graph);
        let deeper = live.graph_mut(inside).add_graph(pair().graph);
        let enter = move |graph: &mut Graph, change: Change| {
            let within = graph.within(inside, |g| g.within(deeper, change));
            within.flatten().expect("nothing else is at work");
        };
        let job = live.in_background(move |graph| enter(graph, in_job));
        enter(&mut live, in_live);
        match job.merge_into(&mut live) {
            Ok(_) => assert!(!conflicts),
            Err(JobError::Conflict(found)) => {
                assert!(conflicts);
                assert_eq!(found, Conflict::Graph(inside));
            }
            Err(other) => panic!("{other}"),
        }
        assert_eq!(live.graph(inside).graph(deeper).node_count(), nodes);
    }
}

#[test]
fn a_graph_read_back_goes_on_as_the_first_would() {
    let (mut graph, mut plain) = (empty(), Plain::default());
    let mut random = Random(77);
    graph.seed(5);
    for _ in 0..3000 {
        change(&mut graph, &mut plain, &mut random);
    }
    // One inside another, and values that are no numbers.
    let node = graph.add_node(graph.model().nodes.find("B").unwrap());
    let slot = |name| {
        let model = graph.model();
        model.nodes[model.nodes.find("B").unwrap()].slot(name)
    };
    let (many, link) = (slot("many").unwrap(), slot("link").unwrap());
    *graph.node_value_mut(node, many) = Value::Array(Arc::new(vec![node.into(), Value::Null]));
    *graph.node_value_mut(node, link) = node.into();
    let inner = graph.snapshot();
    graph.add_graph(inner);

    let bytes = graph.to_bytes();
    let mut again = Graph::from_bytes(graph.model().clone(), &bytes).unwrap();
    assert!(again.to_bytes() == bytes, "it is not the same");
    // Places that were free are filled in the same order, and what is found comes in the same.
    let (mut other, mut same) = (plain.clone(), Random(random.0));
    for _ in 0..3000 {
        change(&mut graph, &mut plain, &mut random);
        change(&mut again, &mut other, &mut same);
    }
    assert!(plain.nodes == other.nodes && plain.edges == other.edges);
    assert!(again.to_bytes() == graph.to_bytes(), "it went another way");
}

#[test]
fn only_whole_graphs_of_the_same_model_are_read() {
    let mut graph = empty();
    graph.add_node(graph.model().nodes.find("A").unwrap());
    let model = graph.model().clone();
    let bytes = graph.to_bytes();
    for cut in 0..bytes.len() {
        assert!(Graph::from_bytes(model.clone(), &bytes[..cut]).is_err());
    }
    for at in 0..bytes.len() {
        let mut hurt = bytes.clone();
        hurt[at] ^= 4;
        assert!(Graph::from_bytes(model.clone(), &hurt).is_err());
    }
    let other = MODEL.replace("b:int = 5", "b:int = 6");
    let other = Model::new(&syntax::parse(&[("m.gm", &other)]).unwrap().model).unwrap();
    assert!(Graph::from_bytes(Arc::new(other), &bytes).is_err());
}
