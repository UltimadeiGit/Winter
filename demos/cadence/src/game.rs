//! Live graph-grammar adaptive audio playground (`Cadence`).
//!
//! All music routing, vertical stem fades, horizontal bar-quantized section transitions,
//! live DSP effect splicing (LowPass, Reverb, Delay), and SFX pools are driven by GrGen
//! rules in `rules/cadence.grg` and synced into `winter::audio::Conductor`.

use std::{path::Path, sync::Arc};

use glam::{Vec2, Vec3, Vec4};
use winter::{
    app::{Bindings, Button, Game, KeyCode, PadButton, Tick},
    audio::{Audio, Conductor, LiveOutput},
    graph::{Engine, Graph, NodeId, Program, TypeId, Value, syntax},
    render::{Camera, Flat, FlatLamp, Over, Picture, PictureId, Scene, Sprite},
};

pub type Failure = Box<dyn std::error::Error + Send + Sync>;

/// Input buttons — every control works on both keyboard and gamepad.
pub fn bindings() -> Bindings {
    Bindings::default()
        .action(
            "mood_prev",
            &[
                Button::Key(KeyCode::KeyQ),
                Button::Pad(PadButton::LeftTrigger),
            ],
        )
        .action(
            "mood_next",
            &[
                Button::Key(KeyCode::KeyE),
                Button::Pad(PadButton::RightTrigger),
            ],
        )
        .action(
            "calm",
            &[
                Button::Key(KeyCode::Digit1),
                Button::Pad(PadButton::DPadLeft),
            ],
        )
        .action(
            "skirmish",
            &[Button::Key(KeyCode::Digit2), Button::Pad(PadButton::DPadUp)],
        )
        .action(
            "battle",
            &[
                Button::Key(KeyCode::Digit3),
                Button::Pad(PadButton::DPadRight),
            ],
        )
        .action(
            "boss",
            &[
                Button::Key(KeyCode::Digit4),
                Button::Pad(PadButton::DPadDown),
            ],
        )
        .action(
            "shop",
            &[
                Button::Key(KeyCode::Digit5),
                Button::Pad(PadButton::LeftThumb),
            ],
        )
        .action(
            "victory",
            &[
                Button::Key(KeyCode::Digit6),
                Button::Pad(PadButton::RightThumb),
            ],
        )
        .action(
            "muffle",
            &[Button::Key(KeyCode::KeyM), Button::Pad(PadButton::North)],
        )
        .action(
            "cavern",
            &[Button::Key(KeyCode::KeyR), Button::Pad(PadButton::West)],
        )
        .action(
            "echo",
            &[Button::Key(KeyCode::KeyD), Button::Pad(PadButton::Select)],
        )
        .action(
            "sfx_axe",
            &[Button::Key(KeyCode::Space), Button::Pad(PadButton::South)],
        )
        .action(
            "sfx_ice",
            &[Button::Key(KeyCode::KeyZ), Button::Pad(PadButton::East)],
        )
        .action(
            "sfx_fire",
            &[
                Button::Key(KeyCode::KeyX),
                Button::Pad(PadButton::LeftTrigger2),
            ],
        )
        .action(
            "sfx_zap",
            &[
                Button::Key(KeyCode::KeyC),
                Button::Pad(PadButton::RightTrigger2),
            ],
        )
        .action(
            "sfx_chime",
            &[Button::Key(KeyCode::KeyV), Button::Pad(PadButton::Mode)],
        )
}

const MOODS: [&str; 6] = ["CALM", "SKIRMISH", "BATTLE", "BOSS", "SHOP", "VICTORY"];
const SECTIONS: [&str; 5] = ["Explore", "Battle", "Boss", "Shop", "Victory"];
const STEM_TAGS: [&str; 5] = ["bed", "bass", "arp", "drums", "lead"];

pub struct Cadence {
    graph: Graph,
    engine: Engine,
    conductor: Conductor,
    /// None when a script runs. Sound stops when this is dropped.
    live: Option<LiveOutput>,

    // Cached schema slots for Director & visualization
    dir_id: NodeId,
    dir_mood: usize,
    dir_muffled: usize,
    dir_cavern: usize,
    dir_echo: usize,
    mood_enum: u16,
    mood_values: [i32; 6],

