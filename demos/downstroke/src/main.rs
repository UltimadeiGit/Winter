//! A handscroll painted by walking along it. Every stroke of the brush is the
//! start symbol of a graph grammar.

mod brush;
mod draw;
mod game;
mod gesture;
mod letters;
mod world;

use std::{
    path::Path,
    time::{Duration, Instant},
};

use winter::{
    app::{Bindings, Config, Game, Script, Tick, run_script, run_window},
    render::{Camera, Scene, Settings},
};

use game::Downstroke;
use world::Failure;

const HELP: &str = "\
A brushstroke is a seed. Paint, let go, and it grows by itself: an upward stroke
is bamboo, a tall jagged one a mountain, a low wave a river, a closed circle a
moon or a stone. Walk along the scroll by painting the way ahead. It is read from
right to left, as handscrolls are, so the journey goes to the left.

                        Gamepad (PlayStation / Xbox)    Keyboard and mouse
  Walk                  left stick                      A D or arrows
  Up or down a fork     left stick up or down           W S or arrows
  Move the brush        right stick                     mouse
  Paint, let go to plant  hold R2 / RT, R1 or cross / A   left button or Space
  Wash a stroke away    square / X                      right button or Q
  A new scroll          hold options / menu             hold R

  downstroke                      play
  downstroke run SCRIPT FOLDER    play a script, saving its pictures in a folder
  downstroke after SCRIPT         play on from where a script ends

  --at X        where along the scroll to begin, from 0 to 130
  --seed N      which scroll
  --frames N    close after this many frames, and say how fast they were";

/// Plays the game, and says how fast the frames were once it is closed.
struct Timed {
    game: Downstroke,
    last: Option<Instant>,
    /// In milliseconds.
    frames: Vec<f32>,
    busy: Duration,
}

impl Game for Timed {
    fn bindings(&self) -> Bindings {
        self.game.bindings()
    }

    fn tick(&mut self, tick: &Tick) {
        let start = Instant::now();
        self.game.tick(tick);
        self.busy += start.elapsed();
    }

    fn view(&mut self, blend: f32) -> (&Scene, Camera) {
        let start = Instant::now();
        if let Some(last) = self.last.replace(start) {
            self.frames.push((start - last).as_secs_f32() * 1000.0);
        }
        let view = self.game.view(blend);
        self.busy += start.elapsed();
        view
    }
}

impl Drop for Timed {
    fn drop(&mut self) {
        // While a window opens, nothing is even.
        let mut times = self.frames.split_off(self.frames.len().min(60));
        times.sort_by(f32::total_cmp);
        let Some(&middle) = times.get(times.len() / 2) else {
            return;
        };
        println!(
            "half of the frames took under {middle:.2} ms, and 99 in 100 under {:.2}. \
             The game itself took {:.2} of that",
            times[times.len() * 99 / 100],
            self.busy.as_secs_f32() * 1000.0 / (times.len() + 60) as f32
        );
    }
}

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

pub fn look() -> Config {
    Config {
        title: "Downstroke".into(),
        size: (1600, 900),
        render: Settings {
            finish: Some(include_str!("finish.wgsl")),
            ..Settings::default()
        },
        ..Config::default()
    }
}

fn run() -> Result<(), Failure> {
    let mut words = Vec::new();
    let (mut frames, mut at, mut seed) = (None, None, 1);
    let mut args = std::env::args().skip(1);
    while let Some(word) = args.next() {
        let mut value = || args.next().ok_or(format!("{word} needs a value"));
        match word.as_str() {
            "--at" => at = Some(value()?.parse()?),
            "--seed" => seed = value()?.parse()?,
            "--frames" => frames = Some(value()?.parse()?),
            _ if word.starts_with("--") && word != "--help" => {
                return Err(format!("unknown option '{word}'; try 'downstroke help'").into());
            }
            _ => words.push(word),
        }
    }
    let config = Config { frames, ..look() };
    let begin = || -> Result<Downstroke, Failure> {
        let mut game = Downstroke::new(seed)?;
        if let Some(at) = at {
            game.begin_at(at);
        }
        Ok(game)
    };
    let play = |game: Downstroke| -> Result<(), Failure> {
        let done = if frames.is_some() {
            let (last, frames, busy) = (None, Vec::new(), Duration::ZERO);
            run_window(
                Timed {
                    game,
                    last,
                    frames,
                    busy,
                },
                config.clone(),
            )
        } else {
            run_window(game, config.clone())
        };
        done.map_err(|e| e.to_string().into())
    };
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match words[..] {
        [] => {
            println!("{HELP}");
            let game = begin()?;
            play(game)
        }
        ["after", script] => {
            let mut game = begin()?;
            game.patient = true;
            // Its pictures are for `run`.
            let script = std::fs::read_to_string(script)?;
            let lines = script.lines().filter(|l| !l.contains(" shot "));
            let script = lines.collect::<Vec<_>>().join("\n");
            let script = Script::parse(&script, &game::bindings()).map_err(|e| e.to_string())?;
            run_script(&mut game, &script, Path::new("."), &config).map_err(|e| e.to_string())?;
            game.patient = false;
            play(game)
        }
        ["run", script, folder] => {
            let script = std::fs::read_to_string(script)?;
            let script = Script::parse(&script, &game::bindings()).map_err(|e| e.to_string())?;
            let mut game = begin()?;
            game.patient = true;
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
