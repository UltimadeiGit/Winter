//! Graph-grammar bridge: compiles a Winter `Graph` containing `audio.gm` nodes
//! into live mixer state, triggers rule-created cues, and writes musical clock
//! and level telemetry back into the graph.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use glam::Vec3;
use winter_graph::{EdgeId, Graph, Model, NodeId, TypeId, Value};

use crate::{
    Audio, Error, ListenerPose, PlayParams, Quantize, SpatialParams, Telemetry,
    dsp::DuckShape,
    mixer::{
        CompiledGraph, DuckEdge, FeedEdge, NodeKey, NodeKind, QueuedDesc, SectionDesc,
        SyncGroupDesc, Text,
    },
};

/// Cached type and attribute slots from `audio.gm`.
#[derive(Clone, Debug)]
struct Names {
    // Node classes
    audio_node: TypeId,
    master: TypeId,
    bus: TypeId,
    low_pass: TypeId,
    high_pass: TypeId,
    band_pass: TypeId,
    reverb: TypeId,
    delay: TypeId,
    sync_group: TypeId,
    stem: TypeId,
    section: TypeId,
    listener: TypeId,
    ambience: TypeId,
    cue_pool: TypeId,
    trigger: TypeId,

    // Edge classes
    feeds: TypeId,
    ducks: TypeId,
    synced_to: TypeId,
    in_section: TypeId,
    playing: TypeId,
    queued: TypeId,
    transition: TypeId,
    has_variant: TypeId,
    fires: TypeId,

    // Common AudioNode slots
    gain: usize,
    muted: usize,
    rms: usize,

    // Bus
    bus_name: usize,
    bus_target: usize,
    bus_fade: usize,

    // Filters
    lp_cutoff: usize,
    lp_q: usize,
    lp_fade: usize,
    hp_cutoff: usize,
    hp_q: usize,
    hp_fade: usize,
    bp_cutoff: usize,
    bp_q: usize,
    bp_fade: usize,

    // Reverb
    rev_room: usize,
    rev_damp: usize,
    rev_wet: usize,
    rev_fade: usize,

    // Delay
    del_time: usize,
    del_fb: usize,
    del_wet: usize,
    del_fade: usize,

    // SyncGroup
    sg_bpm: usize,
    sg_bpb: usize,
    sg_playing: usize,
    sg_bar: usize,
    sg_beat: usize,
    sg_phase: usize,
    sg_beat_tick: usize,
    sg_bar_tick: usize,
    sg_tempo: usize,

    // Stem
    stem_clip: usize,
    stem_target: usize,
    stem_fade: usize,
    stem_quantize: usize,
    stem_pitch: usize,
    stem_pan: usize,
    stem_loop_bars: usize,

    // Section
    sec_bars: usize,
    sec_bpm: usize,

    // Listener
    lis_pos: [usize; 3],
    lis_fwd: [usize; 3],
    lis_right: [usize; 3],

    // Ambience
    amb_clip: usize,
    amb_target: usize,
    amb_fade: usize,
    amb_pitch: usize,
    amb_pan: usize,
    amb_spatial: usize,
    amb_pos: [usize; 3],
    amb_ref: usize,
    amb_max: usize,
    amb_playing: usize,

    // CuePool & Variant
    pool_cooldown: usize,
    pool_max_voices: usize,
    pool_pitch_jitter: usize,
    pool_gain_jitter: usize,
    var_clip: usize,
    var_weight: usize,

    // Trigger
    trig_clip: usize,
    trig_gain: usize,
    trig_pitch: usize,
    trig_pan: usize,
    trig_delay: usize,
    trig_spatial: usize,
    trig_pos: [usize; 3],
    trig_ref: usize,
    trig_max: usize,
    trig_quantize: usize,

    // Edge slots
    feeds_gain: usize,
    ducks_amount: usize,
    ducks_attack: usize,
    ducks_release: usize,
    ducks_threshold: usize,
    trans_quantize: usize,
    trans_crossfade: usize,
    trans_stinger: usize,
    trans_stinger_gain: usize,

    // Quantize enum values
    q_immediate: i32,
    q_beat: i32,
    q_half_bar: i32,
    q_end: i32,
}

