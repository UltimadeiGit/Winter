//! How long things take. `cargo test --release -p winter-audio --test cost -- --ignored --nocapture`

mod common;

use std::time::{Duration, Instant};

use common::*;

/// 4 tracks of 3 sections of 5 stems, 80 cue pools, a duck, a reverb and a filter.
fn big(rig: &mut Rig) -> Vec<winter_graph::NodeId> {
    let bar = f64::from(SR) * 240.0 / 150.0;
    for i in 0..15 {
        rig.clip(
            &format!("c{i}"),
            &sine(3000 + i * 100, (bar * 8.0) as usize, 0.1),
        );
    }
    rig.clip("hit", &sine(200, 24_000, 0.2));
    let mut stems = Vec::new();
    for _ in 0..4 {
        for s in 0..3 {
            let section = rig.section(8, 150.0);
            if stems.is_empty() {
                rig.link(rig.clock, "Playing", section);
            }
            for i in 0..5 {
                stems.push(rig.stem(&format!("c{}", s * 5 + i), Some(section)));
            }
        }
    }
    let sfx = rig.node("Bus");
    let reverb = rig.node("Reverb");
    rig.link(sfx, "Feeds", reverb);
    rig.link(reverb, "Feeds", rig.master);
    rig.link(sfx, "Ducks", rig.music);
    for _ in 0..80 {
        let pool = rig.node("CuePool");
        let variant = rig.node("Variant");
        rig.set(variant, "clip", "hit");
        rig.link(pool, "HasVariant", variant);
        rig.link(pool, "Feeds", sfx);
    }
    stems
}

#[test]
#[ignore = "a measurement"]
fn of_a_big_graph() {
    let mut rig = Rig::new(150.0);
    let stems = big(&mut rig);
    let listener = rig.node("Listener");
    let pools: Vec<_> = {
        let class = rig.graph.model().nodes.find("CuePool").unwrap();
        rig.graph.nodes_of(class).collect()
    };
    // 12 stems at once.
    for &stem in &stems[5..12] {
        rig.unlink(stem, "InSection");
    }
    let (mut sync, mut render, mut worst) = (Duration::ZERO, Duration::ZERO, Duration::ZERO);
    let ticks = 60 * 60;
    for i in 0..ticks {
        rig.set(listener, "x", f64::from(i) * 0.01);
        if i % 30 == 0 {
            rig.set(
                stems[i as usize / 30 % 5],
                "target",
                f64::from(i % 60) / 60.0 + 0.3,
            );
        }
        if i % 6 == 0 {
            let trigger = rig.node("Trigger");
            rig.link(trigger, "Fires", pools[i as usize % 80]);
        }
        let start = Instant::now();
        rig.conductor.sync(&mut rig.graph, 1.0 / 60.0);
        sync += start.elapsed();
        let start = Instant::now();
        rig.audio.render_offline(800);
        render += start.elapsed();
        worst = worst.max(start.elapsed());
    }
    println!(
        "voices at the end: {}",
        rig.conductor.telemetry().active_voices
    );
    println!("sync: {:?} a tick", sync / ticks);
    println!("render: {:?} for a second of sound", render / (ticks / 60));
    println!("worst 800 frames, which last 16.7 ms: {worst:?}");
}

#[test]
#[ignore = "a measurement"]
fn of_resampling_a_minute_of_stereo() {
    let samples = sine(6000, 44_100 * 60, 0.5);
    let clip = winter_audio::Clip::from_stereo(44_100, &samples, &samples);
    let start = Instant::now();
    let other = clip.resample(48_000);
    println!("{:?}, {} MB", start.elapsed(), other.memory() as f64 / 1e6);
}
