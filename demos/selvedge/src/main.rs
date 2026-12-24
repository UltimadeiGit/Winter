//! A land made of one long thread, which can be pulled out and knitted up again.

mod game;
mod label;
mod land;
mod look;
mod world;

use std::path::Path;

use winter::{
    app::{Config, Script, run_script, run_window},
    render::Settings,
};

use game::Selvedge;
use world::Failure;

const HELP: &str = "\
The land is knitted. Pull a loose end and it runs, stitch by stitch, and the yarn
is yours. Knit it in somewhere else. Get to the last loose end, in the east.

                        Keyboard and mouse    Gamepad (PlayStation / Xbox)
  Walk                  W A S D               left stick
  Hop                   Space                 cross / A
  Pull a loose end      hold Q or left click  hold square / X, or L2
  Knit from an edge     hold E or right click hold triangle / Y, or R2
  Change the pattern    Tab or Shift          R1 and L1, or the d-pad
  Baa                   F                     circle / B
  Look about            mouse                 right stick
  Start again           Backspace             options / menu

  selvedge                      play
  selvedge run SCRIPT FOLDER    play a script, saving its pictures in a folder

  --at X        begin that far along, with what can be found on the way there
  --end         begin with the last pull, and let it play by itself
  --frames N    close after this many frames, and say how long they took";

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Failure> {
    let mut words = Vec::new();
    let (mut at, mut frames, mut end) = (None, None, false);
    let mut args = std::env::args().skip(1);
    while let Some(word) = args.next() {
        let mut value = || args.next().ok_or(format!("{word} needs a value"));
        match word.as_str() {
            "--at" => at = Some(value()?.parse()?),
            "--frames" => frames = Some(value()?.parse()?),
            "--end" => end = true,
            _ if word.starts_with("--") && word != "--help" => {
                return Err(format!("unknown option '{word}'; try 'selvedge help'").into());
            }
            _ => words.push(word),
        }
    }
    let start = || -> Result<Selvedge, Failure> {
        let mut game = Selvedge::new(if end { Some(land::END.x - 1.0) } else { at })?;
        if end {
            game.alone = true;
            game.begin_the_end();
        }
        Ok(game)
    };
    let config = Config {
        title: "Selvedge".into(),
        size: (1600, 900),
        render: Settings {
            finish: Some(include_str!("wool.wgsl")),
            ..Settings::default()
        },
        frames,
        ..Config::default()
    };
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match words[..] {
        [] => {
            println!("{HELP}");
            let mut game = start()?;
            game.timed = frames.is_some();
            run_window(game, config).map_err(|e| e.to_string().into())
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
