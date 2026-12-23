//! Finds mistakes in GrGen rule and model files, as Winter reads them. Anything that
//! stops Winter from running a file comes from `winter-graph` itself, so this can
//! never disagree with it; the rest is in `lints`.

mod lints;
mod names;

use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    fs, io,
    path::{Component, Path, PathBuf},
    sync::Arc,
};

use serde::{Deserialize, Serialize};
use winter_graph::{
    Program,
    syntax::{self, Error, Position, ast::Rules},
};

#[derive(Clone, Debug, Deserialize)]
pub struct Source {
    pub path: PathBuf,
    /// What is in it, if that is not what is on disk.
    pub text: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Error,
    Warning,
    Information,
    Hint,
}

/// Lines and columns count from 0, and columns in UTF-16 units, as in editors.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct Place {
    pub path: PathBuf,
    pub line: u32,
    pub start: u32,
    pub end: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct Problem {
    #[serde(flatten)]
    pub at: Place,
    pub level: Level,
    /// `error`, or the name of a lint.
    pub lint: &'static str,
    pub message: String,
    pub also: Option<(Place, &'static str)>,
}

/// Something a lint found, before its place is worked out.
struct Finding {
    lint: &'static str,
    level: Level,
    at: Position,
    message: String,
    also: Option<(Position, &'static str)>,
}

/// Checks files together with everything they include. Those that others include
/// are checked as part of them, since they rarely make sense alone.
pub fn check(sources: &[Source]) -> Vec<Problem> {
    let texts = Texts::new(sources);
    let tops = tops(&texts, sources);
    let mut problems: BTreeMap<Problem, usize> = BTreeMap::new();
    for root in &tops {
        let found: HashSet<Problem> = root.problems(&texts).into_iter().collect();
        for problem in found {
            *problems.entry(problem).or_default() += 1;
        }
    }
    let is_shared = |(problem, times): &(Problem, usize)| {
        // Only unused if none of the files that include it use it.
        let readers = tops.iter().filter(|t| t.files.contains(&problem.at.path));
        problem.lint != "unused-routine" || *times == readers.count()
    };
    problems
        .into_iter()
        .filter(is_shared)
        .map(|(problem, _)| problem)
        .collect()
}

/// What a name means.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Meaning {
    /// The name that was asked about.
    pub at: Place,
    /// Where it is declared.
    pub definition: Place,
    /// What it is, such as a rule or an attribute of some class.
    pub kind: String,
    /// Its declaration, cut short if it is long.
    pub text: String,
    /// The comments beside or above that.
    pub comment: String,
    /// Everywhere it is mentioned, its declaration included.
    pub mentions: Vec<Place>,
}

/// Finds what the name at a place means. The line and column count from 0.
pub fn meaning(sources: &[Source], path: &Path, line: u32, column: u32) -> Option<Meaning> {
    let texts = Texts::new(sources);
    let path = tidy(path);
    let all: Vec<_> = tops(&texts, sources)
        .into_iter()
        .map(|top| (names::resolve(&top.rules), top.files))
        .collect();
    let (at, symbol) = all
        .iter()
        .filter(|(_, files)| files.contains(&path))
        .flat_map(|(names, _)| names.mentions.iter().map(move |m| (names, m)))
        .filter(|(_, (at, _))| at.line == line + 1)
        .find_map(|(names, (at, declared))| {
            let place = texts.place(at);
            let is_here = place.path == path && (place.start..=place.end).contains(&column);
            is_here.then(|| Some((place, names.symbols.get(declared)?)))?
        })?;
    let definition = texts.place(&symbol.at);
    // Files with different ways to write the path of another still mean the same one.
    let mentions = all
        .iter()
        .filter(|(_, files)| files.contains(&definition.path))
        .flat_map(|(names, _)| {
            let is_it = |(file, line, column): &names::Key| {
                (*line, *column) == (symbol.at.line, symbol.at.column)
                    && tidy(file) == definition.path
            };
            let found = names.symbols.keys().find(|k| is_it(k));
            names.mentions.iter().filter(move |m| Some(&m.1) == found)
        });
    let mentions: BTreeSet<Place> = mentions.map(|(at, _)| texts.place(at)).collect();
    let (text, comment) = match &symbol.shown {
        names::Shown::Source => texts.declaration(&symbol.at),
        names::Shown::Text(text) => (text.clone(), String::new()),
    };
    Some(Meaning {
        at,
        definition,
        kind: symbol.kind.clone(),
        text,
        comment,
        mentions: mentions.into_iter().collect(),
    })
}

/// The files that no other includes, each with all that it includes.
fn tops(texts: &Texts, sources: &[Source]) -> Vec<Root> {
    let roots: Vec<Root> = sources.iter().map(|s| texts.root(&s.path)).collect();
    let included: HashSet<PathBuf> = roots.iter().flat_map(|r| r.includes()).cloned().collect();
    let (mut tops, rest): (Vec<Root>, Vec<Root>) =
        roots.into_iter().partition(|r| !included.contains(&r.path));
    // Files that include each other have no top, so any of them will do.
    for root in rest {
        if !tops.iter().any(|t| t.files.contains(&root.path)) {
            tops.push(root);
        }
    }
    tops
}

/// A file with everything it includes.
struct Root {
    path: PathBuf,
    files: HashSet<PathBuf>,
    rules: Rules,
    mistakes: Vec<Error>,
}

impl Root {
    fn includes(&self) -> impl Iterator<Item = &PathBuf> {
        self.files.iter().filter(|f| **f != self.path)
    }

    fn problems(&self, texts: &Texts) -> Vec<Problem> {
        let mistakes = |errors: &[Error]| -> Vec<Problem> {
            let problems = errors.iter().map(|e| Problem {
                at: match &e.at {
                    Some(at) => texts.place(at),
                    None => Place {
                        path: self.path.clone(),
                        line: 0,
                        start: 0,
                        end: 0,
                    },
                },
                level: Level::Error,
                lint: "error",
                message: e.problem.clone(),
                also: None,
            });
            problems.collect()
        };
        // Half a file would only give mistakes that are not there.
        if !self.mistakes.is_empty() {
            return mistakes(&self.mistakes);
        }
        let program = match Program::check(&self.rules) {
            Ok(program) => program,
            Err(errors) => return mistakes(&errors),
        };
        let is_quoted = |at: &Position| texts.rest_of_line(at).starts_with('\'');
        lints::lint(&self.rules, program.model(), &is_quoted)
            .into_iter()
            .map(|finding| Problem {
                at: texts.place(&finding.at),
                level: finding.level,
                lint: finding.lint,
                message: finding.message,
                also: finding.also.map(|(at, what)| (texts.place(&at), what)),
            })
            .collect()
    }
}

/// The files read so far, by their tidied paths.
struct Texts {
    given: HashMap<PathBuf, String>,
    read: RefCell<HashMap<PathBuf, Arc<str>>>,
}

impl Texts {
    fn new(sources: &[Source]) -> Self {
        let given = sources
            .iter()
            .filter_map(|s| Some((tidy(&s.path), s.text.clone()?)));
        Self {
            given: given.collect(),
            read: RefCell::default(),
        }
    }

    fn get(&self, path: &Path) -> io::Result<Arc<str>> {
        let path = tidy(path);
        if let Some(text) = self.read.borrow().get(&path) {
            return Ok(text.clone());
        }
        let text: Arc<str> = match self.given.get(&path) {
            Some(text) => (&**text).into(),
            None => fs::read_to_string(&path)?.into(),
        };
        self.read.borrow_mut().insert(path, text.clone());
        Ok(text)
    }

    fn root(&self, path: &Path) -> Root {
        let files = RefCell::new(HashSet::from([tidy(path)]));
        let (rules, mistakes) = syntax::read(path, &|path| {
            files.borrow_mut().insert(tidy(path));
            self.get(path).map(|text| text.to_string())
        });
        Root {
            path: tidy(path),
            files: files.into_inner(),
            rules,
            mistakes,
        }
    }

    fn line(&self, at: &Position) -> String {
        let text = self.get(&at.file).unwrap_or_default();
        let line = text.split('\n').nth(at.line as usize - 1);
        line.unwrap_or_default().trim_end_matches('\r').into()
    }

    fn rest_of_line(&self, at: &Position) -> String {
        self.line(at).chars().skip(at.column as usize - 1).collect()
    }

    /// Where a position is for an editor, with the whole word or symbol there.
    fn place(&self, at: &Position) -> Place {
        let width = |text: &str| text.encode_utf16().count() as u32;
        let before: String = self.line(at).chars().take(at.column as usize - 1).collect();
        let start = width(&before);
        let rest = self.rest_of_line(at);
        Place {
            path: tidy(&at.file),
            line: at.line - 1,
            start,
            end: start + width(word(&rest)),
        }
    }
}

impl Texts {
    /// The source of a declaration, given where its name is, and the comments on it.
    fn declaration(&self, at: &Position) -> (String, String) {
        const MOST_LINES: usize = 16;
        let text = self.get(&at.file).unwrap_or_default();
        let lines: Vec<&str> = text.lines().collect();
        let first = at.line as usize - 1;
        let Some(line) = lines.get(first) else {
            return Default::default();
        };
        let name = line.char_indices().nth(at.column as usize - 1);
        let name = name.map_or(line.len(), |(i, _)| i);
        // Several things can be declared on one line.
        let start = line[..name].rfind([';', '}', '{']).map_or(0, |i| i + 1);
        let is_first = line[..start].trim().is_empty();
        let mut rest = line[start..].to_string();
        for line in &lines[first + 1..] {
            rest.push('\n');
            rest.push_str(line);
        }
        let end = end_of_declaration(&rest);
        let indent = line.len() - line.trim_start().len();
        let mut shown: Vec<&str> = rest[..end].trim_start().lines().collect();
        for line in shown.iter_mut().skip(1) {
            let spaces = line.len() - line.trim_start().len();
            *line = &line[spaces.min(indent)..];
        }
        if shown.len() > MOST_LINES {
            shown.truncate(MOST_LINES);
            shown.push("…");
        }

        let mut comments = Vec::new();
        if is_first {
            let above = lines[..first].iter().rev();
            comments.extend(above.map_while(|l| l.trim_start().strip_prefix("//")));
            comments.reverse();
        }
        // One at the end of a line is about what the line begins with or ends with.
        let after = rest[end..].lines().next().unwrap_or_default().trim_start();
        comments.extend(after.strip_prefix("//"));
        let comments: Vec<&str> = comments.into_iter().map(str::trim).collect();
        (shown.join("\n"), comments.join("\n"))
    }
}

/// Where a declaration ends: at a semicolon, or the end of its first block.
fn end_of_declaration(text: &str) -> usize {
    let mut depth = 0;
    let mut i = 0;
    while let Some(c) = text[i..].chars().next() {
        let rest = &text[i..];
        i += match c {
            '/' if rest.starts_with("//") => rest.find('\n').unwrap_or(rest.len()),
            '/' if rest.starts_with("/*") => rest.find("*/").map_or(rest.len(), |end| end + 2),
            '"' => {
                let mut is_escaped = false;
                let end = rest[1..].find(|c| {
                    let ends = c == '"' && !is_escaped;
                    is_escaped = c == '\\' && !is_escaped;
                    ends
                });
                end.map_or(rest.len(), |end| end + 2)
            }
            _ => c.len_utf8(),
        };
        match c {
            '{' | '(' => depth += 1,
            '}' | ')' => depth -= 1,
            _ => {}
        }
        if depth < 0 || depth == 0 && matches!(c, ';' | '}') {
            return i;
        }
    }
    text.len()
}

/// The word, text or symbol that something begins with.
fn word(text: &str) -> &str {
    let in_word = |c: char| c.is_alphanumeric() || c == '_';
    let Some(first) = text.chars().next() else {
        return "";
    };
    let end = match first {
        '"' | '\'' => text[1..].find(first).map(|i| i + 2),
        '#' => text[1..].find(|c| !in_word(c)).map(|i| i + 1),
        '0'..='9' => text.find(|c| !in_word(c) && c != '.'),
        _ if in_word(first) => text.find(|c| !in_word(c)),
        _ => Some(first.len_utf8()),
    };
    &text[..end.unwrap_or(text.len())]
}

/// One form for each file, whichever way it was reached.
fn tidy(path: &Path) -> PathBuf {
    if let Ok(found) = fs::canonicalize(path) {
        // Windows adds this, but editors do not know it.
        let text = found.to_string_lossy();
        return match text.strip_prefix(r"\\?\") {
            Some(rest) if !rest.starts_with("UNC") => rest.into(),
            _ => found.clone(),
        };
    }
    let mut tidied = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir if tidied.file_name().is_some() => {
                tidied.pop();
            }
            part => tidied.push(part),
        }
    }
    tidied
}
