//! Writes the Rust for the rules in a file, or for those named after it. This is also how
//! what the tests compile is made again, after a change to what is written:
//! `cargo run --example write_rust -- tests/fixtures/sums.grg > tests/fixtures/sums.rs`

use std::{env, error::Error};

use winter_graph::{Program, syntax};

fn main() -> Result<(), Box<dyn Error>> {
    let given: Vec<String> = env::args().skip(1).collect();
    let [file, rules @ ..] = &given[..] else {
        return Err("write_rust FILE [RULE...]".into());
    };
    let program = Program::new(&syntax::load(file)?)?;
    let text = if rules.is_empty() {
        program.write_rust(program.rule_names(), "winter_graph")
    } else {
        program.write_rust(rules.iter().map(String::as_str), "winter_graph")
    };
    print!("{text}");
    Ok(())
}
