use winter_graph::{Graph, Image, ImageError, Kept, NodeId, Program, Value, syntax};

const BEFORE: &str = "
    enum Mood { CALM, CROSS, GONE }
    node class Room { inside:graph; }
    node class Beast {
        name:string = \"cat\"; legs:int = 4; speed:double = 1.5; mood:Mood = Mood::CALM;
        prey:Beast; seen:array<Beast>; lost:int; note:Note;
    }
    node class Plant extends Beast;
    edge class Eats { often:int = 1; }
    edge class Fears;
    class Note { text:string = \"none\"; }
";

/// Beasts lost an attribute, got two, and have others in another order. Plants and fear are gone.
const AFTER: &str = "
    enum Mood { CROSS, NEW, CALM }
    class Note { text:string = \"none\"; }
    edge class Eats { often:int = 1; }
    node class Beast {
        fur:string = \"grey\"; mood:Mood = Mood::CALM; speed:int = 2; legs:double = 3; note:Note;
        seen:array<Beast>; prey:Beast; name:string = \"cat\"; tame:boolean = true;
    }
    node class Room { inside:graph; }
";

fn program(model: &str) -> Program {
    Program::new(&syntax::parse(&[("m.gm", model)]).unwrap()).unwrap()
}

fn set(graph: &mut Graph, node: NodeId, name: &str, value: impl Into<Value>) {
    let slot = graph.model().nodes[graph.node_class(node)].slot(name);
    *graph.node_value_mut(node, slot.unwrap()) = value.into();
}

fn get<'a>(graph: &'a Graph, node: NodeId, name: &str) -> &'a Value {
    let slot = graph.model().nodes[graph.node_class(node)].slot(name);
    graph.node_value(node, slot.unwrap())
}

fn first(graph: &Graph, class: &str) -> Option<NodeId> {
    graph.nodes_of(graph.model().nodes.find(class)?).next()
}

/// Two beasts and a plant, in a room.
fn zoo() -> (Graph, [NodeId; 3]) {
    let program = program(BEFORE);
    let mut outside = program.new_graph();
    let mut graph = program.new_graph();
    let model = graph.model().clone();
    let class = |name| model.nodes.find(name).unwrap();
    let mood = model.find_enum("Mood").unwrap();
    let [a, b, plant] = ["Beast", "Beast", "Plant"].map(|c| graph.add_node(class(c)));
    for (edge, from, to) in [
        ("Fears", b, a),
        ("Eats", a, plant),
        ("Eats", a, b),
        ("Eats", b, a),
    ] {
        graph.add_edge(model.edges.find(edge).unwrap(), from, to);
    }
    set(&mut graph, a, "legs", 3);
    set(&mut graph, a, "speed", 2.6);
    set(&mut graph, a, "prey", b);
    set(&mut graph, a, "lost", 7);
    set(&mut graph, a, "mood", Value::Enum(mood, 1));
    set(&mut graph, b, "mood", Value::Enum(mood, 2));
    set(&mut graph, b, "prey", plant);
    let inside = outside.add_graph(graph);
    let room = outside.add_node(class("Room"));
    set(&mut outside, room, "inside", inside);
    (outside, [a, b, plant])
}

