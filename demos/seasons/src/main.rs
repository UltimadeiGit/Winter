mod world;

use std::time::Instant;

use world::{TICK, World};

/// The simulation makes many small, short-lived allocations, which this is much
/// faster at than the heap Windows provides.
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

type Failure = Box<dyn std::error::Error + Send + Sync>;

fn main() -> Result<(), Failure> {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("years") => {
            let years = args.next().map_or(Ok(2.0), |n| n.parse())?;
            report(years)
        }
        _ => Err("try 'seasons years 2'".into()),
    }
}

/// Lets years pass with nobody there, and says what happened in them.
fn report(years: f64) -> Result<(), Failure> {
    let seconds = 240.0;
    let mut world = World::new(seconds)?;
    let names = world.names.clone();
    println!(
        "{} plots, {} seams",
        world.graph.exactly_nodes(names.plot),
        world.graph.exactly_edges(names.joined)
    );
    println!(" year  rift fold  rooted float parts bulbs seeds |  sky  mirror level  water heat  sunk | ms/tick");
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
