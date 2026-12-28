//! The mixer's outside: what a game calls. Everything here runs on the caller's thread, and only
//! leaves messages for the audio thread, which lives in `core.rs`.

use std::{
    collections::{HashMap, HashSet},
    path::Path,
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicU64, Ordering},
    },
};

use glam::Vec3;

use crate::{
    Clip, Error,
    core::{Core, Plan},
    decode,
    dsp::{DuckShape, ListenerPose},
};

/// Stable identity for a node in the audio graph (matches `NodeId::to_bits()`).
pub type NodeKey = u64;

/// The next moment of a [`SyncGroup`](crate::SCHEMA)'s clock at which something may happen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Quantize {
    Immediate,
    Beat,
    HalfBar,
    #[default]
    Bar,
    /// The end of the section, or the next bar in a section without a length.
    End,
}

/// Parameters for imperative one-shot or looping playback.
#[derive(Clone, Debug)]
pub struct PlayParams {
    pub clip: String,
    pub bus: Option<NodeKey>,
    pub bus_name: Option<String>,
    pub gain: f32,
    pub pitch: f32,
    pub pan: f32,
    pub delay_secs: f32,
    pub looping: bool,
    pub spatial: Option<SpatialParams>,
    /// Waits for this moment of `group`'s clock, and then for `delay_secs`.
    pub quantize: Quantize,
    /// The `SyncGroup` to wait for. None is the first one.
    pub group: Option<NodeKey>,
}

impl PlayParams {
    pub fn clip(name: impl Into<String>) -> Self {
        Self {
            clip: name.into(),
            bus: None,
            bus_name: None,
            gain: 1.0,
            pitch: 1.0,
            pan: 0.0,
            delay_secs: 0.0,
            looping: false,
            spatial: None,
            quantize: Quantize::Immediate,
            group: None,
        }
    }

    pub fn gain(mut self, gain: f32) -> Self {
        self.gain = gain;
        self
    }

    pub fn pitch(mut self, pitch: f32) -> Self {
        self.pitch = pitch;
        self
    }

    pub fn pan(mut self, pan: f32) -> Self {
        self.pan = pan;
        self
    }

    pub fn delay(mut self, secs: f32) -> Self {
        self.delay_secs = secs;
        self
    }

    pub fn looping(mut self, looping: bool) -> Self {
        self.looping = looping;
        self
    }

    /// Starts on the next beat, bar or section end instead of at once. If no clock is running, at once.
    pub fn quantized(mut self, quantize: Quantize, group: Option<NodeKey>) -> Self {
        self.quantize = quantize;
        self.group = group;
        self
    }

    pub fn bus(mut self, name: impl Into<String>) -> Self {
        self.bus_name = Some(name.into());
        self
    }

    pub fn bus_key(mut self, key: NodeKey) -> Self {
        self.bus = Some(key);
        self
    }

