//! Lets RED's graph stepper drive redraw's world: the real graph, built by the
//! game's own `World::new`, rewritten by the game's own rules.
//!
//! Reads one command per line and answers each with one line of JSON:
//!   state                  every node and edge, with attributes
//!   find RULE NAME...      every match of RULE, by the names given
//!   apply RULE ARG...      apply RULE once (nodes are given by place)
//!   all RULE ARG...        apply RULE to every match found before any change
//!   undo                   go back to before the last apply
//!   history                the rules fired since last asked (record is on)
//!   rules                  the file the rules were read from

#[allow(dead_code)]
#[path = "../../src/world.rs"]
mod world;

use std::io::{BufRead, Write};
use std::sync::Arc;

use winter::graph::{Engine, Graph, Program, Value, syntax};

const RULES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/rules/redraw.grg");

fn main() {
    let mut world = world::World::new().expect("the world can be made");
    // The world keeps its program to itself, so this reads the same file again.
    let program =
        Arc::new(Program::new(&syntax::load(RULES).expect("rules load")).expect("rules compile"));
    let mut engine = Engine::new(program.clone());
    engine.record(true);
    let mut past: Vec<Graph> = Vec::new();
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let words: Vec<&str> = line.split_whitespace().collect();
        let answer = match words.as_slice() {
            ["state"] => state(&world.graph),
            ["rules"] => format!("{{\"rules\":{}}}", text(RULES)),
            ["undo"] => match past.pop() {
                Some(graph) => {
                    world.graph = graph;
                    "{\"undone\":true}".into()
                }
                None => "{\"undone\":false}".into(),
            },
            ["history"] => {
                let fired: Vec<String> = engine
                    .take_history()
                    .iter()
                    .map(|f| {
                        format!(
                            "{{\"rule\":{},\"matched\":[{}],\"made\":[{}]}}",
                            text(&f.rule),
                            f.matched.iter().map(value).collect::<Vec<_>>().join(","),
                            f.made.iter().map(value).collect::<Vec<_>>().join(",")
                        )
                    })
                    .collect();
                format!("{{\"history\":[{}]}}", fired.join(","))
            }
            ["find", rule, names @ ..] => match engine.find(&mut world.graph, rule, &[]) {
                Ok(found) => {
                    let each: Vec<String> = found
                        .iter()
                        .map(|m| {
                            let pairs: Vec<String> = names
                                .iter()
                                .map(|n| format!("{}:{}", text(n), value(m.get(n))))
                                .collect();
                            format!("{{{}}}", pairs.join(","))
                        })
                        .collect();
                    format!("{{\"matches\":[{}]}}", each.join(","))
                }
                Err(e) => error(&e.to_string()),
            },
            [how @ ("apply" | "all"), rule, args @ ..] => {
                let args: Result<Vec<Value>, String> =
                    args.iter().map(|a| argument(&world.graph, a)).collect();
                match args {
                    Err(e) => error(&e),
                    Ok(args) => {
                        past.push(world.graph.snapshot());
                        let before = world.graph.snapshot();
                        let done = if *how == "apply" {
                            engine
                                .apply(&mut world.graph, rule, &args)
                                .map(|r| usize::from(r.is_some()))
                        } else {
                            engine.apply_all(&mut world.graph, rule, &args)
                        };
                        match done {
                            Ok(count) => {
                                let changed = world.graph.changes_since(&before);
                                format!(
                                    "{{\"applied\":{count},\"changed\":[{}]}}",
                                    changed
                                        .nodes
                                        .iter()
                                        .map(u32::to_string)
                                        .collect::<Vec<_>>()
                                        .join(",")
                                )
                            }
                            Err(e) => {
                                past.pop();
                                error(&e.to_string())
                            }
                        }
                    }
                }
            }
            _ => error(&format!("cannot read '{line}'")),
        };
        if writeln!(out, "{answer}")
            .and_then(|()| out.flush())
            .is_err()
        {
            break;
        }
    }
}

/// A node by its place, or a number.
fn argument(graph: &Graph, word: &str) -> Result<Value, String> {
    if let Some(place) = word.strip_prefix('n') {
        let place: u32 = place
            .parse()
            .map_err(|_| format!("'{word}' is not a node"))?;
        return graph
            .node_at(place)
            .map(Value::from)
            .ok_or(format!("no node at {place}"));
    }
    word.parse::<i32>()
        .map(Value::from)
        .map_err(|_| format!("cannot read '{word}'"))
}

fn state(graph: &Graph) -> String {
    let model = graph.model();
    let mut nodes = Vec::new();
    for (class, info) in model.nodes.iter() {
        for node in graph
            .nodes_of(class)
            .filter(|&n| graph.node_class(n) == class)
        {
            let attrs: Vec<String> = info
                .attributes
                .iter()
                .map(|a| {
                    format!(
                        "{}:{}",
                        text(&a.name),
                        value(graph.node_value(node, a.slot))
                    )
                })
                .collect();
            nodes.push(format!(
                "{{\"id\":{},\"class\":{},\"attrs\":{{{}}}}}",
                node.place(),
                text(&info.name),
                attrs.join(",")
            ));
        }
    }
    let mut edges = Vec::new();
    for (class, info) in model.edges.iter() {
        for edge in graph
            .edges_of(class)
            .filter(|&e| graph.edge_class(e) == class)
        {
            edges.push(format!(
                "[{},{},{}]",
                text(&info.name),
                graph.source(edge).place(),
                graph.target(edge).place()
            ));
        }
    }
    format!(
        "{{\"nodes\":[{}],\"edges\":[{}]}}",
        nodes.join(","),
        edges.join(",")
    )
}

fn value(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Boolean(b) => b.to_string(),
        Value::Int(i) => i.to_string(),
        Value::Double(d) if d.is_finite() => format!("{d}"),
        Value::Node(n) => format!("{{\"node\":{}}}", n.place()),
        Value::Edge(e) => format!("{{\"edge\":{}}}", e.place()),
        Value::String(s) => text(s),
        other => text(&format!("{other:?}")),
    }
}

fn text(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn error(message: &str) -> String {
    format!("{{\"error\":{}}}", text(message))
}
