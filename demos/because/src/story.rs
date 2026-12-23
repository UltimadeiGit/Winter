//! What happened, and because of what: a world run by the rules until it is still.

use std::{collections::HashMap, sync::Arc};

use winter::graph::{Engine, NodeId, Program, Value, syntax};

use crate::cases::Case;

const RULES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/rules/because.grg");
/// Nothing in any of the scenes takes longer.
const BEATS: usize = 16;

pub type Failure = Box<dyn std::error::Error + Send + Sync>;

/// Names one event: what happened, and to which thing.
pub type Key = (&'static str, &'static str);

#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub key: Key,
    /// The places in the story of what it took. All are earlier.
    pub causes: Vec<usize>,
}

/// Everything that happened, first to last.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Story {
    pub events: Vec<Event>,
    /// Which of them is the end of somebody.
    pub harm: Option<usize>,
    /// Which of them says that all is well.
    pub fine: Option<usize>,
}

impl Story {
    pub fn find(&self, key: Key) -> Option<usize> {
        self.events.iter().position(|e| e.key == key)
    }

    pub fn ends_well(&self) -> bool {
        self.harm.is_none()
    }

    /// What it all came to.
    pub fn end(&self) -> Option<usize> {
        self.harm.or(self.fine)
    }
}

/// What is known about one page when the last one begins.
#[derive(Clone, Copy, Debug, Default)]
pub struct Page {
    pub pulled: bool,
    pub card: bool,
    pub dead: bool,
}

pub struct Teller {
    program: Arc<Program>,
}

impl Teller {
    pub fn new() -> Result<Self, Failure> {
        let program = Arc::new(Program::new(&syntax::load(RULES)?)?);
        Ok(Self { program })
    }

    /// Runs a scene from its beginning, without the events in `never`. The threads
    /// are read from the engine's own record of what each rule matched and made.
    pub fn tell(&self, case: &Case, never: &[Key], pages: &[(&str, Page)]) -> Story {
        let model = self.program.model();
        let mut graph = self.program.new_graph();
        let mut names: HashMap<NodeId, &'static str> = HashMap::new();
        let mut nodes: HashMap<&str, NodeId> = HashMap::new();
        for &(name, class) in case.things {
            let class = model.nodes.find(class).expect("the rules define it");
            let node = graph.add_node(class);
            let slot = |attribute| model.nodes[class].slot(attribute);
            let barred = never.iter().find(|key| key.1 == name).map_or("", |k| k.0);
            let never = slot("never").expect("things have it");
            *graph.node_value_mut(node, never) = barred.into();
            if let Some((_, page)) = pages.iter().find(|p| p.0 == name) {
                let values = [
                    ("pulled", page.pulled),
                    ("card", page.card),
                    ("dead", page.dead),
                ];
                for (attribute, value) in values {
                    let slot = slot(attribute).expect("pages have it");
                    *graph.node_value_mut(node, slot) = value.into();
                }
            }
            nodes.insert(name, node);
            names.insert(node, name);
        }
        for &(a, edge, b) in case.ties {
            let edge = model.edges.find(edge).expect("the rules define it");
            graph.add_edge(edge, nodes[a], nodes[b]);
        }

        let mut engine = Engine::new(self.program.clone());
        engine.record(true);
        for _ in 0..BEATS {
            let beat = engine.apply(&mut graph, "Beat", &[]);
            beat.expect("the rules are right");
        }

        let class = |name| model.nodes.find(name).expect("the rules define it");
        let (event, harm, fine) = (class("Event"), class("Harm"), class("Fine"));
        let mut story = Story::default();
        let mut places: HashMap<NodeId, usize> = HashMap::new();
        for firing in engine.take_history() {
            let new = firing.made.iter().find_map(|made| match made {
                Value::Node(n) if model.nodes.is_a(graph.node_class(*n), event) => Some(*n),
                _ => None,
            });
            let Some(new) = new else { continue };
            let kind = graph.node_class(new);
            let of = graph.outgoing(new).next().map(|e| graph.target(e));
            let of = names[&of.expect("everything happens to something")];
            let line = case
                .lines
                .iter()
                .find(|l| l.key == (&*model.nodes[kind].name, of));
            let line = line.unwrap_or_else(|| {
                panic!("nothing says what {} of {of} is", model.nodes[kind].name)
            });
            let mut causes: Vec<usize> = firing
                .matched
                .iter()
                .filter_map(|m| match m {
                    Value::Node(n) => places.get(n).copied(),
                    _ => None,
                })
                .collect();
            causes.sort_unstable();
            let place = story.events.len();
            if model.nodes.is_a(kind, harm) {
                story.harm.get_or_insert(place);
            }
            if model.nodes.is_a(kind, fine) {
                story.fine = Some(place);
            }
            places.insert(new, place);
            story.events.push(Event {
                key: line.key,
                causes,
            });
        }
        story
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cases::CASES;

    fn all_pages(teller: &Teller, never: Option<Key>, cards: bool) -> Vec<(&'static str, Page)> {
        crate::cases::pages(teller, never, [cards; 3])
            .map(|p| (p.0, p.1))
            .to_vec()
    }

    /// Prints every story there is, for whoever changes the rules.
    #[test]
    fn every_scene_has_one_small_thing() {
        let teller = Teller::new().unwrap();
        for (i, case) in CASES.iter().enumerate() {
            let tell = |never: Option<Key>| {
                let pages = if i == 3 {
                    all_pages(&teller, never, true)
                } else {
                    Vec::new()
                };
                teller.tell(case, never.as_slice(), &pages)
            };
            let first = tell(None);
            let names: Vec<_> = first.events.iter().map(|e| (e.key, &e.causes)).collect();
            println!("\n{}: {names:?}", case.name);
            assert!(!first.ends_well());
            let mut good = Vec::new();
            for (n, event) in first.events.iter().enumerate() {
                if Some(n) == first.harm {
                    continue;
                }
                let story = tell(Some(event.key));
                let end = story.end().map(|e| story.events[e].key);
                println!(
                    "  without {:?}: {end:?} in {}",
                    event.key,
                    story.events.len()
                );
                assert!(story.find(event.key).is_none());
                assert!(end.is_some(), "a story with no end");
                if story.ends_well() {
                    good.push(event.key);
                }
            }
            assert_eq!(good, [case.answer], "{}", case.name);
        }
    }

    #[test]
    fn nobody_comes_if_no_card_was_left() {
        let teller = Teller::new().unwrap();
        let pages = all_pages(&teller, None, false);
        assert!(teller.tell(&CASES[3], &[], &pages).ends_well());
        // One card is enough, and then that one is the answer too.
        let mut pages = all_pages(&teller, None, false);
        pages[1].1.card = true;
        assert!(!teller.tell(&CASES[3], &[], &pages).ends_well());
        let key = ("Left", pages[1].0);
        assert!(teller.tell(&CASES[3], &[key], &pages).ends_well());
    }
}