    // Live scene for flat graph visualizer
    scene: Scene,
    white: PictureId,
    mood_idx: usize,
    muffled: bool,
    cavern: bool,
    echo: bool,
    last_sfx: &'static str,
    beat_flash: f32,
    bar_flash: f32,
}

impl Cadence {
    pub fn new(headless: bool) -> Result<Self, Failure> {
        let base = Path::new(env!("CARGO_MANIFEST_DIR"));
        let rules = syntax::load(base.join("rules/cadence.grg"))
            .map_err(|e| format!("rules error: {e}"))?;
        let program = Arc::new(Program::new(&rules).map_err(|e| format!("program error: {e}"))?);
        let mut graph = program.new_graph();
        let mut engine = Engine::new(program);
        engine
            .apply(&mut graph, "SetupSynthSuite", &[])
            .map_err(|e| format!("setup failed: {e}"))?;

        let (audio, live) = if headless {
            (Audio::new(44_100), None)
        } else {
            let (audio, live) = LiveOutput::open();
            (audio, Some(live))
        };

        load_assets(&audio, &base.join("assets"))?;
        let conductor = Conductor::new(&graph, audio);

        let model = graph.model().clone();
        let dir_ty = model.nodes.find("Director").expect("Director class");
        let dir_id = graph.nodes_of(dir_ty).next().expect("Director node");
        let slot = |n: &str| model.nodes[dir_ty].slot(n).expect("Director slot");
        let mood_enum = model.find_enum("Mood").expect("Mood enum");
        let mood_values = MOODS.map(|name| {
            model.enums[mood_enum as usize]
                .items
                .iter()
                .find_map(|(n, v)| (n == name).then_some(*v))
                .expect("Mood variant")
        });

        let mut flat = Flat::default();
        let white = flat.add_picture(Picture::white());
        flat.background = Vec3::new(0.015, 0.018, 0.032);
        flat.ambient = Vec3::splat(0.75);
        flat.height = 720;
        flat.pixels_per_unit = 1.0;
        flat.over_height = 100.0;

        let mut scene = Scene::default();
        scene.flat = Some(Box::new(flat));
        scene.text_color = Vec3::new(0.95, 0.92, 0.80);
        scene.text_box = Vec4::new(0.01, 0.012, 0.022, 0.92);

        Ok(Self {
            graph,
            engine,
            conductor,
            live,
            dir_id,
            dir_mood: slot("mood"),
            dir_muffled: slot("muffled"),
            dir_cavern: slot("cavern"),
            dir_echo: slot("echo"),
            mood_enum,
            mood_values,
            scene,
            white,
            mood_idx: 0,
            muffled: false,
            cavern: false,
            echo: false,
            last_sfx: "NONE",
            beat_flash: 0.0,
            bar_flash: 0.0,
        })
    }

    pub fn describe(&self) -> String {
        let clk = self.sync_info();
        format!(
            "mood={} active_section={} queued={} bar={} beat={} bpm={:.0} dsp=[lp:{} rev:{} del:{}]",
            MOODS[self.mood_idx],
            clk.active_sec,
            clk.queued_sec,
            clk.bar,
            clk.beat,
            clk.bpm,
            self.muffled,
            self.cavern,
            self.echo,
        )
    }

    fn apply_director_rules(&mut self) {
        *self.graph.node_value_mut(self.dir_id, self.dir_mood) =
            Value::Enum(self.mood_enum, self.mood_values[self.mood_idx]);
        *self.graph.node_value_mut(self.dir_id, self.dir_muffled) = self.muffled.into();
        *self.graph.node_value_mut(self.dir_id, self.dir_cavern) = self.cavern.into();
        *self.graph.node_value_mut(self.dir_id, self.dir_echo) = self.echo.into();

        for rule in [
            "ClearStaleQueue",
            "QueueSection",
            "ExploreCalmStems",
            "ExploreSkirmishStems",
            "SpliceMuffle",
            "RemoveMuffle",
            "SpliceCavernReverb",
            "RemoveCavernReverb",
            "SpliceEchoDelay",
            "RemoveEchoDelay",
        ] {
            let _ = self.engine.apply_all(&mut self.graph, rule, &[]);
        }
    }

