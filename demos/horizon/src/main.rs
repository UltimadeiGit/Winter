//! A land of hills that a black hole wraps around itself, and then takes apart.

mod flow;
mod game;
mod walk;
mod world;

use std::path::Path;

use winter::{
    app::{Config, Script, run_script, run_window},
    render::Settings,
};

use game::Horizon;
use world::Failure;

const HELP: &str = "\
A quiet land under a small black dot. Wake it, and the land wraps around it until
you can walk all the way up and over. Then it starts to feed. What falls in is
not lost: at the end, time runs backwards.

                        Keyboard and mouse    Gamepad (PlayStation / Xbox)
  Walk, look            W A S D, mouse        sticks
  Jump                  Space                 cross / A
  Raise the ground      left click            R2 / right trigger
  Dig into it           right click           L2 / left trigger
  Wake the hole         E                     triangle / Y
  Turn back time        R                     options / menu

The window's title says how little of the land each change made it work out again.

  horizon                      play
  horizon run SCRIPT FOLDER    play a script, saving its pictures in a folder

  --awake       begin with the hole awake
  --frames N    close after this many frames";

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Failure> {
    let mut words = Vec::new();
    let (mut frames, mut awake) = (None, false);
    let mut args = std::env::args().skip(1);
    while let Some(word) = args.next() {
        let mut value = || args.next().ok_or(format!("{word} needs a value"));
        match word.as_str() {
            "--frames" => frames = Some(value()?.parse()?),
            "--awake" => awake = true,
            _ if word.starts_with("--") && word != "--help" => {
                return Err(format!("unknown option '{word}'; try 'horizon help'").into());
            }
            _ => words.push(word),
        }
    }
    let config = Config {
        title: "Horizon".into(),
        size: (1600, 900),
        render: Settings {
            fog_distance: 420.0,
            ..Settings::default()
        },
        frames,
        ..Config::default()
    };
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match words[..] {
        [] => {
            println!("{HELP}");
            let mut game = Horizon::new()?;
            if awake {
                game.wake();
            }
            run_window(game, config).map_err(|e| e.to_string().into())
        }
        ["run", script, folder] => {
            let script = std::fs::read_to_string(script)?;
            let script = Script::parse(&script, &game::bindings()).map_err(|e| e.to_string())?;
            let mut game = Horizon::new()?;
            if awake {
                game.wake();
            }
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
