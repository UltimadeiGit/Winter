//! Clips, voices, the limiter, and what happens when things are missing.

mod common;

use std::sync::Arc;

use common::*;
use winter_audio::{Audio, Clip, PlayParams, decode_file, write_wav};

fn tone(rate: u32, hz: f64, seconds: f64) -> Vec<f32> {
    (0..(f64::from(rate) * seconds).round() as usize)
        .map(|i| ((i as f64 * hz / f64::from(rate) * std::f64::consts::TAU).sin() * 0.5) as f32)
        .collect()
}

/// Loads a clip into a mixer of another rate and plays it, without the latency.
fn through(from: u32, to: u32, samples: &[f32]) -> Vec<f32> {
    let audio = Audio::new(to);
    audio.register_clip("x", Arc::new(Clip::from_mono(from, samples)));
    audio.play(PlayParams::clip("x")).unwrap();
    let late = audio.latency_frames();
    let sound = audio.render_seconds(1.0);
    sound.chunks(2).skip(late).map(|s| s[0]).collect()
}

#[test]
fn resampling_keeps_length_pitch_and_quiet() {
    for (from, to) in [
        (44_100, 48_000),
        (48_000, 44_100),
        (22_050, 48_000),
        (96_000, 48_000),
    ] {
        let clip = Clip::from_mono(from, &tone(from, 1000.0, 30.0)).resample(to);
        assert_eq!(clip.frames(), to as usize * 30);
        let sound = through(from, to, &tone(from, 5000.0, 1.0));
        let wanted = tone(to, 5000.0, 1.0);
        let off = (sound.iter().zip(&wanted).skip(100).take(to as usize - 1000))
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f32::max);
        assert!(off < 0.001, "{from} to {to}: {off}");
    }
    // Above what 44.1 kHz can hold. It must vanish, not come back at 20.1 kHz.
    let sound = through(48_000, 44_100, &tone(48_000, 23_990.0, 1.0));
    assert!(peak(&sound[200..40_000]) < 0.001);
}

#[test]
fn ogg_files_have_the_length_they_were_made_with() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    // Written with 100 003 and 5 001 frames. The second fits into a single page.
    for (name, frames) in [("long.ogg", 100_003), ("short.ogg", 5_001)] {
        let clip = decode_file(&folder.join(name), 44_100).unwrap();
        assert_eq!(clip.frames(), frames, "{name}");
        assert!(clip.is_mono());
    }
}

#[test]
fn mono_takes_half_and_loud_clips_keep_their_shape() {
    let samples = [0.0, 1.8, -0.9, 0.0];
    let mono = Clip::from_mono(SR, &samples);
    let stereo = Clip::from_stereo(SR, &samples, &samples);
    assert_eq!(mono.memory() * 2, stereo.memory());
    let audio = Audio::new(SR);
    audio.register_clip("a", Arc::new(mono));
    audio.play(PlayParams::clip("a").gain(0.1)).unwrap();
    let sound = audio.render_offline(1000);
    let at = audio.latency_frames();
    assert!((sound[(at + 1) * 2] - 0.18).abs() < 1e-4);
    assert!((sound[(at + 2) * 2] + 0.09).abs() < 1e-4);
}

#[test]
fn the_limiter_only_acts_above_the_ceiling() {
    let audio = Audio::new(SR);
    let samples = tone(SR, 300.0, 1.0);
    audio.register_clip("a", Arc::new(Clip::from_mono(SR, &samples)));
    let late = audio.latency_frames();
    audio.play(PlayParams::clip("a").gain(1.9)).unwrap();
    let sound = audio.render_seconds(0.5);
    for i in 0..20_000 {
        assert!((sound[(i + late) * 2] - samples[i] * 1.9).abs() < 1e-4);
    }
    for _ in 0..30 {
        audio.play(PlayParams::clip("a")).unwrap();
    }
    let loud: Vec<f32> = audio.render_seconds(0.4).chunks(2).map(|s| s[0]).collect();
    assert!(peak(&loud) <= 0.9701, "{}", peak(&loud));
    assert!(peak(&loud) > 0.9);
    // A sine that is turned down is still a sine. Clipped, it would have corners.
    assert!(largest_step(&loud[10_000..]) < 0.05);
}

#[test]
fn a_full_pool_drops_its_oldest_voice() {
    let mut rig = Rig::new(120.0);
    rig.clip("a", &vec![0.1; 48_000]);
    let pool = rig.node("CuePool");
    let variant = rig.node("Variant");
    rig.set(variant, "clip", "a");
    rig.set(pool, "max_voices", 3);
    rig.set(pool, "cooldown", 0.0);
    rig.set(pool, "gain_jitter", 0.0);
    rig.link(pool, "HasVariant", variant);
    rig.link(pool, "Feeds", rig.music);
    for _ in 0..10 {
        for _ in 0..2 {
            let trigger = rig.node("Trigger");
            rig.link(trigger, "Fires", pool);
        }
        rig.play(0.05);
    }
    let sound = rig.play(0.1);
    assert_eq!(rig.conductor.telemetry().active_voices, 3);
    assert!((sound[2000] - 0.3).abs() < 0.001, "{}", sound[2000]);
}

#[test]
fn far_too_many_voices_are_no_trouble() {
    let audio = Audio::new(SR);
    audio.register_clip("a", Arc::new(Clip::from_mono(SR, &tone(SR, 100.0, 1.0))));
    for _ in 0..1000 {
        audio.play(PlayParams::clip("a").gain(0.001)).unwrap();
    }
    audio.render_seconds(0.1);
    assert_eq!(audio.poll_telemetry().active_voices, 128);
}

