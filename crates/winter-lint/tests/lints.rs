//! What GrGen says about these was found by giving it the same text.

use std::path::Path;

use winter_lint::{Level, Problem, Source, check};

const MODEL: &str = "node class N { a:int; }\nnode class M { l:array<int>; }\n\
    const node class C { k:int; }\nundirected edge class U;\nabstract node class Nothing;\n";

/// Checks files that are only in memory. The first is `t.grg`.
fn problems(rules: &str) -> Vec<Problem> {
    let source = |name: &str, text: &str| Source {
        path: Path::new("nowhere").join(name),
        text: Some(text.into()),
    };
    check(&[
        source("t.grg", &format!("#using \"m.gm\"\n{rules}\n")),
        source("m.gm", MODEL),
    ])
}

/// What is wrong, apart from hints, as `lint:line:start-end`.
fn found(rules: &str) -> Vec<String> {
    let problems = problems(rules);
    let worse = problems.iter().filter(|p| p.level != Level::Hint);
    worse
        .map(|p| format!("{}:{}:{}-{}", p.lint, p.at.line, p.at.start, p.at.end))
        .collect()
}

fn hints(rules: &str) -> Vec<String> {
    let problems = problems(rules);
    let hints = problems.iter().filter(|p| p.level == Level::Hint);
    hints.map(|p| p.message.clone()).collect()
}

fn lints(rules: &str) -> Vec<&'static str> {
    let problems = problems(rules);
    let worse = problems.iter().filter(|p| p.level != Level::Hint);
    worse.map(|p| p.lint).collect()
}

#[test]
fn every_mistake_is_found_at_once() {
    let rules = "rule A { x:Missing; }\n\
        rule B { x:N; modify { --- eval { x.b = 1; x.a = \"no\"; def var i:int = true; i = nope; } } }\n\
        rule C { modify { --- exec(Lost ;> Gone(1)); } }";
    assert_eq!(
        found(rules),
        [
            "error:1:11-18",
            "error:2:36-37",
            "error:2:49-53",
            "error:2:71-75",
            "error:2:81-85",
            "error:3:27-31",
            "error:3:35-39",
        ]
    );
}

#[test]
fn reading_goes_on_after_a_broken_declaration() {
    let rules =
        "rule A { x:N }\nrule B { modify { eval { x = ; } } }\nrule C { x:N;\nrule D { x:N; }";
    assert_eq!(
        found(rules),
        ["error:1:13-14", "error:2:29-30", "error:4:5-6"]
    );
}

#[test]
fn a_mistake_does_not_cause_others() {
    // The rule still returns something, and x would have been there.
    assert_eq!(
        found("rule A : (N) { x:N; modify { return (y); } }"),
        ["error:1:37-38"]
    );
    assert_eq!(
        found("rule A { x:Missing; if { x.a > 1; } modify { delete(x); } }"),
        ["error:1:11-18"]
    );
}

#[test]
fn columns_are_those_of_an_editor() {
    assert_eq!(
        found("rule A { modify { --- emit(\"\u{1F407}é\", nope); } }"),
        ["error:1:34-38"]
    );
}

#[test]
fn warns_about_what_grgen_refuses() {
    for (rules, lint) in [
        (
            "test T { x:N; y:N; negative { x:N --> y; } }",
            "hidden-name",
        ),
        ("rule R { x:N; modify { x:M; } }", "hidden-name"),
        (
            "rule R { x:N; modify { eval { if (true) { } } } }",
            "early-eval",
        ),
        ("rule R { x:N; modify { eval { rem(x); } } }", "early-eval"),
        ("rule R { x:N; modify { emit(\"a\"); } }", "wrong-side"),
        ("rule R { x:N; modify { --- delete(x); } }", "wrong-side"),
        (
            "rule R { modify { --- def var s:int = 0; eval { s = 1; } } }",
            "missing-yield",
        ),
        (
            "rule R { x:N; optional { x --> :M; } modify { } }",
            "missing-rewrite",
        ),
        (
            "rule R { x:N; alternative { A { x --> :M; } } modify { } }",
            "missing-rewrite",
        ),
        ("function f():int { break; }", "outside-loop"),
        (
            "function f(var x:int):int { if (x > 1) { return (1); } }",
            "missing-return",
        ),
        (
            "function f():int { return (1); return (2); }",
            "unreachable",
        ),
        (
            "function f(x:N):int { x.a = 1; return (1); }",
            "impure-function",
        ),
        (
            "test T { }\nfunction f():int { exec(T); return (1); }",
            "impure-function",
        ),
        ("test T { x:N -e:U-> y:N; }", "never-matches"),
        ("test T { x:N\\N; }", "never-matches"),
        (
            "test T { x:N; alternative { A { x -->; } A { x <--; } } }",
            "duplicate-case",
        ),
        (
            "rule R { x:N; modify { delete(x); --- return (x); } }",
            "error",
        ),
        (
            "rule R : (N) { x:N; modify { delete(x); return (x); } }",
            "deleted",
        ),
        ("rule R { x:N; modify { x; delete(x); } }", "deleted"),
        ("test T { x:N; y:C; hom(x, y); }", "pointless-hom"),
        ("test T { x:N; iterated { x; } }", "endless"),
        (
            "rule R { x:C; modify { eval { x.k = 1; } } }",
            "const-changed",
        ),
        ("rule R { modify { x:C@(k=1); } }", "const-changed"),
        ("test T { count:N; }", "reserved-name"),
        ("test T { long:N; }\ntest S { long:N; }", "reserved-name"),
    ] {
        assert!(
            lints(rules).contains(&lint),
            "{lint} in {rules}: {:?}",
            found(rules)
        );
    }
}

