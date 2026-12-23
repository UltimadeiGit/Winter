//! Follows `#include` and `#using`.

use std::{
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
};

use super::{Error, Position, ast::Rules, lexer, parser::Parser};

/// Reads a rule file, or a model file on its own, with everything it includes.
pub fn load(path: impl AsRef<Path>) -> Result<Rules, Error> {
    unless_wrong(read(path, &|path| fs::read_to_string(path)))
}

/// Reads rules from memory. `files` holds names and contents, and the first
/// is where reading starts.
pub fn parse(files: &[(&str, &str)]) -> Result<Rules, Error> {
    let (first, _) = files.first().expect("there is a file to start from");
    unless_wrong(read(first, &|path| {
        let found = files.iter().find(|(name, _)| Path::new(name) == path);
        found
            .map(|(_, text)| text.to_string())
            .ok_or_else(|| io::ErrorKind::NotFound.into())
    }))
}

/// Reads rules through `source`, which gives the text of a file. A declaration
/// with a mistake in it is left out and reading goes on after it, so this finds
/// everything that is wrong rather than only the first thing.
pub fn read(
    path: impl AsRef<Path>,
    source: &dyn Fn(&Path) -> io::Result<String>,
) -> (Rules, Vec<Error>) {
    let mut rules = Rules::default();
    let mut loader = Loader {
        source,
        models: HashSet::new(),
        open: Vec::new(),
        problems: Vec::new(),
    };
    loader.file(path.as_ref(), None, &mut rules);
    (rules, loader.problems)
}

fn unless_wrong((rules, problems): (Rules, Vec<Error>)) -> Result<Rules, Error> {
    match problems.into_iter().next() {
        None => Ok(rules),
        Some(problem) => Err(problem),
    }
}

struct Loader<'a> {
    source: &'a dyn Fn(&Path) -> io::Result<String>,
    /// Models already read: several files may use the same one.
    models: HashSet<PathBuf>,
    open: Vec<PathBuf>,
    problems: Vec<Error>,
}

impl Loader<'_> {
    /// `from` is where the file was asked for.
    fn file(&mut self, path: &Path, from: Option<Position>, rules: &mut Rules) {
        let text = match (self.source)(path) {
            Ok(text) => text,
            Err(e) => {
                return self.problems.push(Error {
                    at: from,
                    problem: format!("cannot read {}: {e}", path.display()),
                });
            }
        };
        let identity = fs::canonicalize(path).unwrap_or_else(|_| path.into());
        let is_model = path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("gm"));
        if is_model && !self.models.insert(identity.clone()) {
            return;
        }
        let tokens = match lexer::tokens(&text, &path.into()) {
            Ok(tokens) => tokens,
            Err(e) => return self.problems.push(e),
        };
        self.open.push(identity);
        let mut parser = Parser::new(tokens);
        loop {
            let (name, at) = match parser.item(rules, is_model) {
                Ok(Some(include)) => include,
                Ok(None) => break,
                Err(e) => {
                    self.problems.push(e);
                    parser.skip_item();
                    continue;
                }
            };
            let path = path.parent().unwrap_or(Path::new("")).join(&*name);
            let identity = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            if self.open.contains(&identity) {
                self.problems
                    .push(at.error(format!("{name} includes itself")));
                continue;
            }
            self.file(&path, Some(at), rules);
        }
        self.open.pop();
    }
}