    fn fire_pool(&mut self, pool_name: &'static str) {
        self.last_sfx = pool_name;
        let model = self.graph.model().clone();
        let pool_ty = model.nodes.find("CuePool").unwrap();
        let name_slot = model.nodes[pool_ty].slot("name").unwrap();
        let trig_ty = model.nodes.find("Trigger").unwrap();
        let fires_ty = model.edges.find("Fires").unwrap();
        let pool = self
            .graph
            .nodes_of(pool_ty)
            .find(|&n| self.graph.node_value(n, name_slot) == &pool_name.into());
        if let Some(pool) = pool {
            let t = self.graph.add_node(trig_ty);
            self.graph.add_edge(fires_ty, t, pool);
        }
    }

    fn sync_info(&self) -> SyncSnapshot {
        let model = self.graph.model();
        let sg_ty = model.nodes.find("SyncGroup").unwrap();
        let sec_ty = model.nodes.find("Section").unwrap();
        let play_e = model.edges.find("Playing").unwrap();
        let queue_e = model.edges.find("Queued").unwrap();
        let sg = self.graph.nodes_of(sg_ty).next().unwrap();
        let slot = |ty: TypeId, a: &str| model.nodes[ty].slot(a).unwrap();

        let active_sec = self
            .graph
            .outgoing(sg)
            .find(|&e| self.graph.edge_class(e) == play_e)
            .map(|e| {
                str_val(
                    self.graph
                        .node_value(self.graph.target(e), slot(sec_ty, "name")),
                )
            })
            .unwrap_or_else(|| "NONE".into());
        let queued_sec = self
            .graph
            .outgoing(sg)
            .find(|&e| self.graph.edge_class(e) == queue_e)
            .map(|e| {
                str_val(
                    self.graph
                        .node_value(self.graph.target(e), slot(sec_ty, "name")),
                )
            })
            .unwrap_or_else(|| "-".into());

        SyncSnapshot {
            bpm: num_val(self.graph.node_value(sg, slot(sg_ty, "tempo"))),
            bar: int_val(self.graph.node_value(sg, slot(sg_ty, "bar"))),
            beat: int_val(self.graph.node_value(sg, slot(sg_ty, "beat"))),
            phase: num_val(self.graph.node_value(sg, slot(sg_ty, "beat_phase"))),
            beat_tick: bool_val(self.graph.node_value(sg, slot(sg_ty, "beat_tick"))),
            bar_tick: bool_val(self.graph.node_value(sg, slot(sg_ty, "bar_tick"))),
            active_sec,
            queued_sec,
        }
    }

