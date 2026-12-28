//! What music needs: stems that stay together, sections that change on the beat, and no clicks.

mod common;

use common::*;

const BAR: usize = 96_000;

fn first(bpm: f64, bar: usize) -> usize {
    (bar as f64 * 4.0 * 60.0 / bpm * f64::from(SR) - 1e-4).ceil() as usize
}

#[test]
fn stems_of_slightly_wrong_lengths_stay_on_the_grid() {
    // At this tempo a bar is 118 388.2 frames.
    let bpm = 97.307;
    let mut rig = Rig::new(bpm);
    let four = first(bpm, 4);
    rig.clip("short", &click(four - 700, 0.4));
    rig.clip("long", &click(four + 700, 0.4));
    rig.clip("two", &click(first(bpm, 2), 0.1));
    let section = rig.section(4, 0.0);
    rig.link(rig.clock, "Playing", section);
    rig.stem("short", Some(section));
    rig.stem("long", Some(section));
    rig.stem("two", None);
    let late = rig.audio.latency_frames();
    let sound = rig.play(400.0);
    let both: Vec<usize> = hits(&sound, 0.85);
    assert!(both.len() >= 40);
    for (n, at) in both.iter().enumerate() {
        assert_eq!(at - late, first(bpm, n * 4), "round {n}");
    }
    let one = hits(&sound, 0.05);
    assert_eq!(one.len(), both.len() * 2);
    assert_eq!(one[79] - late, first(bpm, 79 * 2));
}

#[test]
fn a_loop_without_a_seam_is_heard_without_one() {
    let mut rig = Rig::new(120.0);
    rig.clip("a", &sine(500, BAR, 0.5));
    rig.stem("a", None);
    let sound = rig.play(9.0);
    let step = std::f32::consts::TAU * 500.0 / BAR as f32 * 0.5;
    assert!(largest_step(&sound[1000..]) < step * 1.02);
}

#[test]
fn what_is_longer_than_its_loop_rings_over_the_next_round() {
    let mut rig = Rig::new(120.0);
    let mut samples = click(BAR + 40_000, 0.5);
    samples[BAR + 1000] = 0.3;
    rig.clip("a", &samples);
    let stem = rig.stem("a", None);
    rig.set(stem, "loop_bars", 1);
    let late = rig.audio.latency_frames();
    let sound = rig.play(5.0);
    let at: Vec<usize> = hits(&sound, 0.2).iter().map(|h| h - late).collect();
    assert_eq!(at, [0, BAR, BAR + 1000, 2 * BAR, 2 * BAR + 1000]);
}

/// Two sections of two bars, with clips that tell them apart.
fn two_sections(rig: &mut Rig) -> [winter_graph::NodeId; 2] {
    rig.clip("a", &sine(1000, 2 * BAR, 0.2));
    rig.clip("b", &click(BAR, 0.6));
    rig.clip("fill", &click(100, 0.3));
    let a = rig.section(2, 0.0);
    let b = rig.section(2, 240.0);
    rig.stem("a", Some(a));
    rig.stem("b", Some(b));
    rig.link(rig.clock, "Playing", a);
    let change = rig.link(a, "Transition", b);
    let class = rig.graph.edge_class(change);
    let slot = rig.graph.model().edges[class].slot("stinger").unwrap();
    *rig.graph.edge_value_mut(change, slot) = "fill".into();
    [a, b]
}

#[test]
fn a_queued_section_lands_with_its_stinger_on_the_bar() {
    let mut rig = Rig::new(120.0);
    let [a, b] = two_sections(&mut rig);
    let late = rig.audio.latency_frames();
    let mut sound = rig.play(1.0);
    rig.link(rig.clock, "Queued", b);
    sound.extend(rig.play(1.5));
    assert_eq!(rig.target(rig.clock, "Playing"), Some(b));
    assert_eq!(rig.target(rig.clock, "Queued"), None);
    assert_eq!(rig.number(rig.clock, "tempo"), 240.0);
    // Both at once: the first frame of section b, and the stinger.
    assert_eq!(hits(&sound, 0.8), [BAR + late]);

    // Back in a, which has no tempo of its own, the group's counts again.
    rig.link(rig.clock, "Queued", a);
    rig.play(2.0);
    assert_eq!(rig.target(rig.clock, "Playing"), Some(a));
    assert_eq!(rig.number(rig.clock, "tempo"), 120.0);
}

