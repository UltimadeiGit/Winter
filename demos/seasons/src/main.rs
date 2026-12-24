//! A small island whose year is simulated by graph rewriting.

mod flow;
mod game;
mod land;
mod look;
mod web;
mod world;

use std::{
    path::{Path, PathBuf},
    time::Instant,
};

use winter::{
    app::{Config, Live, Script, run_script, run_window},
    render::Settings,
};

use game::Seasons;
use world::{TICK, World};

const HELP: &str = "\
An island where spring lifts plants off the ground, summer folds places
together, autumn breaks the land apart, and winter lays down a mirror that shows
what is to come. Nothing here is scripted: it is all rules applied to a graph,
and what you move, plant or pick changes what happens next.

                      Keyboard and mouse    Gamepad
  Walk                W A S D               left stick
  Look                mouse                 right stick
  Jump                Space                 bottom button (A)
  Take or put a lamp  E or left click       left button (X)
  Gather seeds        Q                     top button (Y)
  Plant a seed        F                     right button (B)
  Hurry time along    hold T                hold a right shoulder button
  See the graph       G                     view button (left of the middle)

The graph view shows every node and edge. Whatever a rule has just made flashes.
  Nodes  plots in their season's colour; purple plants, green stems and tips,
         pink bulbs; lamps and seeds are yellow
  Edges  seams go from blue to orange as they strain, and are red once broken;
         thick gold folds; brown roots, cyan tethers; faint purple lines from
         each part to its plant

Click to capture the mouse. Escape lets it go, then closes the window.

  seasons                      play
  seasons run SCRIPT FOLDER    play a script, saving its pictures in a folder
  seasons years N              let years pass with nobody there, and report

  --year Y      when to begin, in years: 0.375 is the middle of summer  [0.05]
  --length S    how long a year is, in seconds                         [240]
  --size WxH    how large the window or pictures are                   [1600x900]
  --at X,Z,DEG  where to begin, and which way to look
  --view graph  begin in the graph view
  --frames N    close after this many frames";

/// The simulation makes many small, short-lived allocations, which this is much
/// faster at than the heap Windows provides.
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

type Failure = Box<dyn std::error::Error + Send + Sync>;

