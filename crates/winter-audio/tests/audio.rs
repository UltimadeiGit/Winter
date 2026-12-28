use std::{f32::consts::TAU, sync::Arc};

use glam::Vec3;
use winter_audio::{Audio, Clip, Conductor, ListenerPose, PlayParams, SCHEMA, write_wav};
use winter_graph::{Engine, Program, syntax};

const SR: u32 = 44_100;

fn sine_clip(freq: f32, secs: f32, amp: f32) -> Arc<Clip> {
    let n = (SR as f32 * secs) as usize;
    let samples: Vec<f32> = (0..n)
        .map(|i| (TAU * freq * i as f32 / SR as f32).sin() * amp)
        .collect();
    Arc::new(Clip::from_mono(SR, &samples))
}

fn impulse_clip(secs: f32) -> Arc<Clip> {
    let n = (SR as f32 * secs) as usize;
    let mut s = vec![0.0f32; n];
    for sample in s.iter_mut().take(64.min(n)) {
        *sample = 0.8;
    }
    Arc::new(Clip::from_mono(SR, &s))
}

fn rms(interleaved: &[f32]) -> f32 {
    if interleaved.is_empty() {
        return 0.0;
    }
    let sum: f64 = interleaved
        .iter()
        .map(|&x| f64::from(x) * f64::from(x))
        .sum();
    (sum / interleaved.len() as f64).sqrt() as f32
}

#[test]
fn imperative_playback_spatial_and_wav_roundtrip() {
    let audio = Audio::new(SR);
    audio.register_clip("tone", sine_clip(440.0, 0.5, 0.5));
    audio.set_listener(ListenerPose {
        position: Vec3::ZERO,
        forward: Vec3::NEG_Z,
        right: Vec3::X,
    });

    // Source to the right should be louder in right channel than left
    let id = audio
        .play(PlayParams::clip("tone").spatial(Vec3::new(3.0, 0.0, 0.0), 1.0, 12.0))
        .unwrap();
    let pcm = audio.render_seconds(0.1);
    let mut sum_l = 0.0f64;
    let mut sum_r = 0.0f64;
    for lr in pcm.as_chunks::<2>().0 {
        sum_l += f64::from(lr[0] * lr[0]);
        sum_r += f64::from(lr[1] * lr[1]);
    }
    assert!(sum_r > sum_l * 4.0, "right={sum_r}, left={sum_l}");

    // Stopping fades the voice out cleanly
    audio.stop_voice(id);
    let _ = audio.render_seconds(0.05);
    let tail = audio.render_seconds(0.05);
    assert!(rms(&tail) < 0.001, "tail not silent: {}", rms(&tail));

    // WAV round-trip via decode_file
    let tmp = std::env::temp_dir().join("winter_audio_test_roundtrip.wav");
    write_wav(&tmp, &pcm, SR).unwrap();
    audio.load_clip("reloaded", &tmp).unwrap();
    assert!(audio.clip_duration("reloaded").unwrap() > 0.09);
    let _ = std::fs::remove_file(&tmp);
}