#[test]
fn a_queued_section_can_be_cancelled_or_replaced() {
    let mut rig = Rig::new(120.0);
    let [a, b] = two_sections(&mut rig);
    let c = rig.section(1, 0.0);
    rig.play(0.5);
    rig.link(rig.clock, "Queued", b);
    rig.play(0.5);
    rig.unlink(rig.clock, "Queued");
    rig.play(1.5);
    assert_eq!(rig.target(rig.clock, "Playing"), Some(a));
    rig.link(rig.clock, "Queued", b);
    rig.play(0.5);
    rig.unlink(rig.clock, "Queued");
    rig.link(rig.clock, "Queued", c);
    rig.play(1.5);
    assert_eq!(rig.target(rig.clock, "Playing"), Some(c));
}

#[test]
fn a_section_that_lands_between_two_looks_lands_once() {
    let mut rig = Rig::new(120.0);
    let [_, b] = two_sections(&mut rig);
    let c = rig.section(1, 0.0);
    rig.play(1.0);
    rig.link(rig.clock, "Queued", b);
    let mut landed = 0;
    for i in 0..240 {
        // As with a device: the game writes, and only then does the callback render, so the graph
        // that arrives after the landing was read before it.
        rig.set(rig.music, "target", 1.0 - f64::from(i % 2) * 0.01);
        rig.conductor.sync(&mut rig.graph, 1.0 / 60.0);
        landed += rig.conductor.telemetry().completed_transitions.len();
        rig.audio.render_seconds(1.0 / 60.0);
        if landed == 1 && rig.target(rig.clock, "Queued").is_none() && i < 100 {
            // Asked for in the same tick in which b was seen to land.
            rig.link(rig.clock, "Queued", c);
        }
    }
    assert_eq!(landed, 2);
    assert_eq!(rig.target(rig.clock, "Playing"), Some(c));
}

#[test]
fn stems_and_triggers_can_wait_for_the_clock() {
    let mut rig = Rig::new(120.0);
    rig.clip("beats", &vec![0.2; BAR]);
    rig.clip("hit", &click(100, 0.6));
    let stem = rig.stem("beats", None);
    rig.set(stem, "target", 0.0);
    rig.set(stem, "fade", 0.0);
    let bar = rig.quantize("BAR");
    rig.set(stem, "quantize", bar);
    let late = rig.audio.latency_frames();
    let mut sound = rig.play(0.7);
    rig.set(stem, "target", 1.0);
    let trigger = rig.node("Trigger");
    rig.set(trigger, "clip", "hit");
    let beat = rig.quantize("BEAT");
    rig.set(trigger, "quantize", beat);
    rig.link(trigger, "Fires", rig.music);
    sound.extend(rig.play(2.0));
    assert!(!rig.graph.has_node(trigger));
    assert_eq!(hits(&sound, 0.5), [BAR / 2 + late]);
    let quiet = &sound[BAR / 2 + late + 1..BAR + late];
    assert_eq!(peak(quiet), 0.0);
    assert!(sound[BAR + late + 300] > 0.19);
}

/// Plays a low, seamless tone through `change`, and returns the largest step after it.
fn step_after(change: impl FnOnce(&mut Rig, winter_graph::NodeId)) -> (f32, f32) {
    let mut rig = Rig::new(120.0);
    rig.clip("tone", &sine(200, BAR, 0.5));
    let stem = rig.stem("tone", None);
    let mut before = rig.play(0.25);
    // A quarter of a wave further, at the top of it.
    before.extend(rig.audio.render_offline(120).chunks(2).map(|s| s[0]));
    let usual = largest_step(&before[500..]);
    change(&mut rig, stem);
    before.extend(rig.play(0.5));
    (largest_step(&before[500..]), usual)
}