impl Names {
    fn new(model: &Model) -> Self {
        let nc = |n| {
            model
                .nodes
                .find(n)
                .unwrap_or_else(|| panic!("audio.gm defines node '{n}'"))
        };
        let ec = |n| {
            model
                .edges
                .find(n)
                .unwrap_or_else(|| panic!("audio.gm defines edge '{n}'"))
        };
        let ns = |ty: TypeId, a: &str| {
            model.nodes[ty]
                .slot(a)
                .unwrap_or_else(|| panic!("slot '{a}'"))
        };
        let es = |ty: TypeId, a: &str| {
            model.edges[ty]
                .slot(a)
                .unwrap_or_else(|| panic!("edge slot '{a}'"))
        };

        let audio_node = nc("AudioNode");
        let master = nc("Master");
        let bus = nc("Bus");
        let low_pass = nc("LowPass");
        let high_pass = nc("HighPass");
        let band_pass = nc("BandPass");
        let reverb = nc("Reverb");
        let delay = nc("Delay");
        let sync_group = nc("SyncGroup");
        let stem = nc("Stem");
        let section = nc("Section");
        let listener = nc("Listener");
        let ambience = nc("Ambience");
        let cue_pool = nc("CuePool");
        let variant = nc("Variant");
        let trigger = nc("Trigger");

        let feeds = ec("Feeds");
        let ducks = ec("Ducks");
        let synced_to = ec("SyncedTo");
        let in_section = ec("InSection");
        let playing = ec("Playing");
        let queued = ec("Queued");
        let transition = ec("Transition");
        let has_variant = ec("HasVariant");
        let fires = ec("Fires");

        let q_idx = model
            .find_enum("Quantize")
            .expect("audio.gm defines enum Quantize");
        let q_enum = &model.enums[q_idx as usize];
        let qv = |v: &str| {
            q_enum
                .items
                .iter()
                .find_map(|(name, num)| (name == v).then_some(*num))
                .expect("Quantize enum variant")
        };

        Self {
            audio_node,
            master,
            bus,
            low_pass,
            high_pass,
            band_pass,
            reverb,
            delay,
            sync_group,
            stem,
            section,
            listener,
            ambience,
            cue_pool,
            trigger,
            feeds,
            ducks,
            synced_to,
            in_section,
            playing,
            queued,
            transition,
            has_variant,
            fires,
            gain: ns(audio_node, "gain"),
            muted: ns(audio_node, "muted"),
            rms: ns(audio_node, "rms"),
            bus_name: ns(bus, "name"),
            bus_target: ns(bus, "target"),
            bus_fade: ns(bus, "fade"),
            lp_cutoff: ns(low_pass, "cutoff"),
            lp_q: ns(low_pass, "q"),
            lp_fade: ns(low_pass, "fade"),
            hp_cutoff: ns(high_pass, "cutoff"),
            hp_q: ns(high_pass, "q"),
            hp_fade: ns(high_pass, "fade"),
            bp_cutoff: ns(band_pass, "cutoff"),
            bp_q: ns(band_pass, "q"),
            bp_fade: ns(band_pass, "fade"),
            rev_room: ns(reverb, "room"),
            rev_damp: ns(reverb, "damping"),
            rev_wet: ns(reverb, "wet"),
            rev_fade: ns(reverb, "fade"),
            del_time: ns(delay, "time"),
            del_fb: ns(delay, "feedback"),
            del_wet: ns(delay, "wet"),
            del_fade: ns(delay, "fade"),
            sg_bpm: ns(sync_group, "bpm"),
            sg_bpb: ns(sync_group, "beats_per_bar"),
            sg_playing: ns(sync_group, "playing"),
            sg_bar: ns(sync_group, "bar"),
            sg_beat: ns(sync_group, "beat"),
            sg_phase: ns(sync_group, "beat_phase"),
            sg_beat_tick: ns(sync_group, "beat_tick"),
            sg_bar_tick: ns(sync_group, "bar_tick"),
            sg_tempo: ns(sync_group, "tempo"),
            stem_clip: ns(stem, "clip"),
            stem_target: ns(stem, "target"),
            stem_fade: ns(stem, "fade"),
            stem_quantize: ns(stem, "quantize"),
            stem_pitch: ns(stem, "pitch"),
            stem_pan: ns(stem, "pan"),
            stem_loop_bars: ns(stem, "loop_bars"),
            sec_bars: ns(section, "bars"),
            sec_bpm: ns(section, "bpm"),
            lis_pos: ["x", "y", "z"].map(|a| ns(listener, a)),
            lis_fwd: ["fx", "fy", "fz"].map(|a| ns(listener, a)),
            lis_right: ["rx", "ry", "rz"].map(|a| ns(listener, a)),
            amb_clip: ns(ambience, "clip"),
            amb_target: ns(ambience, "target"),
            amb_fade: ns(ambience, "fade"),
            amb_pitch: ns(ambience, "pitch"),
            amb_pan: ns(ambience, "pan"),
            amb_spatial: ns(ambience, "spatial"),
            amb_pos: ["x", "y", "z"].map(|a| ns(ambience, a)),
            amb_ref: ns(ambience, "ref_dist"),
            amb_max: ns(ambience, "max_dist"),
            amb_playing: ns(ambience, "playing"),
            pool_cooldown: ns(cue_pool, "cooldown"),
            pool_max_voices: ns(cue_pool, "max_voices"),
            pool_pitch_jitter: ns(cue_pool, "pitch_jitter"),
            pool_gain_jitter: ns(cue_pool, "gain_jitter"),
            var_clip: ns(variant, "clip"),
            var_weight: ns(variant, "weight"),
            trig_clip: ns(trigger, "clip"),
            trig_gain: ns(trigger, "gain"),
            trig_pitch: ns(trigger, "pitch"),
            trig_pan: ns(trigger, "pan"),
            trig_delay: ns(trigger, "delay"),
            trig_spatial: ns(trigger, "spatial"),
            trig_pos: ["x", "y", "z"].map(|a| ns(trigger, a)),
            trig_ref: ns(trigger, "ref_dist"),
            trig_max: ns(trigger, "max_dist"),
            trig_quantize: ns(trigger, "quantize"),
            feeds_gain: es(feeds, "gain"),
            ducks_amount: es(ducks, "amount"),
            ducks_attack: es(ducks, "attack"),
            ducks_release: es(ducks, "release"),
            ducks_threshold: es(ducks, "threshold"),
            trans_quantize: es(transition, "quantize"),
            trans_crossfade: es(transition, "crossfade"),
            trans_stinger: es(transition, "stinger"),
            trans_stinger_gain: es(transition, "stinger_gain"),
            q_immediate: qv("IMMEDIATE"),
            q_beat: qv("BEAT"),
            q_half_bar: qv("HALF_BAR"),
            q_end: qv("END"),
        }
    }

