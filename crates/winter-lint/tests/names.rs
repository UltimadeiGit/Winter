use std::path::Path;

use winter_lint::{Meaning, Source, meaning};

const MODEL: &str = "\
// Somewhere to stand.
abstract node class Place { x:int; }        // not used alone
node class Room extends Place {
    owner:Person;   // null if empty
    doors:array<Door>;
    x = 3;
}
node class Person { home:Room; mood:Mood = Mood::GLAD; }
edge class Door { wide:int; }
enum Mood { GLAD, SAD }
";

/// Asks about the `|` in some rules.
fn ask(marked: &str) -> Option<Meaning> {
    let before = marked.find('|').expect("there is a mark");
    let text = format!("#using \"m.gm\"\n{}", marked.replacen('|', "", 1));
    let line = marked[..before].matches('\n').count() as u32 + 1;
    let start = marked[..before].rfind('\n').map_or(0, |i| i + 1);
    let source = |name: &str, text: &str| Source {
        path: Path::new("nowhere").join(name),
        text: Some(text.into()),
    };
    let sources = [source("t.grg", &text), source("m.gm", MODEL)];
    let column = (before - start) as u32;
    meaning(&sources, Path::new("nowhere/t.grg"), line, column)
}

/// The kind, text and line of what is meant.
fn told(marked: &str) -> (String, String, u32) {
    let found = ask(marked).unwrap_or_else(|| panic!("nothing found in {marked}"));
    (found.kind, found.text, found.definition.line)
}

fn is(kind: &str, text: &str, line: u32) -> (String, String, u32) {
    (kind.into(), text.into(), line)
}

#[test]
fn rules_in_sequences() {
    let rules = "rule Go { modify { --- exec([O|ver] ;> Other); } }\n\n// Ends it.\n// All.\nrule Over { x:Room; } // now\nrule Other { }";
    let found = ask(rules).unwrap();
    assert_eq!(found.text, "rule Over { x:Room; }");
    assert_eq!(found.comment, "Ends it.\nAll.\nnow");
    assert_eq!((found.at.start, found.at.end), (29, 33));
    let lines: Vec<u32> = found.mentions.iter().map(|p| p.line).collect();
    assert_eq!(lines, [1, 5]);
}

#[test]
fn classes_and_attributes() {
    let found = ask("test T { r:Pl|ace; }").unwrap();
    assert_eq!(found.text, "abstract node class Place { x:int; }");
    assert_eq!(found.comment, "Somewhere to stand.\nnot used alone");
    let found = ask("test T { r:Room; if { r.ow|ner == null; } }").unwrap();
    assert_eq!(
        (&*found.kind, &*found.text),
        ("attribute of Room", "owner:Person;")
    );
    assert_eq!(found.comment, "null if empty");
    // Inherited, and through others.
    let x = is("attribute of Place", "x:int;", 1);
    assert_eq!(told("test T { r:Room; if { r.owner.home.|x == 1; } }"), x);
    assert_eq!(told("rule R { modify { :Room@(|x = 1); } }"), x);
    let wide = is("attribute of Door", "wide:int;", 8);
    assert_eq!(
        told("test T { r:Room; if { r.doors[0].wi|de == 1; } }"),
        wide
    );
    assert_eq!(
        told(
            "function f(r:Room):int { for (d:Door in outgoing(r, Door)) { return (d.wide|); } return (0); }"
        ),
        wide
    );
    assert_eq!(
        told("test T { p:Person; if { p.mood == Mood::S|AD; } }"),
        is("item of Mood", "Mood::SAD", 9)
    );
}

#[test]
fn names_in_scope() {
    assert_eq!(
        told("rule R { a:Room -d:Door-> b:Room; modify { delete(|d); } }"),
        is("edge", "d:Door", 1)
    );
    // The nearest one counts.
    assert_eq!(
        told("test T { a:Room;\nnegative { a:Person;\nif { |a.home == null; } } }"),
        is("node", "a:Person", 2)
    );
    assert_eq!(
        told("rule R(p:Person) { modify { q:typeof(p)<p>; eval { q.ho|me = null; } } }"),
        is("attribute of Person", "home:Room;", 7)
    );
    assert_eq!(
        told("function f(var n:int):int { return (|n); }"),
        is("parameter", "n:int", 1)
    );
    let read = "rule R { modify { --- exec(for{m:match<T> in [?T]; S(m.|a)}); } }\ntest T { a:Room; }\nrule S(r:Room) { modify { } }";
    assert_eq!(told(read), is("node", "a:Room", 2));
}

#[test]
fn works_among_mistakes() {
    let rules = "rule A { x:Room }\nrule B { modify { --- exec(C|); eval { y = 1; } } }\nrule C { x:Lost; }";
    assert_eq!(told(rules), is("rule", "rule C { x:Lost; }", 3));
}

#[test]
fn says_nothing_where_there_is_nothing() {
    for rules in [
        "test T { x:N|ode; }",
        "te|st T { }",
        "test T { x:Room; if { x.los|t == 1; } }",
        "// Ro|om\ntest T { }",
    ] {
        assert_eq!(ask(rules), None, "in {rules}");
    }
}

#[test]
fn long_declarations_are_cut_short() {
    let body = "    x:Room;\n".repeat(40);
    let found = ask(&format!("rule L|ong {{\n{body}}}")).unwrap();
    assert_eq!(found.text.lines().count(), 17);
    assert!(found.text.ends_with("\n…"));
}
