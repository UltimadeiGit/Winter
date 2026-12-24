//! A woodcut whose laws can be picked up and changed.

mod draw;
mod game;
mod law;
mod shapes;
mod world;

use std::path::Path;

use winter::app::{Config, Script, run_script, run_window};

use game::Bylaw;
use world::Failure;

const HELP: &str = "\
The laws of nature are carved in blocks that stand about the world. Each shows two
things side by side, and what they become. Change the pictures and the world obeys.
Find your way north, and out of the picture.

                              Keyboard and mouse    Gamepad (PlayStation / Xbox)
  Walk, look                  W A S D, mouse        sticks
  Read a law, take a picture  Space or left click   cross / A
  Turn a law around           Q                     triangle / Y
  Carry a law, set it down    E                     square / X
  Cut the law you changed     E                     square / X
  Leave it as it was          F or right click      circle / B
  Undo, as often as you like  Z or Backspace        L1 / left bumper
  Start again                 R                     options / menu

  bylaw                      play
  bylaw run SCRIPT FOLDER    play a script, saving its pictures in a folder

  --frames N    close after this many frames";

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Failure> {
    let mut words = Vec::new();
    let mut frames = None;
    let mut args = std::env::args().skip(1);
    while let Some(word) = args.next() {
        match word.as_str() {
            "--frames" => frames = Some(args.next().ok_or("--frames needs a value")?.parse()?),
            _ if word.starts_with("--") && word != "--help" => {
                return Err(format!("unknown option '{word}'; try 'bylaw help'").into());
            }
            _ => words.push(word),
        }
    }
    let config = Config {
        title: "Bylaw".into(),
        size: (1600, 900),
        render: game::settings(),
        frames,
        ..Config::default()
    };
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match words[..] {
        [] => {
            println!("{HELP}");
            run_window(Bylaw::new()?, config).map_err(|e| e.to_string().into())
        }
        ["run", script, folder] => {
            let script = std::fs::read_to_string(script)?;
            let script = Script::parse(&script, &game::bindings()).map_err(|e| e.to_string())?;
            let mut game = Bylaw::new()?;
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