    pub fn spatial(mut self, position: Vec3, ref_dist: f32, max_dist: f32) -> Self {
        self.spatial = Some(SpatialParams {
            position,
            ref_dist,
            max_dist,
        });
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpatialParams {
    pub position: Vec3,
    pub ref_dist: f32,
    pub max_dist: f32,
}

/// Text as a graph holds it, so that compiling a graph copies none.
pub(crate) type Text = Arc<String>;

/// Kind of node inside a compiled graph-driven audio scene.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum NodeKind {
    Master {
        gain: f32,
        muted: bool,
    },
    Bus {
        name: Text,
        target: f32,
        fade: f32,
        muted: bool,
    },
    LowPass {
        cutoff: f32,
        q: f32,
        fade: f32,
        gain: f32,
        muted: bool,
    },
    HighPass {
        cutoff: f32,
        q: f32,
        fade: f32,
        gain: f32,
        muted: bool,
    },
    BandPass {
        cutoff: f32,
        q: f32,
        fade: f32,
        gain: f32,
        muted: bool,
    },
    Reverb {
        room: f32,
        damping: f32,
        wet: f32,
        fade: f32,
        gain: f32,
        muted: bool,
    },
    Delay {
        time: f32,
        feedback: f32,
        wet: f32,
        fade: f32,
        gain: f32,
        muted: bool,
    },
    Stem {
        clip: Text,
        group: Option<NodeKey>,
        section: Option<NodeKey>,
        target: f32,
        fade: f32,
        quantize: Quantize,
        pitch: f32,
        pan: f32,
        loop_bars: u32,
        muted: bool,
    },
    Ambience {
        clip: Text,
        target: f32,
        fade: f32,
        pitch: f32,
        pan: f32,
        spatial: Option<SpatialParams>,
        playing: bool,
        muted: bool,
    },
    CuePool {
        gain: f32,
        muted: bool,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FeedEdge {
    pub from: NodeKey,
    pub to: NodeKey,
    pub gain: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DuckEdge {
    pub trigger: NodeKey,
    pub target: NodeKey,
    pub shape: DuckShape,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SyncGroupDesc {
    pub key: NodeKey,
    pub bpm: f64,
    pub beats_per_bar: u32,
    pub playing: bool,
    pub active_section: Option<NodeKey>,
    pub queued: Option<QueuedDesc>,
    /// The [`ClockState::transitions`] that the graph had heard of. If the mixer is further, then
    /// `active_section` and `queued` are out of date.
    pub seen: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct QueuedDesc {
    pub to_section: NodeKey,
    pub quantize: Quantize,
    pub crossfade: f32,
    pub stinger: Option<Text>,
    pub stinger_gain: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SectionDesc {
    pub key: NodeKey,
    pub bars: u32,
    pub bpm: f64,
}

/// What [`crate::Conductor`] read from the graph.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct CompiledGraph {
    pub nodes: Vec<(NodeKey, NodeKind)>,
    pub feeds: Vec<FeedEdge>,
    pub ducks: Vec<DuckEdge>,
    pub groups: Vec<SyncGroupDesc>,
    pub sections: Vec<SectionDesc>,
}

/// What the mixer reports back.
#[derive(Clone, Debug, Default)]
pub struct Telemetry {
    pub group_clocks: HashMap<NodeKey, ClockState>,
    /// How loud each node was during the last callback.
    pub node_rms: Vec<(NodeKey, f32)>,
    /// The transitions that landed since the last report, oldest first.
    pub completed_transitions: Vec<TransitionEvent>,
    pub active_voices: usize,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ClockState {
    /// Within the section, if that has a length.
    pub bar: u32,
    pub beat: u32,
    pub beat_phase: f64,
    /// Whether a beat began since the last report.
    pub beat_tick: bool,
    pub bar_tick: bool,
    pub active_section: Option<NodeKey>,
    /// The tempo now: the section's, or else the group's.
    pub bpm: f64,
    /// How many queued transitions have landed so far.
    pub transitions: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransitionEvent {
    pub group: NodeKey,
    pub from_section: Option<NodeKey>,
    pub to_section: NodeKey,
}

pub(crate) enum Command {
    /// A clip of this name came, was replaced, or was unloaded.
    Clip(String, Option<Arc<Clip>>),
    Play {
        id: u64,
        clip: Arc<Clip>,
        params: PlayParams,
        /// How many may sound on `params.bus`. The oldest gives way.
        cap: usize,
    },
    StopVoice(u64),
    StopAllVoices,
    SetMasterGain(f32),
    SetBusGain {
        name: String,
        gain: f32,
        fade_secs: f32,
    },
    SetListener(ListenerPose),
}

/// Memory that the audio thread is done with. It is sent back, since freeing may take long.
pub(crate) enum Trash {
    Plan(#[allow(dead_code)] Box<Plan>),
    Commands(#[allow(dead_code)] Vec<Command>),
    Clip(#[allow(dead_code)] Arc<Clip>),
}

#[derive(Default)]
struct Inbox {
    commands: Vec<Command>,
    plan: Option<Box<Plan>>,
}

#[derive(Default)]
pub(crate) struct Outbox {
    pub clocks: Vec<(NodeKey, ClockState)>,
    pub rms: Vec<(NodeKey, f32)>,
    pub transitions: Vec<TransitionEvent>,
    pub active_voices: usize,
    pub trash: Vec<Trash>,
}

impl Outbox {
    /// Leaves room behind, so that the audio thread needn't make any.
    fn take_trash(&mut self) -> Vec<Trash> {
        if self.trash.is_empty() {
            return Vec::new();
        }
        std::mem::replace(&mut self.trash, Vec::with_capacity(64))
    }
}

/// The mixer. Share it by its `Arc`: every method may be called from any thread.
///
/// Calls leave a message that takes effect at the next render. They wait for the audio thread only
/// while it swaps a few pointers, and it never waits for them.
pub struct Audio {
    sample_rate: u32,
    latency: usize,
    clips: Mutex<HashMap<String, Arc<Clip>>>,
    /// Which reverbs and delays the audio thread already has, so that no second buffer is made.
    made: Mutex<HashSet<(NodeKey, u8)>>,
    next_voice_id: AtomicU64,
    inbox: Mutex<Inbox>,
    outbox: Mutex<Outbox>,
    core: Mutex<Core>,
}

/// A panic elsewhere must not silence the game, nor spread to it, so a poisoned lock is used as it is.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn sane(x: f32, or: f32) -> f32 {
    if x.is_finite() { x } else { or }
}

impl Audio {
    /// A mixer at `sample_rate`, such as 48 000. Nothing is heard until something renders it:
    /// [`crate::LiveOutput`], or a test through [`Self::render_seconds`].
    pub fn new(sample_rate: u32) -> Arc<Self> {
        let sample_rate = sample_rate.max(8_000);
        let core = Core::new(sample_rate);
        Arc::new(Self {
            sample_rate,
            latency: core.latency(),
            clips: Mutex::default(),
            made: Mutex::default(),
            next_voice_id: AtomicU64::new(1),
            inbox: Mutex::default(),
            outbox: Mutex::default(),
            core: Mutex::new(core),
        })
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// How many frames late everything comes out, about 3 ms, for the limiter to look ahead.
    pub fn latency_frames(&self) -> usize {
        self.latency
    }

    /// Loads a WAV, OGG Vorbis, MP3 or FLAC file under `name`.
    ///
    /// Decoding takes a while, so call it from a thread of your own while the game runs. A stem
    /// whose clip comes late fades in at the place where it would have been.
    pub fn load_clip(&self, name: impl Into<String>, path: impl AsRef<Path>) -> Result<(), Error> {
        let clip = decode::decode_file(path.as_ref(), self.sample_rate)?;
        self.register_clip(name, clip);
        Ok(())
    }

    /// Like [`Self::load_clip`], from a file in memory. `ext_hint` is its extension, if known.
    pub fn load_bytes(
        &self,
        name: impl Into<String>,
        bytes: Vec<u8>,
        ext_hint: Option<&str>,
    ) -> Result<(), Error> {
        let clip = decode::decode_bytes(bytes, ext_hint, self.sample_rate)?;
        self.register_clip(name, clip);
        Ok(())
    }

    /// Adds a finished [`Clip`], resampled if need be. It replaces one of the same name.
    pub fn register_clip(&self, name: impl Into<String>, clip: Arc<Clip>) {
        let name = name.into();
        let clip = if clip.sample_rate() == self.sample_rate {
            clip
        } else {
            Arc::new(clip.resample(self.sample_rate))
        };
        let mut clips = lock(&self.clips);
        clips.insert(name.clone(), clip.clone());
        // Sent while `clips` is locked, as in `apply_graph`: either the plan has the clip, or the
        // command comes after the plan.
        self.send(Command::Clip(name, Some(clip)));
    }

    /// Forgets a clip and gives its memory back, once nothing sounds with it. Stems and ambiences
    /// that use it fall silent, and one-shots play to their end. Returns whether there was one.
    pub fn unload_clip(&self, name: &str) -> bool {
        let mut clips = lock(&self.clips);
        let had = clips.remove(name).is_some();
        if had {
            self.send(Command::Clip(name.into(), None));
        }
        had
    }

    pub fn has_clip(&self, name: &str) -> bool {
        lock(&self.clips).contains_key(name)
    }

    pub fn clip_duration(&self, name: &str) -> Option<f64> {
        lock(&self.clips).get(name).map(|c| c.duration_secs())
    }

    /// The bytes that all loaded clips take.
    pub fn clip_memory(&self) -> usize {
        lock(&self.clips).values().map(|c| c.memory()).sum()
    }

    /// Plays a clip once, or in a loop. Returns a number to stop it by.
    pub fn play(&self, params: PlayParams) -> Result<u64, Error> {
        self.play_capped(params, usize::MAX)
    }

    pub(crate) fn play_capped(&self, mut params: PlayParams, cap: usize) -> Result<u64, Error> {
        let clip = lock(&self.clips)
            .get(&params.clip)
            .cloned()
            .ok_or_else(|| Error::MissingClip(params.clip.clone()))?;
        params.gain = sane(params.gain, 0.0).max(0.0);
        params.pitch = sane(params.pitch, 1.0);
        params.pan = sane(params.pan, 0.0);
        params.delay_secs = sane(params.delay_secs, 0.0).max(0.0);
        params.spatial = params
            .spatial
            .filter(|s| s.position.is_finite() && s.ref_dist.is_finite() && s.max_dist.is_finite());
        let id = self.next_voice_id.fetch_add(1, Ordering::Relaxed);
        self.send(Command::Play {
            id,
            clip,
            params,
            cap,
        });
        Ok(id)
    }

    /// Fades out what [`Self::play`] started.
    pub fn stop_voice(&self, id: u64) {
        self.send(Command::StopVoice(id));
    }

    /// Fades out every one-shot, loop, stinger and ringing tail. Stems and ambiences go on.
    pub fn stop_all_voices(&self) {
        self.send(Command::StopAllVoices);
    }

    /// The volume of everything, on top of what the graph says.
    pub fn set_master_gain(&self, gain: f32) {
        self.send(Command::SetMasterGain(sane(gain, 1.0).max(0.0)));
    }

    /// The volume of the buses with this name, on top of what the graph says: for a settings menu.
    /// Rules that move a `Bus.target` don't undo it. It also turns down what is played on a bus
    /// of this name that no graph has.
    pub fn set_bus_gain(&self, name: &str, gain: f32, fade_secs: f32) {
        self.send(Command::SetBusGain {
            name: name.to_string(),
            gain: sane(gain, 1.0).max(0.0),
            fade_secs: sane(fade_secs, 0.0),
        });
    }

    /// Where the listener is. A `Listener` node in the graph does the same.
    pub fn set_listener(&self, pose: ListenerPose) {
        self.send(Command::SetListener(pose));
    }

    /// Hands a new graph to the audio thread. All that takes time is done here: the order, the
    /// wiring, and the memory of reverbs and delays.
    pub(crate) fn apply_graph(&self, compiled: CompiledGraph) {
        let clips = lock(&self.clips);
        let mut made = lock(&self.made);
        let mut plan = Box::new(Plan::new(compiled, self.sample_rate, &clips, &made));
        *made = plan.lines().collect();
        let mut inbox = lock(&self.inbox);
        let mut unread = inbox.plan.take();
        if let Some(unread) = &mut unread {
            // Never seen by the audio thread, so what was made for it goes on to the new one.
            plan.inherit(unread);
        }
        inbox.plan = Some(plan);
        drop(inbox);
        drop(unread);
    }

    /// Everything reported since the last call.
    pub fn poll_telemetry(&self) -> Telemetry {
        let mut outbox = lock(&self.outbox);
        let trash = outbox.take_trash();
        let telemetry = Telemetry {
            group_clocks: outbox.clocks.iter().copied().collect(),
            node_rms: outbox.rms.clone(),
            completed_transitions: std::mem::take(&mut outbox.transitions),
            active_voices: outbox.active_voices,
        };
        for (_, clock) in &mut outbox.clocks {
            clock.beat_tick = false;
            clock.bar_tick = false;
        }
        drop(outbox);
        drop(trash);
        telemetry
    }

    /// Renders interleaved stereo frames. An audio callback calls this: it never waits for the
    /// other threads, and allocates nothing in the ordinary course of things.
    pub fn render_interleaved(&self, out: &mut [f32]) {
        let mut core = lock(&self.core);
        if let Ok(mut inbox) = self.inbox.try_lock() {
            let plan = inbox.plan.take();
            let commands = std::mem::take(&mut inbox.commands);
            drop(inbox);
            core.receive(plan, commands);
        }
        core.render(out);
        if let Ok(mut outbox) = self.outbox.try_lock() {
            core.publish(&mut outbox);
        }
    }

    /// Renders `frames` frames of interleaved stereo without a device, for tests and exports.
    pub fn render_offline(&self, frames: usize) -> Vec<f32> {
        let mut out = vec![0.0; frames * 2];
        self.render_interleaved(&mut out);
        out
    }

    /// Like [`Self::render_offline`], for a time.
    pub fn render_seconds(&self, seconds: f64) -> Vec<f32> {
        self.render_offline((seconds.max(0.0) * f64::from(self.sample_rate)).round() as usize)
    }

    fn send(&self, command: Command) {
        lock(&self.inbox).commands.push(command);
        // A game that never asks for telemetry still has to free what comes back.
        let trash = lock(&self.outbox).take_trash();
        drop(trash);
    }
}