struct Options {
    words: Vec<String>,
    year: f64,
    length: f64,
    size: (u32, u32),
    frames: Option<u32>,
    at: Option<[f32; 3]>,
    graph: bool,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Failure> {
    let options = parse(std::env::args().skip(1))?;
    let words: Vec<&str> = options.words.iter().map(String::as_str).collect();
    let config = Config {
        title: "Seasons".into(),
        size: options.size,
        render: Settings {
            fog_distance: 95.0,
            ..Settings::default()
        },
        frames: options.frames,
        ..Config::default()
    };
    match words[..] {
        [] => {
            println!("{HELP}");
            let game = begin(&options, false)?;
            run_window(game, config).map_err(|e| e.to_string().into())
        }
        ["run", script, folder] => {
            let script = std::fs::read_to_string(script)?;
            let script = Script::parse(&script, &game::bindings()).map_err(|e| e.to_string())?;
            let mut game = begin(&options, true)?;
            std::fs::create_dir_all(folder)?;
            run_script(&mut game, &script, Path::new(folder), &config)
                .map_err(|e| e.to_string())?;
            println!("{}", game.describe());
            Ok(())
        }
        ["years", years] => report(years.parse()?, options.length),
        ["help"] => {
            println!("{HELP}");
            Ok(())
        }
        _ => Err("that is not something this can do; see 'seasons help'".into()),
    }
}

fn parse(mut args: impl Iterator<Item = String>) -> Result<Options, Failure> {
    let mut options = Options {
        words: Vec::new(),
        year: 0.05,
        length: 240.0,
        size: (1600, 900),
        frames: None,
        at: None,
        graph: false,
    };
    while let Some(word) = args.next() {
        if !word.starts_with("--") {
            options.words.push(word);
            continue;
        }
        let value = args.next().ok_or(format!("{word} needs a value"))?;
        match word.as_str() {
            "--year" => options.year = value.parse()?,
            "--length" => options.length = value.parse()?,
            "--frames" => options.frames = Some(value.parse()?),
            "--view" => {
                options.graph = match value.as_str() {
                    "graph" => true,
                    "world" => false,
                    _ => return Err("the views are graph and world".into()),
                }
            }
            "--at" => {
                let numbers: Result<Vec<f32>, _> = value.split(',').map(str::parse).collect();
                options.at = Some(
                    numbers?
                        .try_into()
                        .map_err(|_| "--at needs three numbers")?,
                );
            }
            "--size" => {
                let (w, h) = value.split_once('x').ok_or("sizes look like 1600x900")?;
                options.size = (w.parse()?, h.parse()?);
            }
            _ => return Err(format!("there is no option {word}").into()),
        }
    }
    if options.length < 10.0 {
        return Err("a year has to last at least 10 seconds".into());
    }
    Ok(options)
}

/// The game at the time of year asked for.
fn begin(options: &Options, patient: bool) -> Result<Seasons, Failure> {
    let mut world = World::new(options.length)?;
    let start = world
        .standing()
        .expect("the island says where the player is");
    world.leave();
    while world.year() < options.year {
        world.tick()?;
    }
    world.act("Stand", &[start.into()])?;
    let tuning = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/tuning.toml"));
    let tuning = Live::load(tuning).map_err(|e| e.to_string())?;
    let mut game = Seasons::new(world, options.length, tuning, patient);
    if let Some([x, z, degrees]) = options.at {
        game.place(x, z, degrees.to_radians());
    }
    if options.graph {
        game.toggle_graph();
    }
    Ok(game)
}

/// Lets years pass with nobody there, and says what happened in them.
fn report(years: f64, seconds: f64) -> Result<(), Failure> {
    let mut world = World::new(seconds)?;
    world.leave();
    let names = world.names.clone();
    println!(
        "{} plots, {} seams",
        world.graph.exactly_nodes(names.plot),
        world.graph.exactly_edges(names.joined)
    );
    println!(
        " year  rift fold  rooted float parts bulbs seeds |  sky  mirror level  water heat  sunk | ms/tick"
    );
    let ticks = (years * seconds / TICK) as usize;
    let every = (seconds / TICK / 16.0) as usize;
    let (mut spent, mut slowest) = (0.0f64, 0.0f64);
    for tick in 1..=ticks {
        let start = Instant::now();
        world.tick()?;
        let took = start.elapsed().as_secs_f64() * 1000.0;
        spent += took;
        slowest = slowest.max(took);
        if tick % every == 0 {
            let graph = &world.graph;
            let plots: Vec<_> = graph.nodes_of(names.plot).collect();
            let mean = |name: &str| {
                let all = plots.iter().map(|&p| names.of(graph, p, name));
                all.sum::<f64>() / plots.len() as f64
            };
            let sunk = plots.iter().filter(|&&p| names.of(graph, p, "sink") > 0.2);
            println!(
                "{:5.2} {:5} {:4} {:7} {:5} {:5} {:5} {:5} | {:5.0} {:6.0} {:5.2} {:6.2} {:5.2} {:4} | {:.2} (most {:.2})",
                world.year(),
                graph.exactly_edges(names.rift),
                graph.exactly_edges(names.fold),
                graph.exactly_edges(names.rooted),
                graph.exactly_edges(names.tether),
                graph.exactly_edges(names.of),
                graph.exactly_nodes(names.bulb),
                graph.exactly_nodes(names.seed),
                world.global("sky"),
                world.global("mirror"),
                world.global("level"),
                mean("water"),
                mean("heat"),
                sunk.count(),
                spent / every as f64,
                slowest
            );
            (spent, slowest) = (0.0, 0.0);
        }
    }
    Ok(())
}