#[test]
fn vertical_stems_and_live_dsp_rewiring_via_rules() {
    let model = r#"
#include "audio.gm"
node class GameState { tense:boolean; muffled:boolean; }
"#;
    let rules = r#"
#using "test.gm"

rule Setup {
    modify {
        gs:GameState;
        m:Master;
        music:Bus;
        sfx:Bus;
        clk:SyncGroup;
        bed:Stem;
        hi:Stem;
        bed -:SyncedTo-> clk;
        hi -:SyncedTo-> clk;
        bed -:Feeds-> music;
        hi -:Feeds-> music;
        music -:Feeds-> m;
        sfx -:Feeds-> m;
        sfx -d:Ducks-> music;
        eval {
            gs.tense = false; gs.muffled = false;
            music.name = "music"; music.target = 1.0; music.fade = 0.01;
            sfx.name = "sfx"; sfx.target = 1.0; sfx.fade = 0.01;
            clk.name = "score"; clk.bpm = 120.0; clk.beats_per_bar = 4; clk.playing = true;
            bed.clip = "low_bed"; bed.tag = "bed"; bed.target = 1.0; bed.fade = 0.01;
            hi.clip = "hi_lead"; hi.tag = "lead"; hi.target = 0.0; hi.fade = 0.01;
            d.amount = 0.85; d.attack = 0.005; d.release = 0.15; d.threshold = 0.02;
        }
    }
}

rule EscalateLead {
    gs:GameState;
    s:Stem;
    if { gs.tense && s.tag == "lead" && s.target < 0.5; }
    modify { eval { s.target = 1.0; s.fade = 0.01; } }
}

rule SpliceLowPass {
    gs:GameState;
    b:Bus -e:Feeds-> m:Master;
    if { gs.muffled && b.name == "music"; }
    negative { b -:Feeds-> :LowPass; }
    modify {
        delete(e);
        b -:Feeds-> lp:LowPass -:Feeds-> m;
        eval { lp.cutoff = 280.0; lp.q = 0.707; lp.fade = 0.005; }
    }
}

rule RemoveLowPass {
    gs:GameState;
    b:Bus -:Feeds-> lp:LowPass -:Feeds-> m:Master;
    if { !gs.muffled && b.name == "music"; }
    modify {
        delete(lp);
        b -:Feeds-> m;
    }
}
"#;

    let program = Arc::new(
        Program::new(
            &syntax::parse(&[
                ("test.grg", rules),
                ("test.gm", model),
                ("audio.gm", SCHEMA),
            ])
            .unwrap(),
        )
        .unwrap(),
    );
    let mut graph = program.new_graph();
    let mut engine = Engine::new(program);
    engine.apply(&mut graph, "Setup", &[]).unwrap();

    let audio = Audio::new(SR);
    audio.register_clip("low_bed", sine_clip(110.0, 2.0, 0.25));
    audio.register_clip("hi_lead", sine_clip(4200.0, 2.0, 0.45));
    audio.register_clip("boom", sine_clip(200.0, 0.25, 0.85));

    let mut conductor = Conductor::new(&graph, audio.clone());

    // 1. Calm: only low_bed plays
    let calm_pcm = conductor.sync_headless(&mut graph, 0.12);
    let calm_rms = rms(&calm_pcm);
    assert!(calm_rms > 0.12 && calm_rms < 0.28, "calm_rms={calm_rms}");

    // 2. Tense: GrGen rule fades in hi_lead
    let gs_ty = graph.model().nodes.find("GameState").unwrap();
    let gs = graph.nodes_of(gs_ty).next().unwrap();
    let tense_slot = graph.model().nodes[gs_ty].slot("tense").unwrap();
    let muffle_slot = graph.model().nodes[gs_ty].slot("muffled").unwrap();
    *graph.node_value_mut(gs, tense_slot) = true.into();
    engine.apply_all(&mut graph, "EscalateLead", &[]).unwrap();

    let _ = conductor.sync_headless(&mut graph, 0.04);
    let loud_pcm = conductor.sync_headless(&mut graph, 0.12);
    let loud_rms = rms(&loud_pcm);
    assert!(
        loud_rms > calm_rms * 1.45,
        "expected lead stem to raise RMS: calm={calm_rms}, loud={loud_rms}"
    );

    // 3. Muffle: GrGen rule splices a 280 Hz LowPass onto Feeds -> Master; 4200 Hz lead drops sharply!
    *graph.node_value_mut(gs, muffle_slot) = true.into();
    engine.apply_all(&mut graph, "SpliceLowPass", &[]).unwrap();
    let _ = conductor.sync_headless(&mut graph, 0.04);
    let muffled_pcm = conductor.sync_headless(&mut graph, 0.12);
    let muffled_rms = rms(&muffled_pcm);
    assert!(
        muffled_rms < loud_rms * 0.72,
        "expected LowPass to cut 4200 Hz lead: loud={loud_rms}, muffled={muffled_rms}"
    );

    // 4. Unmuffle: GrGen rule removes LowPass and restores direct Feeds edge
    *graph.node_value_mut(gs, muffle_slot) = false.into();
    engine.apply_all(&mut graph, "RemoveLowPass", &[]).unwrap();
    let _ = conductor.sync_headless(&mut graph, 0.04);
    let restored_pcm = conductor.sync_headless(&mut graph, 0.12);
    assert!(rms(&restored_pcm) > muffled_rms * 1.25);

    // 5. Sidechain Ducks: playing loud SFX on `sfx` bus ducks `music` bus RMS!
    let music_ty = graph.model().nodes.find("Bus").unwrap();
    let music_name = graph.model().nodes[music_ty].slot("name").unwrap();
    let rms_slot = graph.model().nodes[music_ty].slot("rms").unwrap();
    let music_bus = graph
        .nodes_of(music_ty)
        .find(|&n| graph.node_value(n, music_name) == &"music".into())
        .unwrap();
    let before_duck = match *graph.node_value(music_bus, rms_slot) {
        winter_graph::Value::Double(v) => v,
        _ => 0.0,
    };
    audio.play(PlayParams::clip("boom").bus("sfx")).unwrap();
    let _ = conductor.sync_headless(&mut graph, 0.10);
    let during_duck = match *graph.node_value(music_bus, rms_slot) {
        winter_graph::Value::Double(v) => v,
        _ => 0.0,
    };
    assert!(
        during_duck < before_duck * 0.55,
        "expected sidechain ducking on music bus: before={before_duck}, during={during_duck}"
    );
}

