//! Laws, and how they are written down in GrGen's language.

/// What a picture can show. All but `You` are also what a plot can be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Nothing,
    Tree,
    Fire,
    Water,
    Stone,
    You,
    Frame,
}

pub const KINDS: [Kind; 7] = [
    Kind::Nothing,
    Kind::Tree,
    Kind::Fire,
    Kind::Water,
    Kind::Stone,
    Kind::You,
    Kind::Frame,
];

impl Kind {
    /// The class of plots that are this.
    pub fn class(self) -> &'static str {
        match self {
            Kind::Nothing => "Nothing",
            Kind::Tree => "Tree",
            Kind::Fire => "Fire",
            Kind::Water => "Water",
            Kind::Stone => "Stone",
            Kind::You => "Someone",
            Kind::Frame => "Frame",
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Kind::You => "YOU",
            Kind::Nothing => "NOTHING",
            Kind::Tree => "TREE",
            Kind::Fire => "FIRE",
            Kind::Water => "WATER",
            Kind::Stone => "STONE",
            Kind::Frame => "FRAME",
        }
    }
}

/// Two neighbours before, and what they are after.
pub type Law = [Kind; 4];

/// The rules for a law, and the one that applies them wherever they fit.
///
/// Nothing is ever added or deleted, only given another class, so no law can flood
/// the world. A plot that has changed is left alone for the rest of the step, so
/// each step ends, whatever the laws are.
pub fn write(number: usize, law: Law) -> String {
    let mut text = String::new();
    let mut calls = Vec::new();
    // You are matched where you stand, and your likenesses where they do.
    for you in [None, Some(0), Some(1)] {
        if you.is_some_and(|i| law[i] != Kind::You) {
            continue;
        }
        let name = match you {
            None => format!("Law{number}"),
            Some(i) => format!("Law{number}By{i}"),
        };
        if let Some(rule) = rule(&name, law, you) {
            text += &rule;
            calls.push(format!("{name}(law, now)*"));
        }
    }
    if calls.is_empty() {
        return text;
    }
    text + &format!(
        "
rule Obey{number}(law:Block, var now:int) {{
    law -:At-> :Plot;
    modify {{ --- exec({}); }}
}}
",
        calls.join(" ;> ")
    )
}

/// None if it would change nothing. `you` says which of the two is you yourself.
fn rule(name: &str, law: Law, you: Option<usize>) -> Option<String> {
    let changes: Vec<usize> = (0..2)
        .filter(|&i| law[i] != law[i + 2] && you != Some(i))
        .collect();
    if changes.is_empty() {
        return None;
    }
    let class = |i: usize| match you {
        Some(y) if y == i => "Plot",
        _ => law[i].class(),
    };
    let old = ["a", "b"];
    let new = ["c", "d"];
    let mut text = format!(
        "
rule {name}(law:Block, var now:int) {{
    a:{} <-:Beside-> b:{};
",
        class(0),
        class(1)
    );
    if let Some(i) = you {
        text += &format!("    :You -:At-> {};\n", old[i]);
    }
    text += "    if { a.turn < now && b.turn < now; }
    if { (a.x - law.x) * (a.x - law.x) + (a.z - law.z) * (a.z - law.z) < law.reach * law.reach; }
";
    for &i in &changes {
        text += &format!("    negative {{ :Body -:At-> {}; }}\n", old[i]);
    }
    text += "    modify {\n";
    for &i in &changes {
        text += &format!("        {}:{}<{}>;\n", new[i], law[i + 2].class(), old[i]);
    }
    let turns: Vec<String> = changes
        .iter()
        .map(|&i| format!("{}.turn = now;", new[i]))
        .collect();
    text += &format!("        eval {{ {} }}\n    }}\n}}\n", turns.join(" "));
    Some(text)
}

/// What a law says, in words.
pub fn plain(law: Law) -> String {
    let [a, b, c, d] = law.map(Kind::word);
    if law[..2] == law[2..] {
        return format!("{a} BESIDE {b} STAYS AS IT IS.");
    }
    format!("{a} BESIDE {b} BECOMES {c} BESIDE {d}.")
}

/// The heart of the rule, short enough to be read on the block.
pub fn motto(law: Law) -> String {
    let [a, b, c, d] = law.map(Kind::word);
    let mut after = String::new();
    for (old, was, is) in [("A", a, c), ("B", b, d)] {
        if was != is {
            after += &format!(" :{is}<{old}>;");
        }
    }
    if after.is_empty() {
        after = " ".into();
    }
    format!("A:{a} <-:BESIDE-> B:{b};  MODIFY {{{after} }}")
}
