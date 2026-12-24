//! A detective comic about causes, in which one of them can be taken away.

mod cases;
mod draw;
mod game;
mod letters;
mod sets;
mod sheet;
mod story;

use std::path::Path;

use winter::{
    app::{Config, Script, run_script, run_window},
    render::Settings,
};

use game::Because;
use story::Failure;

const HELP: &str = "\
An accident is only the last of many small things. Walk around in one, follow the
red threads back, and pull a single one: it never happened, and neither did what
came of it. What happens instead may be worse. Find the one that ends well.

                        Keyboard and mouse    Gamepad (PlayStation / Xbox)
  Walk, look            W A S D, mouse        sticks
  Pull, put back        E or left click       square / X, cross / A, or right trigger
  See the whole page    hold Q or right click hold a left shoulder button
  Begin the page again  R                     options / menu

  because                      play
  because run SCRIPT FOLDER    play a script, saving its pictures in a folder

  --page N      begin at page 1, 2, 3 or 4
  --frames N    close after this many frames";

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

pub fn config() -> Config {
    Config {
        title: "Because".into(),
        size: (1600, 900),
        render: Settings {
            finish: Some(include_str!("look.wgsl")),
            ..Settings::default()
        },
        ..Config::default()
    }
}

fn run() -> Result<(), Failure> {
    let mut words = Vec::new();
    let (mut frames, mut page) = (None, 1);
    let mut args = std::env::args().skip(1);
    while let Some(word) = args.next() {
        let mut value = || args.next().ok_or(format!("{word} needs a value"));
        match word.as_str() {
            "--frames" => frames = Some(value()?.parse()?),
            "--page" => page = value()?.parse::<usize>()?,
            _ if word.starts_with("--") && word != "--help" => {
                return Err(format!("unknown option '{word}'; try 'because help'").into());
            }
            _ => words.push(word),
        }
    }
    let config = Config { frames, ..config() };
    let start = || Because::new(page.saturating_sub(1));
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match words[..] {
        [] => {
            println!("{HELP}");
            run_window(start()?, config).map_err(|e| e.to_string().into())
        }
        ["run", script, folder] => {
            let script = std::fs::read_to_string(script)?;
            let script = Script::parse(&script, &game::bindings()).map_err(|e| e.to_string())?;
            let mut game = start()?;
            std::fs::create_dir_all(folder)?;
            run_script(&mut game, &script, Path::new(folder), &config)
                .map_err(|e| e.to_string())?;
            println!("{}", game.describe());
            Ok(())
        }
        _ => {
            println!("{HELP}");
            Ok(())
        }
    }
}