#[test]
fn horizontal_bar_quantized_section_transition_and_stinger() {
    let rules = r#"
#using "audio.gm"

rule Setup {
    modify {
        m:Master;
        bus:Bus;
        clk:SyncGroup;
        exp:Section;
        bat:Section;
        exp -tr:Transition-> bat;
        clk -:Playing-> exp;

        s_exp:Stem;
        s_bat:Stem;
        s_exp -:SyncedTo-> clk;
        s_exp -:InSection-> exp;
        s_exp -:Feeds-> bus;
        s_bat -:SyncedTo-> clk;
        s_bat -:InSection-> bat;
        s_bat -:Feeds-> bus;
        bus -:Feeds-> m;
        eval {
            bus.name = "music"; bus.target = 1.0; bus.fade = 0.01;
            clk.name = "score"; clk.bpm = 120.0; clk.beats_per_bar = 4; clk.playing = true;
            exp.name = "Explore"; exp.bars = 2;
            bat.name = "Battle"; bat.bars = 2; bat.bpm = 140.0;
            tr.quantize = Quantize::BAR; tr.crossfade = 0.08; tr.stinger = "fill"; tr.stinger_gain = 0.9;
            s_exp.clip = "exp_clip"; s_exp.tag = "bed"; s_exp.target = 1.0; s_exp.fade = 0.01;
            s_bat.clip = "bat_clip"; s_bat.tag = "bed"; s_bat.target = 1.0; s_bat.fade = 0.01;
        }
    }
}

rule QueueBattle {
    clk:SyncGroup -:Playing-> exp:Section;
    bat:Section;
    if { exp.name == "Explore" && bat.name == "Battle"; }
    negative { clk -:Queued-> bat; }
    modify { clk -:Queued-> bat; }
}
"#;
    let program = Arc::new(
        Program::new(&syntax::parse(&[("t.grg", rules), ("audio.gm", SCHEMA)]).unwrap()).unwrap(),
    );
    let mut graph = program.new_graph();
    let mut engine = Engine::new(program);
    engine.apply(&mut graph, "Setup", &[]).unwrap();

    let audio = Audio::new(SR);
    audio.register_clip("exp_clip", sine_clip(220.0, 4.0, 0.2));
    audio.register_clip("bat_clip", sine_clip(330.0, 4.0, 0.55));
    audio.register_clip("fill", impulse_clip(0.15));

    let mut conductor = Conductor::new(&graph, audio);

    // At 120 BPM, 4 beats/bar => 1 bar = 2.0 seconds.
    // Advance 0.6s (still bar 0), then queue Battle.
    let _ = conductor.sync_headless(&mut graph, 0.6);
    engine.apply(&mut graph, "QueueBattle", &[]).unwrap();

    // Advance another 0.8s (total 1.4s < 2.0s) -> must STILL be in Explore!
    let _ = conductor.sync_headless(&mut graph, 0.8);
    let sg_ty = graph.model().nodes.find("SyncGroup").unwrap();
    let sec_ty = graph.model().nodes.find("Section").unwrap();
    let name_slot = graph.model().nodes[sec_ty].slot("name").unwrap();
    let playing_e = graph.model().edges.find("Playing").unwrap();
    let queued_e = graph.model().edges.find("Queued").unwrap();
    let sg = graph.nodes_of(sg_ty).next().unwrap();

    let active_name = |g: &winter_graph::Graph| -> String {
        let e = g
            .outgoing(sg)
            .find(|&e| g.edge_class(e) == playing_e)
            .unwrap();
        match g.node_value(g.target(e), name_slot) {
            winter_graph::Value::String(s) => s.to_string(),
            _ => String::new(),
        }
    };
    assert_eq!(active_name(&graph), "Explore");
    assert!(graph.outgoing(sg).any(|e| graph.edge_class(e) == queued_e));

    // Cross the bar boundary at 2.0s (advance 0.7s -> total 2.1s)
    let cross_pcm = conductor.sync_headless(&mut graph, 0.7);
    assert_eq!(active_name(&graph), "Battle");
    assert!(!graph.outgoing(sg).any(|e| graph.edge_class(e) == queued_e));
    // Battle section overrides BPM to 140
    let tempo = graph.model().nodes[sg_ty].slot("tempo").unwrap();
    assert_eq!(*graph.node_value(sg, tempo), 140.0.into());
    // Stinger fires right at 2.0s (peak > 0.7), and Battle stem sustains louder RMS afterwards
    let cross_peak = cross_pcm.iter().map(|x| x.abs()).fold(0.0f32, f32::max);
    assert!(
        cross_peak > 0.65,
        "expected stinger peak at boundary, got {cross_peak}"
    );
    let battle_pcm = conductor.sync_headless(&mut graph, 0.25);
    assert!(
        rms(&battle_pcm) > 0.34,
        "expected Battle RMS > 0.34, got {}",
        rms(&battle_pcm)
    );
}

