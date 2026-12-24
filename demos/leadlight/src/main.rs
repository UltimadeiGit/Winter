//! A stained-glass window that has gone dark, and the piece of it that is you.

mod game;
mod glaze;
mod picture;
mod world;

use std::path::Path;

use winter::{
    app::{Config, Script, run_script, run_window},
    render::Settings,
};

use game::Leadlight;
use world::Failure;

const HELP: &str = "\
The night has got into a stained-glass window. You are a piece of its glass, and
can go wherever the glass is your colour. Bring each dark shape the colour it
waits for, and the light comes back.

                        Keyboard and mouse    Gamepad (PlayStation / Xbox)
  Move                  W A S D               left stick
  Melt the lead ahead   Space or left click   cross / A
  Crack the glass       E or right click      square / X
  Let your pane fall    Q or middle click     triangle / Y
  See the whole window  hold Tab              hold a left shoulder button
  Start again           R                     options / menu

  Melting mixes two colours: red and yellow are orange, yellow and blue are green,
  blue and red are violet. A crack undoes a mixture: step to the side you want.
  When your pane falls, you are clear, and the next colour you melt into is yours.

  leadlight                      play
  leadlight run SCRIPT FOLDER    play a script, saving its pictures in a folder

  --frames N    close after this many frames";

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

pub fn config(frames: Option<u32>) -> Config {
    Config {
        title: "Leadlight".into(),
        size: (1600, 900),
        render: Settings {
            finish: Some(include_str!("finish.wgsl")),
            ..Settings::default()
        },
        frames,
        ..Config::default()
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
                return Err(format!("unknown option '{word}'; try 'leadlight help'").into());
            }
            _ => words.push(word),
        }
    }
    let config = config(frames);
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match words[..] {
        [] => {
            println!("{HELP}");
            run_window(Leadlight::new()?, config).map_err(|e| e.to_string().into())
        }
        ["run", script, folder] => {
            let script = std::fs::read_to_string(script)?;
            let script = Script::parse(&script, &game::bindings()).map_err(|e| e.to_string())?;
            let mut game = Leadlight::new()?;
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
