//! A world on a sheet of paper, which you fold to get from place to place.

mod crane;
mod game;
mod pages;
mod play;
mod shapes;
mod sheet;
mod world;

use std::{
    path::Path,
    time::{Duration, Instant},
};

use winter::{
    app::{Bindings, Config, Game, Script, Tick, run_script, run_window},
    render::{Camera, Scene, Settings},
};

use game::Crease;
use world::Failure;

const HELP: &str = "\
The world is a sheet of paper. Fold it along its creases, so that places far apart
touch, and walk from one to the other. Wake the red crane on each of four pages.

                        Keyboard and mouse     Gamepad (PlayStation / Xbox)
  Walk, look around     W A S D, mouse         sticks
  Fold                  Space or left click    cross / A
  Unfold                Q or right click       circle / B
  Choose the crease     E and F                R1 and L1
  Ask what to do        H                      triangle / Y
  Start the page again  R                      options / menu

The far side of the crease folds over to yours. If you stand on a flap when it is
unfolded, you stay, and the world turns over under you.

  crease                      play
  crease run SCRIPT FOLDER    play a script, saving its pictures in a folder
  crease script FILE          write a script that plays the game to its end

  --page N      begin at page 1 to 4
  --whole N     begin with the last folds, at fold 0 to 4
  --frames N    close after this many frames, and say how long they took";

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Failure> {
    let mut words = Vec::new();
    let (mut frames, mut page, mut whole) = (None, 1usize, None);
    let mut args = std::env::args().skip(1);
    while let Some(word) = args.next() {
        let mut value = || args.next().ok_or(format!("{word} needs a value"));
        match word.as_str() {
            "--page" => page = value()?.parse()?,
            "--whole" => whole = Some(value()?.parse::<usize>()?.min(4)),
            "--frames" => frames = Some(value()?.parse()?),
            _ if word.starts_with("--") && word != "--help" => {
                return Err(format!("unknown option '{word}'; try 'crease help'").into());
            }
            _ => words.push(word),
        }
    }
    let config = Config {
        title: "Crease".into(),
        size: (1600, 900),
        render: Settings {
            surface: Some(include_str!("surface.wgsl")),
            finish: Some(include_str!("finish.wgsl")),
            ..Settings::default()
        },
        frames,
        ..Config::default()
    };
    let mut game = Crease::new(page.saturating_sub(1))?;
    if let Some(step) = whole {
        game.skip(step);
    }
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match words[..] {
        [] => {
            println!("{HELP}");
            let result = match frames {
                Some(count) => run_window(Timed::new(game, count), config),
                None => run_window(game, config),
            };
            result.map_err(|e| e.to_string().into())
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
        ["script", path] => {
            let script = play::play(&mut game)?;
            std::fs::write(path, script)?;
            println!("{}", game.describe());
            Ok(())
        }
        _ => {
            println!("{HELP}");
            Ok(())
        }
    }
}

/// Plays a game for some frames, and says how long they took.
struct Timed {
    game: Crease,
    count: usize,
    last: Option<Instant>,
    frames: Vec<Duration>,
    /// The part of each frame that the game itself took.
    work: Vec<Duration>,
    ticks: Duration,
}

impl Timed {
    fn new(game: Crease, count: u32) -> Self {
        Self {
            game,
            count: count as usize,
            last: None,
            frames: Vec::new(),
            work: Vec::new(),
            ticks: Duration::ZERO,
        }
    }
}

impl Game for Timed {
    fn bindings(&self) -> Bindings {
        self.game.bindings()
    }

    fn tick(&mut self, tick: &Tick) {
        let start = Instant::now();
        self.game.tick(tick);
        self.ticks += start.elapsed();
    }

    fn view(&mut self, blend: f32) -> (&Scene, Camera) {
        let start = Instant::now();
        if let Some(last) = self.last.replace(start) {
            self.frames.push(start - last);
        }
        // The first frames wait for the window to open.
        if self.frames.len() + 2 == self.count && self.count > 60 {
            for (what, times) in [("frame", &mut self.frames), ("game", &mut self.work)] {
                let mut times = times.split_off(40);
                times.sort();
                let at = |part: usize| times[(times.len() - 1) * part / 100].as_secs_f64() * 1e3;
                println!(
                    "{what}: median {:.2} ms, 99% {:.2} ms, worst {:.2} ms",
                    at(50),
                    at(99),
                    at(100)
                );
            }
        }
        let view = self.game.view(blend);
        self.work
            .push(start.elapsed() + std::mem::take(&mut self.ticks));
        view
    }
}