    fn quantize(&self, v: i32) -> Quantize {
        if v == self.q_immediate {
            Quantize::Immediate
        } else if v == self.q_beat {
            Quantize::Beat
        } else if v == self.q_half_bar {
            Quantize::HalfBar
        } else if v == self.q_end {
            Quantize::End
        } else {
            Quantize::Bar
        }
    }
}

/// Keeps a mixer in step with a graph of `audio.gm`'s classes.
pub struct Conductor {
    names: Names,
    audio: Arc<Audio>,
    time: f64,
    last_pool_fire: HashMap<NodeKey, f64>,
    rng: u64,
    last_telemetry: Telemetry,
    last_compiled: CompiledGraph,
    last_listener: Option<ListenerPose>,
    /// Clips asked for and not there, so that each is reported once.
    missing: HashSet<String>,
}

impl Conductor {
    /// Panics if the graph's model lacks `audio.gm`.
    pub fn new(graph: &Graph, audio: Arc<Audio>) -> Self {
        Self {
            names: Names::new(graph.model()),
            audio,
            time: 0.0,
            last_pool_fire: HashMap::new(),
            rng: 0x9E37_79B9_7F4A_7C15,
            last_telemetry: Telemetry::default(),
            last_compiled: CompiledGraph::default(),
            last_listener: None,
            missing: HashSet::new(),
        }
    }

    pub fn audio(&self) -> &Arc<Audio> {
        &self.audio
    }

    pub fn telemetry(&self) -> &Telemetry {
        &self.last_telemetry
    }

    /// Call once a tick, after the rules, with the seconds since the last call. It writes clocks,
    /// levels and landed transitions into the graph, sends the graph to the mixer if it changed,
    /// and plays and deletes every `Trigger`.
    pub fn sync(&mut self, graph: &mut Graph, dt: f64) {
        self.report(graph);
        self.send(graph, dt);
    }