#[test]
fn a_volume_setting_outlives_changes_to_the_graph() {
    let mut rig = Rig::new(120.0);
    rig.clip("a", &vec![0.5; 96_000]);
    rig.stem("a", None);
    rig.audio.set_bus_gain("music", 0.5, 0.0);
    rig.play(0.2);
    rig.set(rig.music, "target", 0.8);
    let sound = rig.play(0.5);
    assert!((sound[20_000] - 0.2).abs() < 0.001, "{}", sound[20_000]);
}

#[test]
fn a_duck_holds_steady_under_a_low_note() {
    let mut rig = Rig::new(120.0);
    rig.clip("flat", &vec![0.5; 96_000]);
    rig.clip("low", &tone(SR, 50.0, 1.0));
    rig.stem("flat", None);
    let sfx = rig.node("Bus");
    let duck = rig.link(sfx, "Ducks", rig.music);
    let class = rig.graph.edge_class(duck);
    let slot = rig.graph.model().edges[class].slot("attack").unwrap();
    *rig.graph.edge_value_mut(duck, slot) = 0.005.into();
    rig.play(0.2);
    // The sound itself goes nowhere, so that only the music is heard.
    rig.audio
        .play(PlayParams::clip("low").bus_key(sfx.to_bits()))
        .unwrap();
    let ducked = rig.play(0.9);
    let steady = &ducked[10_000..40_000];
    let range = steady
        .iter()
        .fold((1.0f32, 0.0f32), |(a, b), &s| (a.min(s), b.max(s)));
    assert!(range.0 > 0.249 && range.1 < 0.255, "{range:?}");
    assert!(rig.play(3.0).last().unwrap() > &0.499);
}

#[test]
fn clips_may_come_late_from_another_thread_and_be_given_back() {
    let mut rig = Rig::new(120.0);
    let stem = rig.stem("a", None);
    assert_eq!(peak(&rig.play(0.5)), 0.0);
    let clip = Arc::new(Clip::from_mono(SR, &vec![0.5; 96_000]));
    let held = Arc::downgrade(&clip);
    let audio = rig.audio.clone();
    std::thread::spawn(move || audio.register_clip("a", clip))
        .join()
        .unwrap();
    assert_eq!(rig.audio.clip_memory(), 192_000);
    let sound = rig.play(1.0);
    assert!(largest_step(&sound) < 0.001 && sound[40_000] > 0.49);

    assert!(rig.audio.unload_clip("a"));
    rig.play(0.1);
    assert!(rig.graph.has_node(stem));
    assert!(held.upgrade().is_none(), "something still holds the clip");
}

#[test]
fn nonsense_does_not_break_the_mixer() {
    let mut rig = Rig::new(120.0);
    rig.clip("a", &vec![0.5; 96_000]);
    rig.clip("empty", &[]);
    let stem = rig.stem("a", None);
    let empty = rig.stem("empty", None);
    // A cycle, a reverb with a broken number, a trigger for nothing, a stem without a group.
    let reverb = rig.node("Reverb");
    rig.link(rig.music, "Feeds", reverb);
    rig.link(reverb, "Feeds", rig.music);
    rig.set(reverb, "wet", f64::NAN);
    rig.set(stem, "pan", f64::INFINITY);
    rig.node("Trigger");
    rig.unlink(empty, "SyncedTo");
    rig.set(rig.clock, "bpm", 0.0);
    rig.audio
        .play(PlayParams::clip("a").gain(f32::NAN))
        .unwrap();
    rig.play(0.5);
    rig.set(rig.clock, "bpm", 120.0);
    rig.graph.delete_node(reverb);
    rig.audio.play(PlayParams::clip("empty")).unwrap();
    let sound = rig.play(1.0);
    assert_eq!(rig.conductor.telemetry().active_voices, 1);
    assert!(sound.iter().all(|s| s.is_finite()));
    assert!((sound[40_000] - 0.5).abs() < 0.001, "{}", sound[40_000]);
    assert!(rig.audio.play(PlayParams::clip("nothing")).is_err());
}

#[test]
fn a_deleted_pool_takes_its_sounds_along() {
    let mut rig = Rig::new(120.0);
    rig.clip("a", &vec![0.5; 96_000]);
    let ambience = rig.node("Ambience");
    rig.set(ambience, "clip", "a");
    rig.link(ambience, "Feeds", rig.music);
    let bus = rig.node("Bus");
    rig.link(bus, "Feeds", rig.master);
    rig.play(1.0);
    rig.audio
        .play(PlayParams::clip("a").bus_key(bus.to_bits()))
        .unwrap();
    rig.play(0.1);
    assert_eq!(rig.conductor.telemetry().active_voices, 1);
    rig.graph.delete_node(bus);
    rig.graph.delete_node(ambience);
    let sound = rig.play(0.1);
    assert_eq!(rig.conductor.telemetry().active_voices, 0);
    assert!(largest_step(&sound) < 0.05);
    assert_eq!(sound[2000], 0.0);
}

#[test]
fn a_wav_can_be_written_and_read() {
    let path = std::env::temp_dir().join(format!("winter-audio-{}.wav", std::process::id()));
    write_wav(&path, &[0.5, -0.5, 0.25, 0.0], SR).unwrap();
    let clip = decode_file(&path, SR).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!((clip.frames(), clip.is_mono()), (2, false));
}
