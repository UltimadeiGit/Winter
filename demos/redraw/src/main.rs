//! A world drawn in ASCII, pixels and pencil at once, each with its own laws.

mod game;
mod world;

use std::path::Path;

use winter::{
    app::{Config, Script, run_script, run_window},
    render::Settings,
};

use game::Redraw;
use world::Failure;

const HELP: &str = "\
Three media share one world, and each has its own laws. In ASCII a wall is only
a word. In pencil water is only drawn. In pixels you jump like a hero. Redraw the
world around you to reach the three stars.

                        Keyboard and mouse    Gamepad (PlayStation / Xbox)
  Walk, look            W A S D, mouse        sticks
  Jump                  Space                 cross / A
  Redraw the ground     E or left click       square / X, or right trigger
  See it redrawn first  hold F or right click hold a left shoulder button
  Take or write a word  Q                     triangle / Y
  Start again           R                     options / menu

  redraw                      play
  redraw run SCRIPT FOLDER    play a script, saving its pictures in a folder

  --at X,Z,DEG  where to begin, and which way to look
  --finished    begin with every star found
  --frames N    close after this many frames";

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Failure> {
    let mut words = Vec::new();
    let mut at = [0.0, 4.0, 0.0];
    let (mut frames, mut finished) = (None, false);
    let mut args = std::env::args().skip(1);
    while let Some(word) = args.next() {
        let mut value = || args.next().ok_or(format!("{word} needs a value"));
        match word.as_str() {
            "--at" => {
                let numbers: Result<Vec<f32>, _> = value()?.split(',').map(str::parse).collect();
                at = numbers?
                    .try_into()
                    .map_err(|_| "--at needs three numbers")?;
                at[2] = at[2].to_radians();
            }
            "--frames" => frames = Some(value()?.parse()?),
            "--finished" => finished = true,
            _ if word.starts_with("--") && word != "--help" => {
                return Err(format!("unknown option '{word}'; try 'redraw help'").into());
            }
            _ => words.push(word),
        }
    }
    let config = Config {
        title: "Redraw".into(),
        size: (1600, 900),
        render: Settings {
            fog_distance: 75.0,
            ..Settings::default()
        },
        frames,
        ..Config::default()
    };
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match words[..] {
        [] => {
            println!("{HELP}");
            let mut game = Redraw::new(at)?;
            if finished {
                game.finish();
            }
            run_window(game, config).map_err(|e| e.to_string().into())
        }
        ["run", script, folder] => {
            let script = std::fs::read_to_string(script)?;
            let script = Script::parse(&script, &game::bindings()).map_err(|e| e.to_string())?;
            let mut game = Redraw::new(at)?;
            if finished {
                game.finish();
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