    /// Like [`Self::sync`], for tests and scripted runs without a device: it also renders `dt`
    /// seconds, and returns them as interleaved stereo.
    pub fn sync_headless(&mut self, graph: &mut Graph, dt: f64) -> Vec<f32> {
        self.send(graph, dt);
        let sound = self.audio.render_seconds(dt);
        self.report(graph);
        sound
    }

    fn send(&mut self, graph: &mut Graph, dt: f64) {
        self.time += dt.max(0.0);
        let listener = self.read_listener(graph);
        if listener != self.last_listener {
            self.last_listener = listener;
            self.audio.set_listener(listener.unwrap_or_default());
        }
        let compiled = self.compile_graph(graph);
        if self.last_compiled != compiled {
            self.audio.apply_graph(compiled.clone());
            self.last_compiled = compiled;
            self.last_pool_fire
                .retain(|&k, _| graph.has_node(NodeId::from_bits(k)));
        }
        // After the graph, so that a pool made in the same tick is there.
        self.fire_triggers(graph);
    }

    fn report(&mut self, graph: &mut Graph) {
        let tel = self.audio.poll_telemetry();
        let n = &self.names;
        let live = |graph: &Graph, key: NodeKey, class: TypeId| {
            let id = NodeId::from_bits(key);
            let there = graph.has_node(id) && graph.model().nodes.is_a(graph.node_class(id), class);
            there.then_some(id)
        };

        for &(key, rms) in &tel.node_rms {
            if let Some(id) = live(graph, key, n.audio_node) {
                put(graph, id, n.rms, f64::from(rms).into());
            }
        }
        for (&key, clock) in &tel.group_clocks {
            if let Some(id) = live(graph, key, n.sync_group) {
                put(graph, id, n.sg_bar, (clock.bar as i32).into());
                put(graph, id, n.sg_beat, (clock.beat as i32).into());
                put(graph, id, n.sg_phase, clock.beat_phase.into());
                put(graph, id, n.sg_beat_tick, clock.beat_tick.into());
                put(graph, id, n.sg_bar_tick, clock.bar_tick.into());
                put(graph, id, n.sg_tempo, clock.bpm.into());
            }
        }

        for event in &tel.completed_transitions {
            let Some(group) = live(graph, event.group, n.sync_group) else {
                continue;
            };
            // What was queued for another section since then stays queued.
            let gone: Vec<EdgeId> = graph
                .outgoing(group)
                .filter(|&e| {
                    let class = graph.edge_class(e);
                    class == n.playing
                        || class == n.queued && graph.target(e).to_bits() == event.to_section
                })
                .collect();
            for edge in gone {
                graph.delete_edge(edge);
            }
            if let Some(section) = live(graph, event.to_section, n.section) {
                graph.add_edge(n.playing, group, section);
            }
        }

        self.last_telemetry = tel;
    }

    fn play(&mut self, params: PlayParams, cap: usize) {
        if let Err(Error::MissingClip(name)) = self.audio.play_capped(params, cap)
            && !self.missing.contains(&name)
        {
            eprintln!("winter-audio: a trigger wants the clip '{name}', which isn't loaded");
            self.missing.insert(name);
        }
    }

    fn fire_triggers(&mut self, graph: &mut Graph) {
        let triggers: Vec<NodeId> = graph.nodes_of(self.names.trigger).collect();
        for trigger in triggers {
            self.fire(graph, trigger);
            graph.delete_node(trigger);
        }
    }

