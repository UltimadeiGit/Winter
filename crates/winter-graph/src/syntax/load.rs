//! Follows `#include` and `#using`.

use std::{
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
};

use super::{Error, ast::Rules, lexer, parser::Parser};

/// Reads a rule file, or a model file on its own, with everything it includes.
pub fn load(path: impl AsRef<Path>) -> Result<Rules, Error> {
    let mut rules = Rules::default();
    let mut loader = Loader {
        read: &|path| fs::read_to_string(path),
        models: HashSet::new(),
        open: Vec::new(),
    };
    loader.file(path.as_ref(), &mut rules).map(|()| rules)
}

/// Reads rules from memory. `files` holds names and contents, and the first
/// is where reading starts.
pub fn parse(files: &[(&str, &str)]) -> Result<Rules, Error> {
    let read = |path: &Path| {
        let found = files.iter().find(|(name, _)| Path::new(name) == path);
        found
            .map(|(_, text)| text.to_string())
            .ok_or_else(|| io::ErrorKind::NotFound.into())
    };
    let mut rules = Rules::default();
    let mut loader = Loader {
        read: &read,
        models: HashSet::new(),
        open: Vec::new(),
    };
    let (first, _) = files.first().expect("there is a file to start from");
    loader.file(Path::new(first), &mut rules).map(|()| rules)
}

struct Loader<'a> {
    read: &'a dyn Fn(&Path) -> io::Result<String>,
    /// Models already read: several files may use the same one.
    models: HashSet<PathBuf>,
    open: Vec<PathBuf>,
}

impl Loader<'_> {
    fn file(&mut self, path: &Path, rules: &mut Rules) -> Result<(), Error> {
        let text = (self.read)(path).map_err(|e| Error {
            at: None,
            problem: format!("cannot read {}: {e}", path.display()),
        })?;
        let identity = fs::canonicalize(path).unwrap_or_else(|_| path.into());
        let is_model = path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("gm"));
        if is_model && !self.models.insert(identity.clone()) {
            return Ok(());
        }
        self.open.push(identity);
        let mut parser = Parser::new(lexer::tokens(&text, &path.into())?);
        while let Some((name, at)) = parser.item(rules, is_model)? {
            let path = path.parent().unwrap_or(Path::new("")).join(&*name);
            let identity = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            if self.open.contains(&identity) {
                return Err(at.error(format!("{name} includes itself")));
            }
            self.file(&path, rules).map_err(|e| match e.at {
                None => at.error(e.problem),
                Some(_) => e,
            })?;
        }
        self.open.pop();
        Ok(())
    }
}
