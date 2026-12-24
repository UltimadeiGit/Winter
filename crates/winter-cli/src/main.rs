mod sandbox;
mod test_room;

use std::{path::PathBuf, str::FromStr, sync::Arc, time::Instant};

use glam::Vec3;
use sandbox::Sandbox;
use winter_app::{Config, Game, Live, Script};
use winter_graph::{Engine, Program, syntax};
use winter_render::{Camera, Gpu, Renderer, Settings, View};

const HELP: &str = "\
Winter

  winter play         walk around the test room in a window
  winter run SCRIPT   play a script without a window
  winter check FILE   read a GrGen model or rule file and report mistakes
  winter graph FILE RULE...  apply rules to an empty graph and show what they make
  winter shot         save a picture of the test room
  winter bench        time how long frames take

In the window, click to capture the mouse. WASD moves, Space jumps, and Shift or
a click submerges into snow. Escape lets the mouse go, then closes the window.

Options
  --out PATH         where to save: a file for shot, a folder for run  [winter.png, .]
  --tuning FILE      values for the character     [sandbox/tuning.toml]
  --size WxH         picture size                 [1600x900]
  --eye X,Y,Z        camera position              [8,5.5,9.5]
  --target X,Y,Z     what the camera looks at     [-0.3,0.8,-1.5]
  --show WHAT        final, objects, surfaces or normals
  --supersample N    samples along each side of a pixel  [2]
  --line WIDTH       line thickness at 1080p      [2]
  --frames N         frames to time, or to show before closing
  --seeds N          for graph: start again N times, with other random numbers  [1]";

/// Rules make many small, short-lived allocations, which this is much faster at
/// than the heap Windows provides.
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

type Failure = Box<dyn std::error::Error>;

struct Options {
    script: Option<PathBuf>,
    out: Option<PathBuf>,
    tuning: PathBuf,
    size: (u32, u32),
    camera: Camera,
    settings: Settings,
    frames: Option<u32>,
}