    fn fire(&mut self, graph: &Graph, trigger: NodeId) {
        let n = &self.names;
        let value = |slot| graph.node_value(trigger, slot);
        let follow = |class| {
            (graph
                .outgoing(trigger)
                .find(|&e| graph.edge_class(e) == class))
            .map(|e| graph.target(e))
        };
        let mut params = PlayParams::clip(val_str(value(n.trig_clip)))
            .gain(val_f32(value(n.trig_gain)))
            .pitch(val_f32(value(n.trig_pitch)))
            .pan(val_f32(value(n.trig_pan)))
            .delay(val_f32(value(n.trig_delay)))
            .quantized(
                n.quantize(val_i32(value(n.trig_quantize))),
                follow(n.synced_to).map(NodeId::to_bits),
            );
        if val_bool(value(n.trig_spatial)) {
            params = params.spatial(
                read_vec(graph, trigger, n.trig_pos),
                val_f32(value(n.trig_ref)),
                val_f32(value(n.trig_max)),
            );
        }
        let target = follow(n.fires);
        params.bus = target.map(NodeId::to_bits);

        let pool = target.filter(|&t| graph.model().nodes.is_a(graph.node_class(t), n.cue_pool));
        let Some(pool) = pool else {
            if !params.clip.is_empty() {
                self.play(params, usize::MAX);
            }
            return;
        };

        let of_pool = |slot| graph.node_value(pool, slot);
        let last = self.last_pool_fire.get(&pool.to_bits());
        if last.is_some_and(|t| self.time - t < val_f64(of_pool(n.pool_cooldown))) {
            return;
        }
        let variants: Vec<(String, f64)> = graph
            .outgoing(pool)
            .filter(|&e| graph.edge_class(e) == n.has_variant)
            .map(|e| {
                let v = graph.target(e);
                (
                    val_str(graph.node_value(v, n.var_clip)),
                    val_f64(graph.node_value(v, n.var_weight)).max(0.0),
                )
            })
            .filter(|(clip, _)| !clip.is_empty())
            .collect();
        let pitch_jitter = val_f32(of_pool(n.pool_pitch_jitter));
        let gain_jitter = val_f32(of_pool(n.pool_gain_jitter));
        let cap = val_i32(of_pool(n.pool_max_voices)).max(1) as usize;
        let Some(clip) = self.pick_weighted(&variants) else {
            return;
        };
        params.clip = clip;
        params.pitch *= 1.0 + self.bipolar_f32() * pitch_jitter;
        params.gain *= (1.0 + self.bipolar_f32() * gain_jitter).max(0.05);
        self.last_pool_fire.insert(pool.to_bits(), self.time);
        self.play(params, cap);
    }

    /// The first `Listener`, if there is one.
    fn read_listener(&self, graph: &Graph) -> Option<ListenerPose> {
        let n = &self.names;
        let id = graph.nodes_of(n.listener).next()?;
        Some(ListenerPose {
            position: read_vec(graph, id, n.lis_pos),
            forward: read_vec(graph, id, n.lis_fwd),
            right: read_vec(graph, id, n.lis_right),
        })
    }