#[test]
fn changes_do_not_click() {
    type Change = Box<dyn FnOnce(&mut Rig, winter_graph::NodeId)>;
    let changes: Vec<(&str, Change)> = vec![
        (
            "no fade",
            Box::new(|r, s| {
                r.set(s, "fade", 0.0);
                r.set(s, "target", 0.0);
            }),
        ),
        ("mute", Box::new(|r, _| r.set(r.music, "muted", true))),
        (
            "stop the clock",
            Box::new(|r, _| r.set(r.clock, "playing", false)),
        ),
        ("delete the stem", Box::new(|r, s| r.graph.delete_node(s))),
        (
            "delete the bus",
            Box::new(|r, _| r.graph.delete_node(r.music)),
        ),
        (
            "delete the group",
            Box::new(|r, _| r.graph.delete_node(r.clock)),
        ),
        (
            "unload the clip",
            Box::new(|r, _| assert!(r.audio.unload_clip("tone"))),
        ),
        (
            "another tempo",
            Box::new(|r, _| r.set(r.clock, "bpm", 133.0)),
        ),
        (
            "another meter",
            Box::new(|r, _| r.set(r.clock, "beats_per_bar", 3)),
        ),
        (
            "a filter",
            Box::new(|r, _| {
                r.unlink(r.music, "Feeds");
                let f = r.node("LowPass");
                r.set(f, "cutoff", 60.0);
                r.link(r.music, "Feeds", f);
                r.link(f, "Feeds", r.master);
            }),
        ),
        (
            "a section by hand",
            Box::new(|r, _| {
                let s = r.section(1, 0.0);
                r.link(r.clock, "Playing", s);
            }),
        ),
        (
            "another stem",
            Box::new(|r, _| {
                r.stem("tone", None);
            }),
        ),
        (
            "a clip that ends high",
            Box::new(|r, _| {
                r.clip("shot", &sine(9, 4830, 0.4)[..4700]);
                r.audio
                    .play(winter_audio::PlayParams::clip("shot"))
                    .unwrap();
            }),
        ),
    ];
    for (name, change) in changes {
        let (step, usual) = step_after(change);
        assert!(
            step < usual * 2.2 + 0.006,
            "{name}: {step}, usually {usual}"
        );
    }
}

#[test]
fn a_voice_that_is_stopped_fades() {
    let mut rig = Rig::new(120.0);
    rig.clip("shot", &sine(200, BAR, 0.5));
    let shot = winter_audio::PlayParams::clip("shot");
    let id = rig.audio.play(shot.clone()).unwrap();
    rig.audio.play(shot).unwrap();
    let mut sound = rig.play(0.25);
    let usual = largest_step(&sound[200..]);
    rig.audio.stop_voice(id);
    sound.extend(rig.play(0.25));
    rig.audio.stop_all_voices();
    sound.extend(rig.play(0.1));
    assert!(largest_step(&sound[200..]) < usual * 1.2);
    assert_eq!(sound.last(), Some(&0.0));
}

#[test]
fn the_clock_stands_while_stopped_and_goes_on() {
    let mut rig = Rig::new(120.0);
    rig.clip("a", &click(BAR, 0.5));
    rig.stem("a", None);
    rig.play(1.0);
    rig.set(rig.clock, "playing", false);
    assert_eq!(hits(&rig.play(3.0), 0.1), []);
    rig.set(rig.clock, "playing", true);
    // The clock ran on for the 15 ms in which the stems faded out, up to the end of a block.
    let at = hits(&rig.play(1.0), 0.1);
    assert_eq!(at.len(), 1);
    let ran_on = BAR / 2 + rig.audio.latency_frames() - at[0];
    assert!((720..720 + 128).contains(&ran_on), "{ran_on}");
}

#[test]
fn a_clock_that_is_started_begins_with_a_full_first_note() {
    let mut rig = Rig::new(120.0);
    rig.clip("a", &click(BAR, 0.5));
    rig.stem("a", None);
    rig.set(rig.clock, "playing", false);
    assert_eq!(peak(&rig.play(0.5)), 0.0);
    rig.set(rig.clock, "playing", true);
    assert_eq!(hits(&rig.play(0.5), 0.499), [rig.audio.latency_frames()]);
}

#[test]
fn a_new_graph_may_reuse_the_mixer() {
    let mut rig = Rig::new(120.0);
    let [_, b] = two_sections(&mut rig);
    rig.link(rig.clock, "Queued", b);
    rig.play(3.0);
    let mut next = Rig::new(120.0);
    next.audio = rig.audio.clone();
    next.conductor = winter_audio::Conductor::new(&next.graph, rig.audio.clone());
    let [a, _] = two_sections(&mut next);
    next.play(1.0);
    assert_eq!(next.target(next.clock, "Playing"), Some(a));
    assert!(next.number(next.music, "rms") > 0.1);
}