#[test]
fn another_version_reads_what_it_can() {
    let (outside, [a, b, plant]) = zoo();
    let image = program(BEFORE).image(&outside);
    assert!(image.has("Plant") && !image.has("Mouse"));
    let after = program(AFTER);
    let (outside, losses) = after.restore(&image).unwrap();
    let room = first(&outside, "Room").unwrap();
    let &Value::Graph(inside) = get(&outside, room, "inside") else {
        panic!("the room is empty");
    };
    let graph = outside.graph(inside);
    assert_eq!((graph.node_count(), graph.edge_count()), (2, 2));
    assert_eq!(get(graph, a, "legs"), &Value::Double(3.0));
    assert_eq!(
        get(graph, b, "legs"),
        &Value::Double(3.0),
        "the new default"
    );
    assert_eq!(get(graph, a, "speed"), &Value::Int(3));
    assert_eq!(get(graph, a, "fur"), &Value::from("grey"));
    assert_eq!(get(graph, a, "prey"), &Value::Node(b));
    assert!(!graph.has_node(plant));
    let named = |node| {
        let &Value::Enum(id, number) = get(graph, node, "mood") else {
            panic!("no mood");
        };
        let items = &graph.model().enums[usize::from(id)].items;
        items.iter().find(|i| i.1 == number).unwrap().0.clone()
    };
    assert_eq!([a, b].map(named), ["CROSS", "CALM"]);
    let classes: Vec<_> = losses.classes.into_iter().collect();
    assert_eq!(classes, [("Fears".into(), 1), ("Plant".into(), 1)]);
    assert!(losses.attributes.contains(&("Beast".into(), "lost".into())));
    assert!(losses.items.contains(&("Mood".into(), "GONE".into())));
}

#[test]
fn a_value_that_means_nothing_now_is_an_error() {
    let image = program(BEFORE).image(&zoo().0);
    let changed = AFTER.replace("speed:int = 2", "speed:string");
    let error = program(&changed).restore(&image).err().unwrap();
    assert_eq!(error.to_string(), "'speed' of Beast has another type now");
}

/// Whatever is wrong in an image, it is an error or a graph, and never a panic.
#[test]
fn no_image_makes_it_panic() {
    let program = program(BEFORE);
    let whole = program.image(&zoo().0);
    let mut state = 88172645463325252u64;
    let mut random = move |limit: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % limit.max(1) as u64) as usize
    };
    let mut failed = 0;
    for _ in 0..20_000 {
        let mut image = whole.clone();
        for _ in 0..=random(3) {
            spoil(&mut image, &mut random);
        }
        match program.restore(&image) {
            Ok((mut graph, _)) => {
                let _ = program.image(&graph);
                let inside = first(&graph, "Room");
                inside.into_iter().for_each(|n| graph.delete_node(n));
            }
            Err(ImageError::Damaged(_) | ImageError::Unsuitable { .. }) => failed += 1,
        }
    }
    assert!((5_000..20_000).contains(&failed), "{failed}");

    let mut deep = Image::default();
    for _ in 0..100 {
        deep = Image {
            graphs: vec![deep],
            ..Image::default()
        };
    }
    assert!(program.restore(&deep).is_err());
}

fn spoil(image: &mut Image, random: &mut impl FnMut(usize) -> usize) {
    if random(4) > 0
        && let Some(inside) = image.graphs.first_mut()
    {
        return spoil(inside, random);
    }
    let number = [0, 1, 2, 3, 7, u32::MAX][random(6)];
    let what = random(10);
    let elements = match random(2) {
        0 => &mut image.nodes,
        _ => &mut image.edges,
    };
    let group = random(elements.groups.len());
    match what {
        0 => elements.generations.push(number),
        1 => drop(elements.generations.pop()),
        2 => elements.free.push(number),
        3 => image.around[random(2)].push(number),
        4 => drop(image.around[random(2)].pop()),
        _ => {
            let Some(group) = elements.groups.get_mut(group) else {
                return;
            };
            match what {
                5 => group.places.push(number),
                6 => group.start = Some(number),
                7 => group.ends.iter_mut().for_each(|e| e[0] = number),
                8 => group.class = ["Room", "Beast", "Eats", "Object", "Node"][random(5)].into(),
                _ => {
                    let Some(column) = group.columns.first_mut() else {
                        return;
                    };
                    match random(4) {
                        0 => column.of.push(number),
                        1 => column.of[0] = number,
                        2 => column.name = "prey".into(),
                        _ => {
                            column.is[0] = match random(4) {
                                0 => Kept::Node(u64::from(number) << 32 | u64::from(number)),
                                1 => Kept::Graph(number),
                                2 => Kept::Double(f64::NAN),
                                _ => Kept::Enum("Mood".into(), Some("?".into()), 0),
                            }
                        }
                    }
                }
            }
        }
    }
}