#[test]
fn reverb_delay_and_cue_pool_cooldown_and_caps() {
    let rules = r#"
#using "audio.gm"

rule Setup {
    modify {
        m:Master;
        sfx:Bus;
        rev:Reverb;
        del:Delay;
        pool:CuePool;
        v1:Variant;
        v2:Variant;
        pool -:HasVariant-> v1;
        pool -:HasVariant-> v2;
        pool -:Feeds-> sfx;
        sfx -:Feeds-> rev -:Feeds-> del -:Feeds-> m;
        eval {
            sfx.name = "sfx"; sfx.target = 1.0; sfx.fade = 0.01;
            rev.room = 0.8; rev.damping = 0.25; rev.wet = 0.6; rev.fade = 0.01;
            del.time = 0.12; del.feedback = 0.5; del.wet = 0.5; del.fade = 0.01;
            pool.name = "hits"; pool.cooldown = 0.1; pool.max_voices = 2; pool.pitch_jitter = 0.05;
            v1.clip = "hit_a"; v1.weight = 1.0;
            v2.clip = "hit_b"; v2.weight = 1.0;
        }
    }
}

rule FireHit {
    pool:CuePool;
    if { pool.name == "hits"; }
    modify {
        t:Trigger;
        t -:Fires-> pool;
        eval { t.gain = 0.9; }
    }
}
"#;
    let program = Arc::new(
        Program::new(&syntax::parse(&[("p.grg", rules), ("audio.gm", SCHEMA)]).unwrap()).unwrap(),
    );
    let mut graph = program.new_graph();
    let mut engine = Engine::new(program);
    engine.apply(&mut graph, "Setup", &[]).unwrap();

    let audio = Audio::new(SR);
    audio.register_clip("hit_a", impulse_clip(0.05));
    audio.register_clip("hit_b", impulse_clip(0.05));
    let mut conductor = Conductor::new(&graph, audio.clone());

    // Fire 3 triggers in the same tick -> cooldown (0.1s) should ensure only 1 voice fires
    for _ in 0..3 {
        engine.apply(&mut graph, "FireHit", &[]).unwrap();
    }
    let _ = conductor.sync_headless(&mut graph, 0.02);
    assert_eq!(conductor.telemetry().active_voices, 1);

    // Wait 0.20s -> impulse (0.05s) is over, but Reverb + Delay tail is still ringing!
    let tail = conductor.sync_headless(&mut graph, 0.20);
    assert!(
        rms(&tail) > 0.01,
        "expected reverb/delay wet tail after impulse ended, rms={}",
        rms(&tail)
    );
}