fn main() {
    if let Err(e) = run(std::env::args().skip(1)) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run(mut args: impl Iterator<Item = String>) -> Result<(), Failure> {
    let command = args.next().unwrap_or_default();
    if matches!(command.as_str(), "" | "help" | "--help" | "-h") {
        println!("{HELP}");
        return Ok(());
    }
    if command == "check" {
        return check(&args.next().ok_or("say which file to check")?);
    }
    if command == "graph" {
        let path = args.next().ok_or("say which file and rules to run")?;
        return graph(&path, args);
    }
    let script = if command == "run" { args.next() } else { None };
    let mut options = parse(args)?;
    options.script = script.map(PathBuf::from);
    match command.as_str() {
        "shot" => shot(&options),
        "play" => play(options),
        "run" => run_script(&options),
        "bench" => bench(&options),
        other => Err(format!("unknown command '{other}'; try 'winter help'").into()),
    }
}

fn parse(mut args: impl Iterator<Item = String>) -> Result<Options, Failure> {
    let mut options = Options {
        script: None,
        out: None,
        tuning: "sandbox/tuning.toml".into(),
        size: (1600, 900),
        camera: Camera::new(Vec3::new(8.0, 5.5, 9.5), Vec3::new(-0.3, 0.8, -1.5)),
        settings: Settings::default(),
        frames: None,
    };
    while let Some(flag) = args.next() {
        let value = args.next().ok_or_else(|| format!("{flag} needs a value"))?;
        match flag.as_str() {
            "--out" => options.out = Some(value.into()),
            "--tuning" => options.tuning = value.into(),
            "--size" => {
                let [w, h] = numbers(&flag, &value, 'x')?;
                if w == 0 || h == 0 {
                    return Err("--size must be at least 1x1".into());
                }
                options.size = (w, h);
            }
            "--eye" => options.camera.eye = Vec3::from(numbers(&flag, &value, ',')?),
            "--target" => options.camera.target = Vec3::from(numbers(&flag, &value, ',')?),
            "--show" => {
                options.settings.view = match value.as_str() {
                    "final" => View::Final,
                    "objects" => View::Objects,
                    "surfaces" => View::Surfaces,
                    "normals" => View::Normals,
                    _ => return Err(format!("--show cannot be '{value}'").into()),
                }
            }
            "--supersample" => [options.settings.supersample] = numbers(&flag, &value, ',')?,
            "--line" => [options.settings.line_width] = numbers(&flag, &value, ',')?,
            "--frames" => options.frames = Some(numbers::<_, 1>(&flag, &value, ',')?[0]),
            _ => return Err(format!("unknown option '{flag}'; try 'winter help'").into()),
        }
    }
    Ok(options)
}

fn numbers<T: FromStr, const N: usize>(
    flag: &str,
    value: &str,
    separator: char,
) -> Result<[T; N], Failure> {
    let parsed: Option<Vec<T>> = value
        .split(separator)
        .map(|v| v.trim().parse().ok())
        .collect();
    parsed
        .and_then(|v| v.try_into().ok())
        .ok_or_else(|| format!("{flag} cannot be '{value}'").into())
}

fn check(path: &str) -> Result<(), Failure> {
    let rules = syntax::load(path)?;
    let program = Program::new(&rules)?;
    let model = program.model();
    println!(
        "{path}: {} classes, {} enums, {} rules, {} subpatterns, {} functions, {} procedures, {} globals",
        rules.model.classes.len(),
        model.enums.len(),
        rules.rules.len(),
        rules.subpatterns.len(),
        rules.functions.len(),
        rules.procedures.len(),
        rules.globals.len(),
    );
    Ok(())
}

/// Applies rules one after another, starting again for each seed.
fn graph(path: &str, mut args: impl Iterator<Item = String>) -> Result<(), Failure> {
    let mut seeds = 1..=1;
    let mut rules = Vec::new();
    while let Some(flag) = args.next() {
        if !flag.starts_with("--") {
            rules.push(flag);
            continue;
        }
        let value = args.next().ok_or_else(|| format!("{flag} needs a value"))?;
        match flag.as_str() {
            "--seeds" => seeds = 1..=numbers::<u64, 1>(&flag, &value, ',')?[0],
            _ => return Err(format!("unknown option '{flag}'").into()),
        }
    }
    let program = Arc::new(Program::new(&syntax::load(path)?)?);
    let mut engine = Engine::new(program.clone());
    for seed in seeds {
        let mut graph = program.new_graph();
        graph.seed(seed);
        for rule in &rules {
            let start = Instant::now();
            let matched = engine.apply(&mut graph, rule, &[])?.is_some();
            let taken = start.elapsed().as_secs_f64() * 1000.0;
            print!("{}", std::mem::take(&mut engine.output));
            println!(
                "seed {seed}: {rule} {} in {taken:.2} ms, {} nodes, {} edges",
                if matched { "applied" } else { "no match" },
                graph.node_count(),
                graph.edge_count()
            );
        }
        let model = program.model();
        let mut made: Vec<String> = Vec::new();
        let of_class = |classes: &winter_graph::Classes,
                        count: &dyn Fn(winter_graph::TypeId) -> usize| {
            let counts = classes
                .iter()
                .map(|(id, class)| (class.name.clone(), count(id)));
            counts
                .filter(|(_, n)| *n > 0)
                .map(|(name, n)| format!("{name} {n}"))
                .collect::<Vec<_>>()
        };
        made.extend(of_class(&model.nodes, &|c| graph.exactly_nodes(c)));
        made.extend(of_class(&model.edges, &|c| graph.exactly_edges(c)));
        println!("  {}", made.join(", "));
    }
    Ok(())
}

fn play(options: Options) -> Result<(), Failure> {
    let config = Config {
        render: options.settings,
        frames: options.frames,
        ..Config::default()
    };
    winter_app::run_window(Sandbox::new(Live::load(options.tuning)?), config)
}

fn run_script(options: &Options) -> Result<(), Failure> {
    let path = options.script.as_ref().ok_or("say which script to run")?;
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let mut game = Sandbox::new(Live::load(&options.tuning)?);
    let script = Script::parse(&text, &game.bindings())?;
    let folder = options.out.clone().unwrap_or_else(|| ".".into());
    std::fs::create_dir_all(&folder)?;
    let config = Config {
        render: options.settings,
        size: options.size,
        ..Config::default()
    };
    winter_app::run_script(&mut game, &script, &folder, &config)?;
    println!("after {} ticks: {}", script.end(), game.describe());
    Ok(())
}

fn shot(options: &Options) -> Result<(), Failure> {
    let gpu = Gpu::headless()?;
    let mut renderer = Renderer::for_images(&gpu, &test_room::build().scene);
    renderer.settings = options.settings;
    let out = options.out.clone().unwrap_or_else(|| "winter.png".into());
    renderer
        .capture(&gpu, &options.camera, options.size)?
        .save_png(&out)?;
    println!("saved {} using {}", out.display(), gpu.describe());
    Ok(())
}

fn bench(options: &Options) -> Result<(), Failure> {
    let gpu = Gpu::headless()?;
    let mut renderer = Renderer::for_images(&gpu, &test_room::build().scene);
    renderer.settings = options.settings;
    let mut times = renderer.time_frames(
        &gpu,
        &options.camera,
        options.size,
        options.frames.unwrap_or(500),
    )?;
    times.sort();
    let at = |fraction: f32| {
        times[((times.len() - 1) as f32 * fraction) as usize].as_secs_f64() * 1000.0
    };
    println!(
        "{} at {}x{}, {} frames",
        gpu.describe(),
        options.size.0,
        options.size.1,
        times.len()
    );
    println!(
        "median {:.2} ms, 99th percentile {:.2} ms",
        at(0.5),
        at(0.99)
    );
    Ok(())
}