    fn rebuild_visuals(&mut self) {
        let info = self.sync_info();
        let model = self.graph.model();
        let stem_ty = model.nodes.find("Stem").unwrap();
        let sec_ty = model.nodes.find("Section").unwrap();
        let bus_ty = model.nodes.find("Bus").unwrap();
        let master_ty = model.nodes.find("Master").unwrap();
        let in_sec_e = model.edges.find("InSection").unwrap();
        let lp_ty = model.nodes.find("LowPass").unwrap();
        let rev_ty = model.nodes.find("Reverb").unwrap();
        let del_ty = model.nodes.find("Delay").unwrap();

        let stem_tag = model.nodes[stem_ty].slot("tag").unwrap();
        let stem_target = model.nodes[stem_ty].slot("target").unwrap();
        let stem_rms = model.nodes[stem_ty].slot("rms").unwrap();
        let sec_name = model.nodes[sec_ty].slot("name").unwrap();
        let bus_name = model.nodes[bus_ty].slot("name").unwrap();
        let bus_rms = model.nodes[bus_ty].slot("rms").unwrap();
        let master_rms_slot = model.nodes[master_ty].slot("rms").unwrap();

        // Gather active section's stems by tag
        let mut stem_levels = [(0.0f32, 0.0f32); 5]; // (target, rms)
        for st in self.graph.nodes_of(stem_ty) {
            let belongs = self
                .graph
                .outgoing(st)
                .find(|&e| self.graph.edge_class(e) == in_sec_e)
                .map(|e| {
                    str_val(self.graph.node_value(self.graph.target(e), sec_name))
                        == info.active_sec
                })
                .unwrap_or(false);
            if !belongs {
                continue;
            }
            let tag = str_val(self.graph.node_value(st, stem_tag));
            if let Some(i) = STEM_TAGS.iter().position(|&t| t == tag) {
                stem_levels[i] = (
                    num_val(self.graph.node_value(st, stem_target)) as f32,
                    (num_val(self.graph.node_value(st, stem_rms)) as f32 * 3.2).clamp(0.0, 1.0),
                );
            }
        }

        let mut music_rms = 0.0f32;
        let mut sfx_rms = 0.0f32;
        let mut amb_rms = 0.0f32;
        for b in self.graph.nodes_of(bus_ty) {
            let r = (num_val(self.graph.node_value(b, bus_rms)) as f32 * 3.0).clamp(0.0, 1.0);
            match str_val(self.graph.node_value(b, bus_name)).as_str() {
                "music" => music_rms = r,
                "sfx" => sfx_rms = r,
                "ambience" => amb_rms = r,
                _ => {}
            }
        }
        let master_rms = self
            .graph
            .nodes_of(master_ty)
            .next()
            .map(|m| {
                (num_val(self.graph.node_value(m, master_rms_slot)) as f32 * 2.8).clamp(0.0, 1.0)
            })
            .unwrap_or(0.0);

        let has_lp = self.graph.nodes_of(lp_ty).next().is_some();
        let has_rev = self.graph.nodes_of(rev_ty).next().is_some();
        let has_del = self.graph.nodes_of(del_ty).next().is_some();

        let white = self.white;
        let flat = self.scene.flat.as_mut().unwrap();
        flat.over.clear();
        flat.sprites.clear();
        flat.lamps.clear();

        // Subtle beat-pulsing central lamp
        flat.lamps.push(FlatLamp {
            at: Vec2::ZERO,
            color: Vec3::new(
                0.25 + 0.55 * self.bar_flash,
                0.35 + 0.3 * self.beat_flash,
                0.8,
            ),
            range: 500.0,
            strength: 0.4 + 0.5 * self.beat_flash,
            radius: Some(40.0),
        });

        let rect = |over: &mut Vec<Over>, at: Vec2, size: Vec2, color: Vec4| {
            let mut o = Over::new(Sprite::new(white, [0, 0, 1, 1], at, size, 0.0), Vec2::ZERO);
            o.color = color;
            over.push(o);
        };
        let line = |over: &mut Vec<Over>, a: Vec2, b: Vec2, w: f32, color: Vec4| {
            let mut o = Over::line(white, [0, 0, 1, 1], Vec2::ZERO, [a, b], w);
            o.color = color;
            over.push(o);
        };

        // Column X positions in over_height = 100 coordinate space
        let x_sec = -64.0;
        let x_stem = -24.0;
        let x_bus = 18.0;
        let x_dsp = 46.0;
        let x_master = 72.0;

        // 1. Horizontal Sections (left column)
        let mut active_sec_pos = Vec2::new(x_sec, 26.0);
        for (i, &name) in SECTIONS.iter().enumerate() {
            let y = 28.0 - i as f32 * 13.0;
            let pos = Vec2::new(x_sec, y);
            let is_playing = info.active_sec == name;
            let is_queued = info.queued_sec == name;
            if is_playing {
                active_sec_pos = pos;
            }
            let bg = if is_playing {
                Vec4::new(0.92, 0.65, 0.14, 0.95)
            } else if is_queued {
                let pulse = 0.55 + 0.45 * (info.phase as f32 * std::f32::consts::TAU).sin().abs();
                Vec4::new(0.14, 0.72 * pulse, 0.95, 0.95)
            } else {
                Vec4::new(0.12, 0.15, 0.24, 0.9)
            };
            rect(&mut flat.over, pos, Vec2::new(22.0, 9.0), bg);
            // Small bar indicator inside playing section
            if is_playing {
                let prog = ((info.beat as f32 + info.phase as f32) / 4.0).clamp(0.0, 1.0);
                rect(
                    &mut flat.over,
                    Vec2::new(x_sec - 10.0 + prog * 10.0, y - 3.2),
                    Vec2::new(prog * 20.0, 1.6),
                    Vec4::new(1.0, 0.96, 0.75, 1.0),
                );
            }
            // Transition line if queued
            if is_queued {
                line(
                    &mut flat.over,
                    active_sec_pos + Vec2::new(11.0, 0.0),
                    pos + Vec2::new(11.0, 0.0),
                    0.9,
                    Vec4::new(0.25, 0.85, 1.0, 0.9),
                );
            }
        }

        // 2. Vertical Stems (middle-left column) with real-time RMS meters & Feeds edges -> Music Bus
        let music_pos = Vec2::new(x_bus, 16.0);
        let sfx_pos = Vec2::new(x_bus, -6.0);
        let amb_pos = Vec2::new(x_bus, -24.0);

        for (i, &(target, rms)) in stem_levels.iter().enumerate() {
            let y = 28.0 - i as f32 * 13.0;
            let pos = Vec2::new(x_stem, y);
            // Edge from active section -> stem
            line(
                &mut flat.over,
                active_sec_pos + Vec2::new(11.0, 0.0),
                pos - Vec2::new(13.0, 0.0),
                0.45,
                Vec4::new(0.45, 0.48, 0.62, 0.45 + 0.5 * target),
            );
            // Edge from stem -> music bus
            line(
                &mut flat.over,
                pos + Vec2::new(13.0, 0.0),
                music_pos - Vec2::new(10.0, 0.0),
                0.5 + rms * 1.1,
                Vec4::new(0.28, 0.75, 0.95, 0.25 + 0.7 * rms),
            );
            // Stem housing
            rect(
                &mut flat.over,
                pos,
                Vec2::new(26.0, 9.0),
                Vec4::new(0.11, 0.14, 0.22, 0.92),
            );
            // Target bar (top strip)
            if target > 0.01 {
                rect(
                    &mut flat.over,
                    Vec2::new(x_stem - 12.0 + target * 12.0, y + 2.4),
                    Vec2::new(target * 24.0, 1.6),
                    Vec4::new(0.32, 0.65, 0.95, 0.85),
                );
            }
            // Live RMS meter (main bar)
            if rms > 0.01 {
                rect(
                    &mut flat.over,
                    Vec2::new(x_stem - 12.0 + rms * 12.0, y - 1.2),
                    Vec2::new(rms * 24.0, 4.2),
                    Vec4::new(0.22 + rms * 0.7, 0.85 - rms * 0.2, 0.45, 0.95),
                );
            }
        }

        // 3. Buses (Music, SFX, Ambience) + Sidechain Ducks edge (SFX -> Music)
        for (pos, rms, tint) in [
            (music_pos, music_rms, Vec4::new(0.24, 0.52, 0.92, 0.95)),
            (sfx_pos, sfx_rms, Vec4::new(0.92, 0.36, 0.24, 0.95)),
            (amb_pos, amb_rms, Vec4::new(0.28, 0.74, 0.52, 0.95)),
        ] {
            rect(
                &mut flat.over,
                pos,
                Vec2::new(20.0, 10.0),
                Vec4::new(0.14, 0.16, 0.25, 0.95),
            );
            if rms > 0.01 {
                rect(
                    &mut flat.over,
                    Vec2::new(pos.x - 9.0 + rms * 9.0, pos.y),
                    Vec2::new(rms * 18.0, 6.5),
                    tint,
                );
            }
        }
        // Sidechain Ducks arrow SFX -> Music (lights up bright coral when ducking!)
        line(
            &mut flat.over,
            sfx_pos + Vec2::new(0.0, 5.2),
            music_pos - Vec2::new(0.0, 5.2),
            0.5 + sfx_rms * 1.4,
            Vec4::new(0.98, 0.42, 0.22, 0.35 + 0.65 * sfx_rms),
        );

        // 4. Live Spliced DSP Effect Nodes (appear dynamically when GrGen rules splice them!)
        let master_pos = Vec2::new(x_master, 2.0);
        let lp_pos = Vec2::new(x_dsp, 20.0);
        let rev_pos = Vec2::new(x_dsp, -6.0);
        let del_pos = Vec2::new(x_dsp, 7.0);

        if has_lp {
            line(
                &mut flat.over,
                music_pos + Vec2::new(10.0, 0.0),
                lp_pos - Vec2::new(9.0, 0.0),
                0.9,
                Vec4::new(0.85, 0.45, 0.95, 0.9),
            );
            line(
                &mut flat.over,
                lp_pos + Vec2::new(9.0, 0.0),
                master_pos - Vec2::new(10.0, 0.0),
                0.9,
                Vec4::new(0.85, 0.45, 0.95, 0.9),
            );
            rect(
                &mut flat.over,
                lp_pos,
                Vec2::new(18.0, 8.5),
                Vec4::new(0.62, 0.25, 0.78, 0.96),
            );
        } else {
            line(
                &mut flat.over,
                music_pos + Vec2::new(10.0, 0.0),
                master_pos - Vec2::new(10.0, 0.0),
                0.65,
                Vec4::new(0.4, 0.65, 0.95, 0.65),
            );
        }

        if has_rev {
            line(
                &mut flat.over,
                sfx_pos + Vec2::new(10.0, 0.0),
                rev_pos - Vec2::new(9.0, 0.0),
                0.9,
                Vec4::new(0.25, 0.85, 0.75, 0.9),
            );
            line(
                &mut flat.over,
                rev_pos + Vec2::new(9.0, 0.0),
                master_pos - Vec2::new(10.0, 0.0),
                0.9,
                Vec4::new(0.25, 0.85, 0.75, 0.9),
            );
            rect(
                &mut flat.over,
                rev_pos,
                Vec2::new(18.0, 8.5),
                Vec4::new(0.14, 0.62, 0.58, 0.96),
            );
        } else {
            line(
                &mut flat.over,
                sfx_pos + Vec2::new(10.0, 0.0),
                master_pos - Vec2::new(10.0, 0.0),
                0.65,
                Vec4::new(0.9, 0.45, 0.35, 0.6),
            );
        }

        if has_del {
            rect(
                &mut flat.over,
                del_pos,
                Vec2::new(18.0, 8.5),
                Vec4::new(0.90, 0.58, 0.16, 0.96),
            );
            line(
                &mut flat.over,
                del_pos + Vec2::new(9.0, 0.0),
                master_pos - Vec2::new(10.0, 0.0),
                0.9,
                Vec4::new(0.95, 0.68, 0.22, 0.9),
            );
        }
        line(
            &mut flat.over,
            amb_pos + Vec2::new(10.0, 0.0),
            master_pos - Vec2::new(10.0, 0.0),
            0.55,
            Vec4::new(0.3, 0.75, 0.5, 0.55),
        );

        // 5. Master Output Node + Live Vertical Stereo Meter
        rect(
            &mut flat.over,
            master_pos,
            Vec2::new(18.0, 34.0),
            Vec4::new(0.14, 0.16, 0.26, 0.95),
        );
        let mh = master_rms * 30.0;
        if mh > 0.2 {
            rect(
                &mut flat.over,
                Vec2::new(x_master, master_pos.y - 15.0 + mh * 0.5),
                Vec2::new(12.0, mh),
                Vec4::new(0.96, 0.74, 0.22, 0.95),
            );
        }

        // 6. Top Metronome Beat Pips (4 beats per bar, pulsing live with SyncGroup!)
        for b in 0..4 {
            let bx = -18.0 + b as f32 * 12.0;
            let active = info.beat == b;
            let sz = if active {
                6.5 + 2.5 * self.beat_flash
            } else {
                4.2
            };
            let col = if active && b == 0 {
                Vec4::new(1.0, 0.78, 0.2, 1.0)
            } else if active {
                Vec4::new(0.28, 0.88, 1.0, 1.0)
            } else {
                Vec4::new(0.2, 0.24, 0.34, 0.9)
            };
            rect(&mut flat.over, Vec2::new(bx, 41.0), Vec2::splat(sz), col);
        }

        // Bottom status text (Winter's built-in 3-line HUD text)
        self.scene.text = vec![
            format!(
                "CADENCE  MOOD:{}  SEC:{}->{}  BAR:{} BEAT:{} BPM:{:.0}",
                MOODS[self.mood_idx],
                info.active_sec.to_uppercase(),
                info.queued_sec.to_uppercase(),
                info.bar + 1,
                info.beat + 1,
                info.bpm
            ),
            format!(
                "DSP: LOWPASS[M]:{}  REVERB[R]:{}  DELAY[D]:{}   LAST SFX:{}   VOICES:{}",
                if has_lp { "ON" } else { "OFF" },
                if has_rev { "ON" } else { "OFF" },
                if has_del { "ON" } else { "OFF" },
                self.last_sfx.to_uppercase(),
                self.conductor.telemetry().active_voices
            ),
            "KEYS: 1-6 MOODS  M:MUFFLE  R:REVERB  D:DELAY  SPACE/Z/X/C/V:SFX".into(),
        ];
    }
}

