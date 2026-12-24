//! A snow globe with the world in it that it stands in.

mod draw;
mod game;
mod shapes;
mod world;

use std::path::Path;

use winter::{
    app::{Config, Script, run_script, run_window},
    render::Settings,
};

use game::Keepsake;
use world::Failure;

const HELP: &str = "\
You live in a snow globe, and that globe stands on your own table. Reach into it
and a hand comes out of your sky. Find the way out.

                          Keyboard and mouse    Gamepad (PlayStation / Xbox)
  Walk, or move your hand W A S D               left stick
  Look around             mouse                 right stick
  Take, put, pull         E or left click       cross / A
  Reach into a globe      Q or right click      square / X
  Go into a globe         F                     triangle / Y
  Take your arm out       Q                     circle / B, or square / X
  Start again             R                     options / menu

  keepsake                      play
  keepsake run SCRIPT FOLDER    play a script, saving its pictures in a folder

  --chapter N   begin further on, from 1 to 5
  --frames N    close after this many frames";

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Failure> {
    let mut words = Vec::new();
    let (mut frames, mut chapter) = (None, 1);
    let mut args = std::env::args().skip(1);
    while let Some(word) = args.next() {
        let mut value = || args.next().ok_or(format!("{word} needs a value"));
        match word.as_str() {
            "--frames" => frames = Some(value()?.parse()?),
            "--chapter" => chapter = value()?.parse::<u32>()?.clamp(1, 5),
            _ if word.starts_with("--") && word != "--help" => {
                return Err(format!("unknown option '{word}'; try 'keepsake help'").into());
            }
            _ => words.push(word),
        }
    }
    let config = Config {
        title: "Keepsake".into(),
        size: (1600, 900),
        render: Settings {
            finish: Some(include_str!("riso.wgsl")),
            ..Settings::default()
        },
        frames,
        ..Config::default()
    };
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let mut game = Keepsake::new()?;
    if chapter > 1 {
        game.skip_to(chapter);
    }
    match words[..] {
        [] => {
            println!("{HELP}");
            run_window(game, config).map_err(|e| e.to_string().into())
        }
        ["run", script, folder] => {
            let script = std::fs::read_to_string(script)?;
            let script = Script::parse(&script, &game::bindings()).map_err(|e| e.to_string())?;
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
