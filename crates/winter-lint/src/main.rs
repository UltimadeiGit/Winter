//! `winter-lint FILE...` reports what is wrong with rule and model files.
//!
//! Editors use `winter-lint --json` instead, which reads `{"files": [{"path", "text"}]}`
//! from its input, where `text` stands for what is not saved yet, and gives the
//! problems as JSON.

use std::{io, process::ExitCode};

use serde::Deserialize;
use winter_lint::{Level, Source, check};

#[derive(Deserialize)]
struct Request {
    files: Vec<Source>,
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match &arguments[..] {
        [only] if only == "--json" => json(),
        [] => {
            eprintln!("say which files to check, or --json to read them from the input");
            ExitCode::from(2)
        }
        paths => list(paths),
    }
}

fn json() -> ExitCode {
    let request: Request = match serde_json::from_reader(io::stdin().lock()) {
        Ok(request) => request,
        Err(e) => {
            eprintln!("cannot understand the input: {e}");
            return ExitCode::from(2);
        }
    };
    let problems = check(&request.files);
    println!(
        "{}",
        serde_json::to_string(&problems).expect("problems are plain data")
    );
    ExitCode::SUCCESS
}

/// Fails if anything is worse than advice.
fn list(paths: &[String]) -> ExitCode {
    let sources = paths.iter().map(|path| Source {
        path: path.into(),
        text: None,
    });
    let problems = check(&sources.collect::<Vec<_>>());
    for problem in &problems {
        let (at, level) = (&problem.at, format!("{:?}", problem.level).to_lowercase());
        println!(
            "{}:{}:{}: {level}: {} [{}]",
            at.path.display(),
            at.line + 1,
            at.start + 1,
            problem.message,
            problem.lint
        );
    }
    match problems.iter().any(|p| p.level <= Level::Warning) {
        true => ExitCode::FAILURE,
        false => ExitCode::SUCCESS,
    }
}