impl Game for Cadence {
    fn bindings(&self) -> Bindings {
        bindings()
    }

    fn tick(&mut self, tick: &Tick) {
        let inp = tick.input;
        if inp.pressed("mood_prev") {
            self.mood_idx = (self.mood_idx + MOODS.len() - 1) % MOODS.len();
        }
        if inp.pressed("mood_next") {
            self.mood_idx = (self.mood_idx + 1) % MOODS.len();
        }
        if inp.pressed("calm") {
            self.mood_idx = 0;
        }
        if inp.pressed("skirmish") {
            self.mood_idx = 1;
        }
        if inp.pressed("battle") {
            self.mood_idx = 2;
        }
        if inp.pressed("boss") {
            self.mood_idx = 3;
        }
        if inp.pressed("shop") {
            self.mood_idx = 4;
        }
        if inp.pressed("victory") {
            self.mood_idx = 5;
        }
        if inp.pressed("muffle") {
            self.muffled = !self.muffled;
        }
        if inp.pressed("cavern") {
            self.cavern = !self.cavern;
        }
        if inp.pressed("echo") {
            self.echo = !self.echo;
        }
        if inp.pressed("sfx_axe") {
            self.fire_pool("axe");
        }
        if inp.pressed("sfx_ice") {
            self.fire_pool("ice");
        }
        if inp.pressed("sfx_fire") {
            self.fire_pool("fire");
        }
        if inp.pressed("sfx_zap") {
            self.fire_pool("lightning");
        }
        if inp.pressed("sfx_chime") {
            self.fire_pool("chime");
        }

        self.apply_director_rules();

        if self.live.is_none() {
            let _ = self
                .conductor
                .sync_headless(&mut self.graph, f64::from(tick.seconds));
        } else {
            self.conductor
                .sync(&mut self.graph, f64::from(tick.seconds));
        }

        let info = self.sync_info();
        if info.beat_tick {
            self.beat_flash = 1.0;
        } else {
            self.beat_flash = (self.beat_flash - tick.seconds * 5.5).max(0.0);
        }
        if info.bar_tick {
            self.bar_flash = 1.0;
        } else {
            self.bar_flash = (self.bar_flash - tick.seconds * 3.0).max(0.0);
        }

        self.rebuild_visuals();
    }