    fn compile_graph(&self, graph: &Graph) -> CompiledGraph {
        let n = &self.names;
        let model = graph.model();
        let mut out = CompiledGraph::default();

        // Sections
        for sid in graph.nodes_of(n.section) {
            out.sections.push(SectionDesc {
                key: sid.to_bits(),
                bars: val_i32(graph.node_value(sid, n.sec_bars)).max(0) as u32,
                bpm: val_f64(graph.node_value(sid, n.sec_bpm)),
            });
        }

        // SyncGroups & horizontal Queued transitions
        for gid in graph.nodes_of(n.sync_group) {
            let active_sec = graph
                .outgoing(gid)
                .find(|&e| graph.edge_class(e) == n.playing)
                .map(|e| graph.target(e));
            let queued_sec = graph
                .outgoing(gid)
                .find(|&e| graph.edge_class(e) == n.queued)
                .map(|e| graph.target(e));

            let queued = queued_sec.map(|to_id| {
                // Look for an explicit Transition edge from active_sec -> to_id
                let trans_edge = active_sec.and_then(|from_id| {
                    graph
                        .outgoing(from_id)
                        .find(|&e| graph.edge_class(e) == n.transition && graph.target(e) == to_id)
                });
                if let Some(te) = trans_edge {
                    QueuedDesc {
                        to_section: to_id.to_bits(),
                        quantize: n.quantize(val_i32(graph.edge_value(te, n.trans_quantize))),
                        crossfade: val_f32(graph.edge_value(te, n.trans_crossfade)),
                        stinger: Some(val_text(graph.edge_value(te, n.trans_stinger)))
                            .filter(|s| !s.is_empty()),
                        stinger_gain: val_f32(graph.edge_value(te, n.trans_stinger_gain)),
                    }
                } else {
                    QueuedDesc {
                        to_section: to_id.to_bits(),
                        quantize: Quantize::Bar,
                        crossfade: 0.18,
                        stinger: None,
                        stinger_gain: 1.0,
                    }
                }
            });

            out.groups.push(SyncGroupDesc {
                key: gid.to_bits(),
                bpm: val_f64(graph.node_value(gid, n.sg_bpm)),
                beats_per_bar: val_i32(graph.node_value(gid, n.sg_bpb)).max(1) as u32,
                playing: val_bool(graph.node_value(gid, n.sg_playing)),
                active_section: active_sec.map(|s| s.to_bits()),
                queued,
                seen: (self.last_telemetry.group_clocks.get(&gid.to_bits()))
                    .map_or(0, |c| c.transitions),
            });
        }

        // AudioNodes
        for id in graph.nodes_of(n.audio_node) {
            let cls = graph.node_class(id);
            let gain = val_f32(graph.node_value(id, n.gain));
            let muted = val_bool(graph.node_value(id, n.muted));

            let kind = if model.nodes.is_a(cls, n.master) {
                NodeKind::Master { gain, muted }
            } else if model.nodes.is_a(cls, n.bus) {
                NodeKind::Bus {
                    name: val_text(graph.node_value(id, n.bus_name)),
                    target: val_f32(graph.node_value(id, n.bus_target)),
                    fade: val_f32(graph.node_value(id, n.bus_fade)),
                    muted,
                }
            } else if model.nodes.is_a(cls, n.low_pass) {
                NodeKind::LowPass {
                    cutoff: val_f32(graph.node_value(id, n.lp_cutoff)),
                    q: val_f32(graph.node_value(id, n.lp_q)),
                    fade: val_f32(graph.node_value(id, n.lp_fade)),
                    gain,
                    muted,
                }
            } else if model.nodes.is_a(cls, n.high_pass) {
                NodeKind::HighPass {
                    cutoff: val_f32(graph.node_value(id, n.hp_cutoff)),
                    q: val_f32(graph.node_value(id, n.hp_q)),
                    fade: val_f32(graph.node_value(id, n.hp_fade)),
                    gain,
                    muted,
                }
            } else if model.nodes.is_a(cls, n.band_pass) {
                NodeKind::BandPass {
                    cutoff: val_f32(graph.node_value(id, n.bp_cutoff)),
                    q: val_f32(graph.node_value(id, n.bp_q)),
                    fade: val_f32(graph.node_value(id, n.bp_fade)),
                    gain,
                    muted,
                }
            } else if model.nodes.is_a(cls, n.reverb) {
                NodeKind::Reverb {
                    room: val_f32(graph.node_value(id, n.rev_room)),
                    damping: val_f32(graph.node_value(id, n.rev_damp)),
                    wet: val_f32(graph.node_value(id, n.rev_wet)),
                    fade: val_f32(graph.node_value(id, n.rev_fade)),
                    gain,
                    muted,
                }
            } else if model.nodes.is_a(cls, n.delay) {
                NodeKind::Delay {
                    time: val_f32(graph.node_value(id, n.del_time)),
                    feedback: val_f32(graph.node_value(id, n.del_fb)),
                    wet: val_f32(graph.node_value(id, n.del_wet)),
                    fade: val_f32(graph.node_value(id, n.del_fade)),
                    gain,
                    muted,
                }
            } else if model.nodes.is_a(cls, n.stem) {
                let group = graph
                    .outgoing(id)
                    .find(|&e| graph.edge_class(e) == n.synced_to)
                    .map(|e| graph.target(e).to_bits());
                let section = graph
                    .outgoing(id)
                    .find(|&e| graph.edge_class(e) == n.in_section)
                    .map(|e| graph.target(e).to_bits());
                NodeKind::Stem {
                    clip: val_text(graph.node_value(id, n.stem_clip)),
                    group,
                    section,
                    target: val_f32(graph.node_value(id, n.stem_target)),
                    fade: val_f32(graph.node_value(id, n.stem_fade)),
                    quantize: n.quantize(val_i32(graph.node_value(id, n.stem_quantize))),
                    pitch: val_f32(graph.node_value(id, n.stem_pitch)),
                    pan: val_f32(graph.node_value(id, n.stem_pan)),
                    loop_bars: val_i32(graph.node_value(id, n.stem_loop_bars)).max(0) as u32,
                    muted,
                }
            } else if model.nodes.is_a(cls, n.ambience) {
                let spatial = if val_bool(graph.node_value(id, n.amb_spatial)) {
                    Some(SpatialParams {
                        position: read_vec(graph, id, n.amb_pos),
                        ref_dist: val_f32(graph.node_value(id, n.amb_ref)),
                        max_dist: val_f32(graph.node_value(id, n.amb_max)),
                    })
                } else {
                    None
                };
                NodeKind::Ambience {
                    clip: val_text(graph.node_value(id, n.amb_clip)),
                    target: val_f32(graph.node_value(id, n.amb_target)),
                    fade: val_f32(graph.node_value(id, n.amb_fade)),
                    pitch: val_f32(graph.node_value(id, n.amb_pitch)),
                    pan: val_f32(graph.node_value(id, n.amb_pan)),
                    spatial,
                    playing: val_bool(graph.node_value(id, n.amb_playing)),
                    muted,
                }
            } else if model.nodes.is_a(cls, n.cue_pool) {
                NodeKind::CuePool { gain, muted }
            } else {
                continue;
            };
            out.nodes.push((id.to_bits(), kind));
        }

        // Feeds edges
        for e in graph.edges_of(n.feeds) {
            out.feeds.push(FeedEdge {
                from: graph.source(e).to_bits(),
                to: graph.target(e).to_bits(),
                gain: val_f32(graph.edge_value(e, n.feeds_gain)),
            });
        }

        // Ducks edges
        for e in graph.edges_of(n.ducks) {
            out.ducks.push(DuckEdge {
                trigger: graph.source(e).to_bits(),
                target: graph.target(e).to_bits(),
                shape: DuckShape {
                    amount: val_f32(graph.edge_value(e, n.ducks_amount)),
                    attack: val_f32(graph.edge_value(e, n.ducks_attack)),
                    release: val_f32(graph.edge_value(e, n.ducks_release)),
                    threshold: val_f32(graph.edge_value(e, n.ducks_threshold)),
                },
            });
        }

        out
    }