#[test]
fn warns_about_what_makes_no_sense() {
    for (rules, lint) in [
        ("test T { x:Nothing; }", "never-matches"),
        (
            "test T { x:N; }\nrule R { modify { --- exec(T*); } }",
            "endless",
        ),
        ("rule R { modify { --- exec({ emit(1); }*); } }", "endless"),
        (
            "rule R { x:N; modify { eval { x.a = x.a; } } }",
            "same-thing",
        ),
        ("test T { x:N; if { x.a == x.a; } }", "same-thing"),
        ("rule R { x:N; modify { eval { x.a = 1/3; } } }", "division"),
        (
            "rule R { x:N; modify { eval { x.a = x.a % 0; } } }",
            "division",
        ),
    ] {
        assert_eq!(lints(rules), [lint], "in {rules}");
    }
}

#[test]
fn says_nothing_about_what_is_fine() {
    for rules in [
        "test T { x:N; negative { y:M; } negative { y:M; } }",
        "test T { 'count':N; }",
        "test T { long:N; }",
        "rule long { x:N; }\nrule R(var long:int) { x:N; if { x.a > long; } modify { } }",
        "rule R { x:N; modify { eval { def var i:int = 1; x.a = i; } } }",
        "rule R { x:M; modify { eval { x.l.add(1); } } }",
        "rule R { x:N; modify { --- eval { if (true) { } } } }",
        "rule R { x:N; modify { --- evalhere { x.a = 1; } } }",
        "rule R { x:N; modify { delete(x); --- emit(x.a); } }",
        "rule R { x:N; optional { x --> y:M; modify { delete(y); } } }",
        "test T { x:N; iterated { x -->; } }",
        "test T { x:N; optional { x; } }",
        "test T { x:N ?--? y:N; x -- y; x -:U- y; }",
        "function f(var x:int):int { if (x > 1) { return (1); } else { return (6/3); } }",
        "rule R { iterated { x:N; modify { --- eval { yield s = 1; } } } modify { --- def var s:int = 0; } }",
        // Each time round looks from somewhere else, so this does end.
        "rule S(x:N) : (N) { x --> y:N; modify { return (y); } }\n\
         rule R(x:N) { modify { --- exec(((x) = S(x))*); } }",
    ] {
        assert_eq!(found(rules), [""; 0], "in {rules}");
    }
}

#[test]
fn says_what_is_unused() {
    let rules = "function f(var x:int, var _y:int):int { def var z:int = 1; return (1); }";
    assert_eq!(
        hints(rules),
        [
            "nothing uses the function 'f'",
            "nothing uses this parameter",
            "nothing uses this variable"
        ]
    );
    // The game can use these, by the names in the rule.
    assert_eq!(hints("test T { x:N -e:Edge-> y:N; }"), [""; 0]);
    // Calling itself is not enough.
    assert_eq!(hints("function f():int { return (f()); }").len(), 1);
    // Results come together, so one that is not needed is no mistake.
    let rules = "procedure p() : (int, int) { return (1, 2); }\n\
        rule R { x:N; modify { --- eval { (def var a:int, def var b:int) = p(); x.a = a; } } }";
    assert_eq!(hints(rules), [""; 0]);
}

#[test]
fn included_files_are_checked_as_part_of_others() {
    let source = |name: &str, text: &str| Source {
        path: Path::new("nowhere").join(name),
        text: Some(text.into()),
    };
    let shared = source(
        "shared.grg",
        "function one():int { return (1); }\nfunction two():int { return (::n); }\nfunction three():int { return (3); }",
    );
    let a = "var ::n:int;\n#include \"shared.grg\"\nrule A { if { one() == 1; } }";
    let b = "var ::n:int;\n#include \"shared.grg\"\nrule B { if { two() == 1; } }";
    let problems = check(&[shared, source("a.grg", a), source("b.grg", b)]);
    let messages: Vec<&str> = problems.iter().map(|p| &*p.message).collect();
    assert_eq!(messages, ["nothing uses the function 'three'"]);
}

#[test]
fn a_missing_file_is_reported_where_it_is_asked_for() {
    let source = Source {
        path: "nowhere/a.grg".into(),
        text: Some("\n#include \"b.grg\"\n".into()),
    };
    let problems = check(&[source]);
    assert_eq!((problems.len(), problems[0].at.line), (1, 1));
    assert!(problems[0].message.starts_with("cannot read"));
}