    fn view(&mut self, _blend: f32) -> (&Scene, Camera) {
        (&self.scene, Camera::new(Vec3::Z, Vec3::ZERO))
    }
}

struct SyncSnapshot {
    bpm: f64,
    bar: i32,
    beat: i32,
    phase: f64,
    beat_tick: bool,
    bar_tick: bool,
    active_sec: String,
    queued_sec: String,
}

fn load_assets(audio: &Arc<Audio>, root: &Path) -> Result<(), Failure> {
    let load_dir = |sub: &str| -> Result<(), Failure> {
        let dir = root.join(sub);
        if !dir.exists() {
            return Ok(());
        }
        for entry in std::fs::read_dir(&dir)? {
            let path = entry?.path();
            if path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                matches!(
                    e.to_ascii_lowercase().as_str(),
                    "wav" | "ogg" | "mp3" | "flac"
                )
            }) {
                let stem = path.file_stem().unwrap().to_string_lossy().to_string();
                audio.load_clip(stem, &path)?;
            }
        }
        Ok(())
    };
    load_dir("synth_suite")?;
    load_dir("sfx")?;
    Ok(())
}

fn num_val(v: &Value) -> f64 {
    match *v {
        Value::Double(x) => x,
        Value::Int(x) => f64::from(x),
        _ => 0.0,
    }
}
fn int_val(v: &Value) -> i32 {
    match *v {
        Value::Int(x) => x,
        _ => 0,
    }
}
fn bool_val(v: &Value) -> bool {
    matches!(*v, Value::Boolean(true))
}
fn str_val(v: &Value) -> String {
    match v {
        Value::String(s) => s.to_string(),
        _ => String::new(),
    }
}