    fn next_f64(&mut self) -> f64 {
        let mut x = self.rng;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng = x;
        let bits = x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11;
        bits as f64 * (1.0 / ((1u64 << 53) as f64))
    }

    fn bipolar_f32(&mut self) -> f32 {
        (self.next_f64() * 2.0 - 1.0) as f32
    }

    fn pick_weighted(&mut self, list: &[(String, f64)]) -> Option<String> {
        if list.is_empty() {
            return None;
        }
        let total: f64 = list.iter().map(|(_, w)| *w).sum();
        let mut r = self.next_f64() * total;
        for (clip, w) in list {
            r -= *w;
            if r <= 0.0 {
                return Some(clip.clone());
            }
        }
        Some(list.last().unwrap().0.clone())
    }
}

/// Writes a value if it is another one. A write copies the memory that a snapshot of the graph
/// shares, and most levels stay at 0.
fn put(graph: &mut Graph, node: NodeId, slot: usize, value: Value) {
    if *graph.node_value(node, slot) != value {
        *graph.node_value_mut(node, slot) = value;
    }
}

fn read_vec(graph: &Graph, node: NodeId, slots: [usize; 3]) -> Vec3 {
    Vec3::from(slots.map(|s| val_f32(graph.node_value(node, s))))
}

/// A number that isn't one counts as 0, since one NaN would silence the mixer for good.
fn val_f64(v: &Value) -> f64 {
    match *v {
        Value::Double(x) if x.is_finite() => x,
        Value::Int(x) => f64::from(x),
        _ => 0.0,
    }
}

fn val_f32(v: &Value) -> f32 {
    val_f64(v) as f32
}

fn val_i32(v: &Value) -> i32 {
    match *v {
        Value::Int(x) => x,
        Value::Enum(_, x) => x,
        Value::Double(x) => x as i32,
        _ => 0,
    }
}

fn val_bool(v: &Value) -> bool {
    matches!(*v, Value::Boolean(true))
}

fn val_text(v: &Value) -> Text {
    match v {
        Value::String(s) => s.clone(),
        _ => Text::default(),
    }
}

fn val_str(v: &Value) -> String {
    val_text(v).to_string()
}
