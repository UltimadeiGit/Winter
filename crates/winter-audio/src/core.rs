//! The mixer's inside: what the audio thread owns, and how a block of sound is made.

use std::{
    collections::{HashMap, HashSet, VecDeque},
    f32::consts::SQRT_2,
    mem,
    sync::Arc,
};

use crate::{
    Clip,
    dsp::{
        DelayStereo, DuckShape, DuckerEnv, FilterMode, Limiter, ListenerPose, ReverbStereo,
        Smoothed, SvfStereo, pan_gains, spatial_gains,
    },
    mixer::{
        ClockState, Command, CompiledGraph, NodeKey, NodeKind, Outbox, PlayParams, Quantize,
        QueuedDesc, SectionDesc, SpatialParams, SyncGroupDesc, TransitionEvent, Trash,
    },
};

/// The most frames made at once. A block also ends at every beat and half bar.
const BLOCK: usize = 128;
const MAX_VOICES: usize = 128;
/// Fades that only have to hide a cut, in seconds.
const CUT: f32 = 0.015;
/// How long a clip that ends above silence takes to get there, in frames.
const RELEASE: usize = 96;
/// The longest that a clip may go on past its loop as a ringing tail, in seconds. What is longer
/// is taken for more music, and faded out.
const LONGEST_TAIL: f64 = 5.0;
/// How far a clip may be from a whole number of bars and still count as one, in seconds.
const BAR_SLACK: f64 = 0.02;

type Frames = [[f32; 2]; BLOCK];

/// The first frame at or after `count` steps of `step` frames. Worked out from the start each time,
/// so that nothing adds up over the hours.
fn boundary(count: u64, step: f64) -> u64 {
    (count as f64 * step - 1e-4).ceil().max(0.0) as u64
}

// What the main thread prepares

/// A graph made ready for the audio thread.
pub(crate) struct Plan {
    nodes: Vec<Node>,
    index: HashMap<NodeKey, usize>,
    ducks: Vec<Duck>,
    masters: Vec<usize>,
    groups: Vec<Group>,
    sections: HashMap<NodeKey, SectionDesc>,
    buffers: Vec<Frames>,
}

impl Plan {
    pub fn new(
        graph: CompiledGraph,
        sr: u32,
        clips: &HashMap<String, Arc<Clip>>,
        made: &HashSet<(NodeKey, u8)>,
    ) -> Self {
        let order = in_order(&graph);
        let index: HashMap<NodeKey, usize> = order.iter().zip(0..).map(|(&k, i)| (k, i)).collect();
        let mut kinds: HashMap<NodeKey, NodeKind> = graph.nodes.into_iter().collect();
        let mut nodes: Vec<Node> = order
            .iter()
            .map(|&key| {
                let kind = kinds.remove(&key).expect("ordered nodes are nodes");
                let clip = kind.clip().and_then(|name| clips.get(name).cloned());
                let dsp = Dsp::new(&kind, sr, |tag| !made.contains(&(key, tag)));
                Node::new(key, kind, clip, dsp)
            })
            .collect();
        for feed in &graph.feeds {
            if let (Some(&from), Some(&to)) = (index.get(&feed.from), index.get(&feed.to))
                // Only a cycle has an edge that goes back. It is cut here.
                && from < to
            {
                nodes[to].inputs.push((from, feed.from, feed.gain));
                nodes[from].output.get_or_insert((to, feed.to));
            }
        }
        let groups: Vec<Group> = graph
            .groups
            .into_iter()
            .map(|desc| {
                let stinger = (desc.queued.as_ref())
                    .and_then(|q| q.stinger.as_ref())
                    .and_then(|name| clips.get(name.as_str()).cloned());
                Group::new(desc, stinger)
            })
            .collect();
        for node in &mut nodes {
            if let NodeKind::Stem { group: Some(g), .. } = node.kind {
                node.group = groups.iter().position(|x| x.desc.key == g);
            }
        }
        let place = |key: &NodeKey| index.get(key).copied();
        Self {
            ducks: (graph.ducks.iter())
                .filter_map(|d| {
                    Some(Duck {
                        trigger: place(&d.trigger)?,
                        target: place(&d.target)?,
                        ends: (d.trigger, d.target),
                        shape: d.shape,
                        env: DuckerEnv::default(),
                    })
                })
                .collect(),
            masters: (nodes.iter().zip(0..))
                .filter(|(n, _)| matches!(n.kind, NodeKind::Master { .. }))
                .map(|(_, i)| i)
                .collect(),
            sections: graph.sections.iter().map(|s| (s.key, *s)).collect(),
            buffers: vec![[[0.0; 2]; BLOCK]; nodes.len()],
            nodes,
            index,
            groups,
        }
    }

    /// The nodes that own a long buffer.
    pub fn lines(&self) -> impl Iterator<Item = (NodeKey, u8)> + '_ {
        (self.nodes.iter()).filter_map(|n| Some((n.key, Dsp::line(&n.kind)?)))
    }

    /// Takes what was made for a plan that the audio thread never saw.
    pub fn inherit(&mut self, unread: &mut Self) {
        for node in &mut self.nodes {
            if matches!(node.dsp, Dsp::Kept)
                && let Some(&i) = unread.index.get(&node.key)
                && Dsp::line(&unread.nodes[i].kind) == Dsp::line(&node.kind)
            {
                mem::swap(&mut node.dsp, &mut unread.nodes[i].dsp);
            }
        }
    }
}

/// The nodes so that each comes after all that feed it (Kahn). What is in a cycle, or behind one,
/// comes last.
fn in_order(graph: &CompiledGraph) -> Vec<NodeKey> {
    let mut waiting: HashMap<NodeKey, usize> = graph.nodes.iter().map(|(k, _)| (*k, 0)).collect();
    let mut feeds: HashMap<NodeKey, Vec<NodeKey>> = HashMap::new();
    for f in &graph.feeds {
        if waiting.contains_key(&f.from)
            && let Some(n) = waiting.get_mut(&f.to)
        {
            *n += 1;
            feeds.entry(f.from).or_default().push(f.to);
        }
    }
    let mut order: Vec<NodeKey> = (graph.nodes.iter())
        .map(|(k, _)| *k)
        .filter(|k| waiting[k] == 0)
        .collect();
    let mut done = 0;
    while let Some(&key) = order.get(done) {
        done += 1;
        for to in feeds.get(&key).into_iter().flatten() {
            let n = waiting.get_mut(to).expect("only nodes were counted");
            *n -= 1;
            if *n == 0 {
                order.push(*to);
            }
        }
    }
    if order.len() < graph.nodes.len() {
        let seen: HashSet<NodeKey> = order.iter().copied().collect();
        order.extend(
            (graph.nodes.iter())
                .map(|(k, _)| *k)
                .filter(|k| !seen.contains(k)),
        );
    }
    order
}

// What the audio thread keeps

enum Dsp {
    None,
    /// The audio thread has it already.
    Kept,
    Filter(SvfStereo),
    Reverb(Box<ReverbStereo>),
    Delay(DelayStereo),
}

impl Dsp {
    /// Tells apart the kinds that own a long buffer.
    fn line(kind: &NodeKind) -> Option<u8> {
        match kind {
            NodeKind::Reverb { .. } => Some(0),
            NodeKind::Delay { .. } => Some(1),
            _ => None,
        }
    }

    fn new(kind: &NodeKind, sr: u32, make: impl Fn(u8) -> bool) -> Self {
        if Self::line(kind).is_some_and(|tag| !make(tag)) {
            return Self::Kept;
        }
        match *kind {
            NodeKind::LowPass { cutoff, q, .. } => {
                Self::Filter(SvfStereo::new(FilterMode::Low, cutoff, q))
            }
            NodeKind::HighPass { cutoff, q, .. } => {
                Self::Filter(SvfStereo::new(FilterMode::High, cutoff, q))
            }
            NodeKind::BandPass { cutoff, q, .. } => {
                Self::Filter(SvfStereo::new(FilterMode::Band, cutoff, q))
            }
            NodeKind::Reverb {
                room, damping, wet, ..
            } => Self::Reverb(Box::new(ReverbStereo::new(sr, room, damping, wet))),
            NodeKind::Delay {
                time,
                feedback,
                wet,
                ..
            } => Self::Delay(DelayStereo::new(sr, time, feedback, wet)),
            _ => Self::None,
        }
    }

    fn tune(&mut self, kind: &NodeKind, sr: f32) {
        match (self, kind) {
            (
                Self::Filter(f),
                &NodeKind::LowPass {
                    cutoff, q, fade, ..
                },
            ) => {
                f.set_params(FilterMode::Low, cutoff, q, fade, sr);
            }
            (
                Self::Filter(f),
                &NodeKind::HighPass {
                    cutoff, q, fade, ..
                },
            ) => {
                f.set_params(FilterMode::High, cutoff, q, fade, sr);
            }
            (
                Self::Filter(f),
                &NodeKind::BandPass {
                    cutoff, q, fade, ..
                },
            ) => {
                f.set_params(FilterMode::Band, cutoff, q, fade, sr);
            }
            (
                Self::Reverb(r),
                &NodeKind::Reverb {
                    room,
                    damping,
                    wet,
                    fade,
                    ..
                },
            ) => r.set_params(room, damping, wet, fade, sr),
            (
                Self::Delay(d),
                &NodeKind::Delay {
                    time,
                    feedback,
                    wet,
                    fade,
                    ..
                },
            ) => d.set_params(time, feedback, wet, fade, sr),
            _ => {}
        }
    }

    fn is_ringing(&self) -> bool {
        match self {
            Self::None | Self::Kept => false,
            Self::Filter(f) => f.is_ringing(),
            Self::Reverb(r) => r.is_ringing(),
            Self::Delay(d) => d.is_ringing(),
        }
    }

    fn process(&mut self, sound: &mut [[f32; 2]], sr: f32) {
        match self {
            Self::None | Self::Kept => {}
            Self::Filter(f) => sound
                .iter_mut()
                .for_each(|s| *s = f.process(s[0], s[1], sr).into()),
            Self::Reverb(r) => sound
                .iter_mut()
                .for_each(|s| *s = r.process(s[0], s[1]).into()),
            Self::Delay(d) => sound
                .iter_mut()
                .for_each(|s| *s = d.process(s[0], s[1]).into()),
        }
    }
}

struct Node {
    key: NodeKey,
    kind: NodeKind,
    /// The node's own gain, with muting and an ambience's `playing` worked into it.
    gain: Smoothed,
    /// How far `Ducks` edges had turned it down at the end of the last block.
    duck: f32,
    /// Where this block takes it.
    duck_goal: f32,
    dsp: Dsp,
    clip: Option<Arc<Clip>>,
    /// (index, key, gain) of what feeds it. The indices are lower than its own.
    inputs: Vec<(usize, NodeKey, f32)>,
    /// What it feeds first. Its tails go there.
    output: Option<(usize, NodeKey)>,
    group: Option<usize>,
    /// Left and right, which follow the pan or the place in the world.
    pan: Option<[f32; 2]>,
    /// Where an ambience, or a stem without a group, is in its clip.
    cursor: f64,
    /// The bar at which the stem last began its clip.
    began: Option<u64>,
    /// Whether its buffer holds anything in this block.
    filled: bool,
    /// Its peak in the last block, by which it ducks others.
    peak: f32,
    power: f64,
    counted: u32,
    rms: f32,
    /// Set in an old plan once the new one has taken it over.
    taken: bool,
}

impl Node {
    fn new(key: NodeKey, kind: NodeKind, clip: Option<Arc<Clip>>, dsp: Dsp) -> Self {
        Self {
            key,
            gain: Smoothed::new(kind.gain()),
            kind,
            duck: 1.0,
            duck_goal: 1.0,
            dsp,
            clip,
            inputs: Vec::new(),
            output: None,
            group: None,
            pan: None,
            cursor: 0.0,
            began: None,
            filled: false,
            peak: 0.0,
            power: 0.0,
            counted: 0,
            rms: 0.0,
            taken: false,
        }
    }

    fn is_heard(&self) -> bool {
        self.peak > 1e-4
    }

    fn fade_to_target(&mut self, sr: f32) {
        self.gain.set_target(self.kind.gain(), self.kind.fade(), sr);
    }

    /// Starts from silence, for a sound that joins in the middle.
    fn fade_in(&mut self, sr: f32) {
        self.gain = Smoothed::new(0.0);
        let fade = self.kind.fade().max(CUT);
        self.gain.set_target(self.kind.gain(), fade, sr);
    }

    /// Whether a new gain waits for the clock.
    fn waits_for(&self) -> Option<(usize, Quantize)> {
        match self.kind {
            NodeKind::Stem { quantize, .. } if quantize != Quantize::Immediate => {
                Some((self.group?, quantize))
            }
            _ => None,
        }
    }
}

impl NodeKind {
    fn clip(&self) -> Option<&String> {
        match self {
            Self::Stem { clip, .. } | Self::Ambience { clip, .. } => Some(clip),
            _ => None,
        }
    }

    /// The gain to go to.
    fn gain(&self) -> f32 {
        let (gain, muted) = match *self {
            Self::Bus { target, muted, .. } | Self::Stem { target, muted, .. } => (target, muted),
            Self::Ambience {
                target,
                playing,
                muted,
                ..
            } => (target, muted || !playing),
            Self::Master { gain, muted }
            | Self::CuePool { gain, muted }
            | Self::LowPass { gain, muted, .. }
            | Self::HighPass { gain, muted, .. }
            | Self::BandPass { gain, muted, .. }
            | Self::Reverb { gain, muted, .. }
            | Self::Delay { gain, muted, .. } => (gain, muted),
        };
        if muted { 0.0 } else { gain.max(0.0) }
    }

    fn fade(&self) -> f32 {
        match *self {
            Self::Master { .. } | Self::CuePool { .. } => 0.02,
            Self::Bus { fade, .. }
            | Self::LowPass { fade, .. }
            | Self::HighPass { fade, .. }
            | Self::BandPass { fade, .. }
            | Self::Reverb { fade, .. }
            | Self::Delay { fade, .. }
            | Self::Stem { fade, .. }
            | Self::Ambience { fade, .. } => fade,
        }
    }
}

struct Duck {
    trigger: usize,
    target: usize,
    ends: (NodeKey, NodeKey),
    shape: DuckShape,
    env: DuckerEnv,
}

/// A `SyncGroup`'s clock. Its position is counted from when the section was entered, and goes on
/// when the section loops.
struct Group {
    desc: SyncGroupDesc,
    /// The clip of `desc.queued`.
    stinger: Option<Arc<Clip>>,
    section: Option<NodeKey>,
    section_bars: u64,
    /// The section's, or the group's own.
    bpm: f64,
    pos: u64,
    beat: u64,
    half_bar: u64,
    /// Fades the stems when the group is stopped and started.
    gate: Smoothed,
    /// The gate at the two ends of this block.
    gated: [f32; 2],
    /// Whether the clock moves in this block.
    runs: bool,
    /// Whether this plan gave a group that was there before another tempo or meter.
    rebased: bool,
    transitions: u32,
    beat_tick: bool,
    bar_tick: bool,
    /// The moments that this block begins on.
    on_beat: bool,
    on_half_bar: bool,
    on_bar: bool,
    on_end: bool,
}

impl Group {
    fn new(desc: SyncGroupDesc, stinger: Option<Arc<Clip>>) -> Self {
        Self {
            section: desc.active_section,
            stinger,
            section_bars: 0,
            bpm: 0.0,
            pos: 0,
            beat: 0,
            half_bar: 0,
            gate: Smoothed::new(if desc.playing { 1.0 } else { 0.0 }),
            gated: [1.0; 2],
            runs: false,
            rebased: false,
            transitions: 0,
            beat_tick: false,
            bar_tick: false,
            on_beat: false,
            on_half_bar: false,
            on_bar: false,
            on_end: false,
            desc,
        }
    }

    /// A stopped clock goes on until its stems have faded out.
    fn is_running(&self) -> bool {
        self.desc.playing || self.gate.value() > 0.0
    }

    fn beats_per_bar(&self) -> u64 {
        u64::from(self.desc.beats_per_bar.max(1))
    }

    fn beat_frames(&self, sr: f32) -> f64 {
        f64::from(sr) * 60.0 / self.bpm
    }

    fn bar_frames(&self, sr: f32) -> f64 {
        self.beat_frames(sr) * self.beats_per_bar() as f64
    }

    /// The first frame of a bar.
    fn bar_start(&self, bar: u64, sr: f32) -> u64 {
        boundary(bar * self.beats_per_bar(), self.beat_frames(sr))
    }

    /// Frames since a bar began.
    fn since_bar(&self, bar: u64, sr: f32) -> f64 {
        self.pos.saturating_sub(self.bar_start(bar, sr)) as f64
    }

    /// How many bars a stem plays before it begins its clip again.
    fn round_bars(
        &self,
        section: Option<NodeKey>,
        loop_bars: u32,
        clip: &Clip,
        pitch: f64,
        sr: f32,
    ) -> u64 {
        let bars = if loop_bars > 0 {
            u64::from(loop_bars)
        } else {
            let bars = clip.frames() as f64 / pitch / self.bar_frames(sr);
            let off = (bars - bars.round()).abs() * self.bar_frames(sr);
            if off <= BAR_SLACK * f64::from(sr) {
                bars.round() as u64
            } else {
                bars.ceil() as u64
            }
        };
        match (section, self.section_bars) {
            (Some(_), most @ 1..) => bars.clamp(1, most),
            _ => bars.max(1),
        }
    }

    fn look_up_section(&mut self, sections: &HashMap<NodeKey, SectionDesc>) {
        let section = self.section.and_then(|s| sections.get(&s));
        self.section_bars = section.map_or(0, |s| u64::from(s.bars));
        let bpm = section.map_or(0.0, |s| s.bpm);
        self.bpm = if bpm > 0.0 { bpm } else { self.desc.bpm }.clamp(20.0, 999.0);
    }

    /// Finds the beat and the half bar that `pos` is in.
    fn find_place(&mut self, sr: f32) {
        let find = |step: f64| {
            let mut n = (self.pos as f64 / step) as u64;
            while boundary(n + 1, step) <= self.pos {
                n += 1;
            }
            while n > 0 && boundary(n, step) > self.pos {
                n -= 1;
            }
            n
        };
        let half = self.bar_frames(sr) / 2.0;
        (self.beat, self.half_bar) = (find(self.beat_frames(sr)), find(half));
    }

    /// Notes which moments fall on the next frame.
    fn look_around(&mut self, sr: f32) {
        self.on_beat = self.pos == boundary(self.beat, self.beat_frames(sr));
        self.on_half_bar = self.pos == boundary(self.half_bar, self.bar_frames(sr) / 2.0);
        self.on_bar = self.on_beat && self.beat.is_multiple_of(self.beats_per_bar());
        self.on_end = self.on_bar
            && self.pos > 0
            && (self.section_bars == 0
                || (self.beat / self.beats_per_bar()).is_multiple_of(self.section_bars));
        self.beat_tick |= self.on_beat;
        self.bar_tick |= self.on_bar;
    }

    fn is_due(&self, q: Quantize) -> bool {
        match q {
            Quantize::Immediate => true,
            Quantize::Beat => self.on_beat,
            Quantize::HalfBar => self.on_half_bar,
            Quantize::Bar => self.on_bar,
            Quantize::End => self.on_end,
        }
    }

    /// Frames until the next beat or half bar.
    fn frames_ahead(&self, sr: f32) -> u64 {
        let beat = boundary(self.beat + 1, self.beat_frames(sr));
        let half = boundary(self.half_bar + 1, self.bar_frames(sr) / 2.0);
        beat.min(half).saturating_sub(self.pos).max(1)
    }

    fn advance(&mut self, frames: usize, sr: f32) {
        self.pos += frames as u64;
        if self.pos >= boundary(self.beat + 1, self.beat_frames(sr)) {
            self.beat += 1;
        }
        if self.pos >= boundary(self.half_bar + 1, self.bar_frames(sr) / 2.0) {
            self.half_bar += 1;
        }
    }

    fn clock(&self, sr: f32) -> ClockState {
        let bar = self.beat / self.beats_per_bar();
        ClockState {
            bar: bar.checked_rem(self.section_bars).unwrap_or(bar) as u32,
            beat: (self.beat % self.beats_per_bar()) as u32,
            beat_phase: (self.pos as f64 / self.beat_frames(sr) - self.beat as f64).clamp(0.0, 1.0),
            beat_tick: self.beat_tick,
            bar_tick: self.bar_tick,
            active_section: self.section,
            bpm: self.bpm,
            transitions: self.transitions,
        }
    }
}

fn stem_pitch(pitch: f32) -> f64 {
    f64::from(pitch.clamp(0.25, 4.0))
}

fn free_pitch(pitch: f32) -> f64 {
    f64::from(pitch.clamp(0.1, 4.0))
}

/// Where a voice goes.
#[derive(Clone, Copy)]
enum Out {
    Node(usize, NodeKey),
    /// A bus that only `set_bus_gain` or a `PlayParams` named.
    Named(usize),
    Master,
}

/// A one-shot, a loop started by hand, a stinger, or a tail.
struct Voice {
    /// Counts up. What the mixer started itself has the highest there is, and gives way last.
    id: u64,
    clip: Arc<Clip>,
    pos: f64,
    step: f64,
    gain: Smoothed,
    /// None until its first block.
    pan: Option<[f32; 2]>,
    side: Side,
    /// Frames until it begins.
    delay: usize,
    /// What it waits for before `delay` counts.
    wait: Option<(Quantize, Option<NodeKey>)>,
    looping: bool,
    out: Out,
    /// Goes when its gain is at 0.
    ending: bool,
}

#[derive(Clone, Copy)]
enum Side {
    Pan(f32),
    At(SpatialParams),
    /// Gains already worked out.
    Fixed([f32; 2]),
}

impl Side {
    fn gains(self, listener: ListenerPose) -> [f32; 2] {
        match self {
            Self::Pan(p) => {
                let (l, r) = pan_gains(p);
                [l * SQRT_2, r * SQRT_2]
            }
            Self::At(s) => spatial_gains(listener, s.position, s.ref_dist, s.max_dist).into(),
            Self::Fixed(g) => g,
        }
    }
}

/// A volume by name, from `Audio::set_bus_gain`.
struct Trim {
    name: String,
    gain: Smoothed,
    /// At the two ends of this block.
    now: [f32; 2],
}

/// Hides a step in the output: what was missing at the step is added, and fades within 3 ms.
#[derive(Default)]
struct Declick {
    last: [f32; 2],
    offset: [f32; 2],
    left: usize,
    length: usize,
    armed: bool,
}

impl Declick {
    fn process(&mut self, sound: &mut [[f32; 2]]) {
        if mem::take(&mut self.armed)
            && let Some(first) = sound.first()
        {
            self.offset = [self.last[0] - first[0], self.last[1] - first[1]];
            self.left = self.length;
        }
        for s in sound.iter_mut().take(self.left) {
            let k = (self.left as f32 / self.length as f32).powi(2);
            s[0] += self.offset[0] * k;
            s[1] += self.offset[1] * k;
            self.left -= 1;
        }
        if let Some(&last) = sound.last() {
            self.last = last;
        }
    }
}

pub(crate) struct Core {
    sr: f32,
    nodes: Vec<Node>,
    /// One for each node.
    buffers: Vec<Frames>,
    index: HashMap<NodeKey, usize>,
    ducks: Vec<Duck>,
    masters: Vec<usize>,
    groups: Vec<Group>,
    sections: HashMap<NodeKey, SectionDesc>,
    voices: Vec<Voice>,
    trims: Vec<Trim>,
    master: Smoothed,
    listener: ListenerPose,
    limiter: Limiter,
    declick: Declick,
    transitions: VecDeque<TransitionEvent>,
    trash: Vec<Trash>,
}

impl Core {
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate as f32;
        Self {
            sr,
            nodes: Vec::new(),
            buffers: Vec::new(),
            index: HashMap::new(),
            ducks: Vec::new(),
            masters: Vec::new(),
            groups: Vec::new(),
            sections: HashMap::new(),
            voices: Vec::with_capacity(MAX_VOICES),
            trims: Vec::new(),
            master: Smoothed::new(1.0),
            listener: ListenerPose::default(),
            limiter: Limiter::new(sample_rate),
            declick: Declick {
                length: (sr * 0.003) as usize,
                ..Declick::default()
            },
            transitions: VecDeque::with_capacity(16),
            trash: Vec::with_capacity(64),
        }
    }

    pub fn latency(&self) -> usize {
        self.limiter.latency()
    }

    // Messages

    /// The graph comes first, since commands may name what is new in it.
    pub fn receive(&mut self, plan: Option<Box<Plan>>, mut commands: Vec<Command>) {
        if let Some(plan) = plan {
            self.adopt(plan);
        }
        for command in &mut commands {
            self.obey(command);
        }
        if !commands.is_empty() {
            self.trash.push(Trash::Commands(commands));
        }
    }

    fn obey(&mut self, command: &mut Command) {
        match command {
            Command::Clip(name, clip) => self.change_clip(name, clip.as_ref()),
            Command::Play {
                id,
                clip,
                params,
                cap,
            } => self.play(*id, clip.clone(), params, *cap),
            Command::StopVoice(id) => {
                let sr = self.sr;
                (self.voices.iter_mut().filter(|v| v.id == *id)).for_each(|v| v.end(CUT, sr));
            }
            Command::StopAllVoices => {
                let sr = self.sr;
                self.voices.iter_mut().for_each(|v| v.end(CUT, sr));
            }
            Command::SetMasterGain(gain) => self.master.set_target(*gain, 0.03, self.sr),
            Command::SetBusGain {
                name,
                gain,
                fade_secs,
            } => {
                let i = self.trim(name);
                self.trims[i].gain.set_target(*gain, *fade_secs, self.sr);
            }
            Command::SetListener(pose) => self.listener = *pose,
        }
    }

    fn trim(&mut self, name: &str) -> usize {
        if let Some(i) = self.trims.iter().position(|t| t.name == name) {
            return i;
        }
        self.trims.push(Trim {
            name: name.into(),
            gain: Smoothed::new(1.0),
            now: [1.0; 2],
        });
        self.trims.len() - 1
    }

    fn change_clip(&mut self, name: &str, clip: Option<&Arc<Clip>>) {
        for node in &mut self.nodes {
            if node.kind.clip().is_some_and(|c| c == name) {
                self.declick.armed |= node.is_heard();
                let joins = node.clip.is_none();
                if let Some(old) = mem::replace(&mut node.clip, clip.cloned()) {
                    self.trash.push(Trash::Clip(old));
                }
                if joins {
                    node.fade_in(self.sr);
                }
            }
        }
        for group in &mut self.groups {
            let stinger = group.desc.queued.as_ref().and_then(|q| q.stinger.as_ref());
            if stinger.is_some_and(|s| s.as_str() == name)
                && let Some(old) = mem::replace(&mut group.stinger, clip.cloned())
            {
                self.trash.push(Trash::Clip(old));
            }
        }
    }

    fn bus(&self, name: &str) -> Option<Out> {
        let named = |n: &Node| matches!(&n.kind, NodeKind::Bus { name: b, .. } if **b == name);
        let i = self.nodes.iter().position(named)?;
        Some(Out::Node(i, self.nodes[i].key))
    }

    fn play(&mut self, id: u64, clip: Arc<Clip>, p: &PlayParams, cap: usize) {
        let out = match (p.bus, &p.bus_name) {
            (Some(key), _) => match self.index.get(&key) {
                Some(&i) => Out::Node(i, key),
                // Its bus went before it began.
                None => return self.trash.push(Trash::Clip(clip)),
            },
            (None, Some(name)) => self
                .bus(name)
                .unwrap_or_else(|| Out::Named(self.trim(name))),
            (None, None) => Out::Master,
        };
        if let Some(key) = p.bus {
            self.make_room_on(key, cap);
        }
        let voice = Voice {
            id,
            clip,
            pos: 0.0,
            step: free_pitch(p.pitch),
            gain: Smoothed::new(p.gain),
            pan: None,
            side: p.spatial.map_or(Side::Pan(p.pan), Side::At),
            delay: (p.delay_secs * self.sr).round() as usize,
            wait: (p.quantize != Quantize::Immediate).then_some((p.quantize, p.group)),
            looping: p.looping,
            out,
            ending: false,
        };
        self.add_voice(voice);
    }

    /// Ends the oldest voices on a node until fewer than `cap` are left.
    fn make_room_on(&mut self, key: NodeKey, cap: usize) {
        let there = |v: &&mut Voice| !v.ending && matches!(v.out, Out::Node(_, k) if k == key);
        let sr = self.sr;
        while self.voices.iter_mut().filter(there).count() >= cap.max(1) {
            let oldest = self.voices.iter_mut().filter(there).min_by_key(|v| v.id);
            oldest.expect("there is at least one").end(CUT, sr);
        }
    }

    fn add_voice(&mut self, voice: Voice) {
        if self.voices.len() == MAX_VOICES {
            // Prefer what is fading out anyway, then what isn't a loop, then the oldest.
            let i = (0..MAX_VOICES)
                .min_by_key(|&i| {
                    let v = &self.voices[i];
                    (!v.ending, v.looping, v.id)
                })
                .expect("there are voices");
            self.remove_voice(i);
            self.declick.armed = true;
        }
        self.voices.push(voice);
    }

    fn remove_voice(&mut self, i: usize) {
        let voice = self.voices.swap_remove(i);
        self.trash.push(Trash::Clip(voice.clip));
    }

    /// Exchanges the graph for a new one. Whatever is in both goes on as it was.
    fn adopt(&mut self, mut plan: Box<Plan>) {
        let sr = self.sr;
        for group in &mut plan.groups {
            let Some(old) = (self.groups.iter_mut()).find(|g| g.desc.key == group.desc.key) else {
                group.look_up_section(&plan.sections);
                continue;
            };
            group.section = old.section;
            if group.desc.seen != old.transitions {
                // A transition landed after this graph was read, and it may still ask for it.
                group.desc.queued = old.desc.queued.take();
                group.desc.active_section = old.section;
                mem::swap(&mut group.stinger, &mut old.stinger);
            }
            group.transitions = old.transitions;
            (group.beat_tick, group.bar_tick) = (old.beat_tick, old.bar_tick);
            (group.pos, group.beat, group.half_bar) = (old.pos, old.beat, old.half_bar);
            group.gate = old.gate;
            let open = if group.desc.playing { 1.0 } else { 0.0 };
            if old.pos == 0 {
                // Nothing was heard yet, and the first note shouldn't be softened.
                group.gate = Smoothed::new(open);
            }
            group.gate.set_target(open, CUT, sr);
            group.look_up_section(&plan.sections);
            if group.bpm != old.bpm || group.desc.beats_per_bar != old.desc.beats_per_bar {
                // The same beat at the new tempo.
                let beats = old.pos as f64 / old.beat_frames(sr);
                group.pos = (beats * group.beat_frames(sr)).round() as u64;
                group.find_place(sr);
                group.rebased = true;
                self.declick.armed = true;
            }
        }
        for node in &mut plan.nodes {
            let running = node.group.is_some_and(|g| plan.groups[g].pos > 0);
            let Some(&i) = self.index.get(&node.key) else {
                match node.kind {
                    NodeKind::Ambience { .. } => node.fade_in(sr),
                    NodeKind::Stem { .. } if running => node.fade_in(sr),
                    _ => {}
                }
                continue;
            };
            let old = &mut self.nodes[i];
            old.taken = true;
            node.gain = old.gain;
            node.duck = old.duck;
            node.pan = old.pan;
            node.cursor = old.cursor;
            node.peak = old.peak;
            node.rms = old.rms;
            (node.power, node.counted) = (old.power, old.counted);
            if mem::discriminant(&node.dsp) == mem::discriminant(&old.dsp)
                || matches!(node.dsp, Dsp::Kept)
            {
                mem::swap(&mut node.dsp, &mut old.dsp);
            }
            node.dsp.tune(&node.kind, sr);

            let same_clip = match (&node.clip, &old.clip) {
                (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                (None, None) => true,
                _ => false,
            };
            let same_course = match (&node.kind, &old.kind) {
                (
                    NodeKind::Stem {
                        pitch: a, group: g, ..
                    },
                    NodeKind::Stem {
                        pitch: b, group: h, ..
                    },
                ) => (a, g) == (b, h),
                _ => true,
            };
            self.declick.armed |= old.is_heard() && !(same_clip && same_course);
            // Bars of another group or tempo mean nothing here. If so, it is found out anew.
            if same_course && node.group.is_none_or(|g| !plan.groups[g].rebased) {
                node.began = old.began;
            }
            if !same_clip && old.clip.is_none() && running {
                node.fade_in(sr);
            }

            let waits = node.waits_for().is_some_and(|(g, _)| {
                let group = &plan.groups[g];
                let NodeKind::Stem { section, .. } = node.kind else {
                    return false;
                };
                group.desc.playing && (section.is_none() || section == group.section)
            });
            if !waits {
                node.fade_to_target(sr);
            }
        }
        for node in &plan.nodes {
            // A new way through the graph is a step in the sound, unless nothing came that way.
            let Some(old) = self.index.get(&node.key).map(|&i| &self.nodes[i]) else {
                continue;
            };
            let same = old.inputs.len() == node.inputs.len()
                && (old.inputs.iter().zip(&node.inputs)).all(|(a, b)| (a.1, a.2) == (b.1, b.2));
            let heard = old.inputs.iter().any(|&(i, ..)| self.nodes[i].is_heard())
                || node.inputs.iter().any(|&(i, ..)| plan.nodes[i].is_heard());
            self.declick.armed |= !same && heard;
        }
        self.declick.armed |= self.nodes.iter().any(|n| !n.taken && n.is_heard());
        for duck in &mut plan.ducks {
            if let Some(old) = self.ducks.iter().find(|d| d.ends == duck.ends) {
                duck.env = old.env;
            }
        }

        mem::swap(&mut self.nodes, &mut plan.nodes);
        mem::swap(&mut self.buffers, &mut plan.buffers);
        mem::swap(&mut self.index, &mut plan.index);
        mem::swap(&mut self.ducks, &mut plan.ducks);
        mem::swap(&mut self.masters, &mut plan.masters);
        mem::swap(&mut self.groups, &mut plan.groups);
        mem::swap(&mut self.sections, &mut plan.sections);
        self.trash.push(Trash::Plan(plan));

        for i in (0..self.voices.len()).rev() {
            match self.voices[i].out {
                Out::Node(_, key) => match self.index.get(&key) {
                    Some(&at) => self.voices[i].out = Out::Node(at, key),
                    None => {
                        self.declick.armed = true;
                        self.remove_voice(i);
                    }
                },
                Out::Named(t) => {
                    if let Some(out) = self.bus(&self.trims[t].name) {
                        self.voices[i].out = out;
                    }
                }
                Out::Master => {}
            }
        }

        for g in 0..self.groups.len() {
            // A rule moved `Playing` by hand.
            let asked = self.groups[g].desc.active_section;
            if asked != self.groups[g].section {
                self.enter_section(g, asked, CUT);
            }
        }
    }

    // The clock

    /// Leaves the present section and begins the next at its first bar.
    fn enter_section(&mut self, g: usize, to: Option<NodeKey>, crossfade: f32) {
        if self.groups[g].is_running() {
            for i in 0..self.nodes.len() {
                self.leave_tail(i, g, Some(crossfade));
            }
        }
        for node in &mut self.nodes {
            if node.group == Some(g) {
                node.began = None;
            }
        }
        let group = &mut self.groups[g];
        group.section = to;
        group.desc.active_section = to;
        (group.pos, group.beat, group.half_bar) = (0, 0, 0);
        group.look_up_section(&self.sections);
    }

    /// Lets a stem's sound go on by itself while the stem jumps back. With `crossfade` it is
    /// cut short by that, unless its loop had come to its end anyway.
    fn leave_tail(&mut self, i: usize, g: usize, crossfade: Option<f32>) {
        let node = &self.nodes[i];
        let NodeKind::Stem {
            section,
            pitch,
            loop_bars,
            ..
        } = node.kind
        else {
            return;
        };
        let group = &self.groups[g];
        let (Some(clip), Some(began)) = (&node.clip, node.began) else {
            return;
        };
        if node.group != Some(g)
            || node.gain.value() < 1e-4
            || (section.is_some() && section != group.section)
        {
            return;
        }
        let pitch = stem_pitch(pitch);
        let bars = group.round_bars(section, loop_bars, clip, pitch, self.sr);
        let at_end = group.pos >= group.bar_start(began + bars, self.sr);
        let pos = group.since_bar(began, self.sr) * pitch;
        let rest = clip.frames() as f64 - pos;
        // A few frames over are rounding, and the loop is seamless without them.
        if crossfade.is_none() && rest < 8.0 {
            return;
        }
        // A stem that leads nowhere isn't heard.
        let Some((to, key)) = node.output else {
            return;
        };
        let mut gain = Smoothed::new(node.gain.value() * group.gate.value());
        let long = rest > LONGEST_TAIL * f64::from(self.sr);
        let fade = match crossfade {
            Some(secs) if !at_end || long => Some(secs.max(CUT)),
            None if long => Some(0.05),
            _ => None,
        };
        if let Some(secs) = fade {
            gain.set_target(0.0, secs, self.sr);
        }
        let voice = Voice {
            id: u64::MAX,
            clip: clip.clone(),
            pos,
            step: pitch,
            gain,
            pan: None,
            side: Side::Fixed(node.pan.unwrap_or([1.0; 2])),
            delay: 0,
            wait: None,
            looping: false,
            out: Out::Node(to, key),
            ending: fade.is_some(),
        };
        self.add_voice(voice);
    }

    fn land_queued(&mut self, g: usize) {
        let Some(q) = self.groups[g].desc.queued.take() else {
            return;
        };
        let QueuedDesc {
            to_section,
            crossfade,
            stinger_gain,
            ..
        } = q;
        let from_section = self.groups[g].section;
        let stinger = self.groups[g].stinger.take();
        self.enter_section(g, Some(to_section), crossfade);
        let group = &mut self.groups[g];
        group.transitions = group.transitions.wrapping_add(1);
        group.look_around(self.sr);
        self.transitions.push_back(TransitionEvent {
            group: group.desc.key,
            from_section,
            to_section,
        });
        if let Some(clip) = stinger {
            let bus = |n: &Node| (n.group == Some(g)).then_some(n.output).flatten();
            let out = self.nodes.iter().find_map(bus);
            self.add_voice(Voice {
                id: u64::MAX,
                clip,
                pos: 0.0,
                step: 1.0,
                gain: Smoothed::new(stinger_gain.max(0.0)),
                pan: None,
                side: Side::Pan(0.0),
                delay: 0,
                wait: None,
                looping: false,
                out: out.map_or(Out::Master, |(i, k)| Out::Node(i, k)),
                ending: false,
            });
        }
    }

    /// Finds the bar at which a stem began its present round. When a new round begins, the rest
    /// of its clip rings on over it.
    fn find_round(&mut self, i: usize) {
        let node = &self.nodes[i];
        let NodeKind::Stem {
            section,
            pitch,
            loop_bars,
            ..
        } = node.kind
        else {
            return;
        };
        let (Some(g), Some(clip)) = (node.group, &node.clip) else {
            return;
        };
        let group = &self.groups[g];
        if !group.runs || (node.began.is_some() && !group.on_bar) {
            return;
        }
        if section.is_some() && section != group.section {
            self.nodes[i].began = None;
            return;
        }
        let bars = group.round_bars(section, loop_bars, clip, stem_pitch(pitch), self.sr);
        let bar = group.beat / group.beats_per_bar();
        let into = match (section, group.section_bars) {
            (Some(_), bars @ 1..) => bar % bars,
            _ => bar,
        };
        let began = Some(bar - into % bars);
        if node.began != began {
            self.leave_tail(i, g, None);
            self.nodes[i].began = began;
        }
    }

    /// Everything that happens between two blocks: sections, waiting gains, waiting voices.
    fn keep_time(&mut self) {
        let sr = self.sr;
        for g in 0..self.groups.len() {
            let group = &mut self.groups[g];
            group.runs = group.is_running();
            if !group.runs {
                continue;
            }
            group.look_around(sr);
            if group.desc.playing
                && (group.desc.queued.as_ref()).is_some_and(|q| group.is_due(q.quantize))
            {
                self.land_queued(g);
            }
        }
        for i in 0..self.nodes.len() {
            self.find_round(i);
        }
        for node in &mut self.nodes {
            if let Some((g, q)) = node.waits_for()
                && self.groups[g].is_running()
                && self.groups[g].is_due(q)
            {
                node.fade_to_target(sr);
            }
        }
        for voice in &mut self.voices {
            if let Some((q, key)) = voice.wait {
                let group = match key {
                    Some(k) => self.groups.iter().find(|g| g.desc.key == k),
                    None => self.groups.first(),
                };
                if group.is_none_or(|g| !g.is_running() || g.is_due(q)) {
                    voice.wait = None;
                }
            }
        }
    }

    // Sound

    pub fn render(&mut self, out: &mut [f32]) {
        let (mut rest, _) = out.as_chunks_mut::<2>();
        while !rest.is_empty() {
            self.keep_time();
            let ahead = (self.groups.iter())
                .filter(|g| g.runs)
                .map(|g| g.frames_ahead(self.sr) as usize)
                .min();
            let frames = rest.len().min(BLOCK).min(ahead.unwrap_or(BLOCK));
            let (block, more) = rest.split_at_mut(frames);
            self.render_block(block);
            for group in self.groups.iter_mut().filter(|g| g.runs) {
                group.advance(frames, self.sr);
            }
            rest = more;
        }
    }

    fn render_block(&mut self, out: &mut [[f32; 2]]) {
        let frames = out.len();
        for node in &mut self.nodes {
            node.filled = false;
        }
        for trim in &mut self.trims {
            trim.now = trim.gain.ramp(frames);
        }
        for group in &mut self.groups {
            group.gated = group.gate.ramp(frames);
        }
        out.fill([0.0; 2]);
        self.render_voices(out);
        for node in &mut self.nodes {
            node.duck_goal = 1.0;
        }
        // By the last block's peaks, 3 ms ago, so that it doesn't matter who comes first in the order.
        for duck in &mut self.ducks {
            let peak = self.nodes[duck.trigger].peak;
            let gain = duck.env.step(peak, &duck.shape, frames, self.sr);
            self.nodes[duck.target].duck_goal *= gain;
        }
        for i in 0..self.nodes.len() {
            self.render_node(i, frames);
        }
        for &i in &self.masters {
            if self.nodes[i].filled {
                add(out, &self.buffers[i][..frames], 1.0);
            }
        }
        let master = self.master.ramp(frames);
        scale(out, master);
        self.declick.process(out);
        for s in out {
            // A broken number would stay in the limiter for good.
            *s = self
                .limiter
                .process(s.map(|x| if x.is_finite() { x } else { 0.0 }));
        }
    }

    fn render_voices(&mut self, direct: &mut [[f32; 2]]) {
        let frames = direct.len();
        for i in (0..self.voices.len()).rev() {
            let voice = &mut self.voices[i];
            let mut done = voice.ending && voice.gain.value() <= 0.0;
            if !done && voice.wait.is_none() {
                if voice.delay >= frames {
                    voice.delay -= frames;
                    continue;
                }
                let start = mem::take(&mut voice.delay);
                let (sound, trim) = match voice.out {
                    Out::Node(n, _) => {
                        let node = &mut self.nodes[n];
                        if !mem::replace(&mut node.filled, true) {
                            self.buffers[n][..frames].fill([0.0; 2]);
                        }
                        (&mut self.buffers[n][start..frames], [1.0; 2])
                    }
                    Out::Named(t) => (&mut direct[start..], self.trims[t].now),
                    Out::Master => (&mut direct[start..], [1.0; 2]),
                };
                done = voice.render(sound, trim, self.listener, self.sr);
            }
            if done {
                self.remove_voice(i);
            }
        }
    }

    fn render_node(&mut self, i: usize, frames: usize) {
        let (before, rest) = self.nodes.split_at_mut(i);
        let node = &mut rest[0];
        let (ready, own) = self.buffers.split_at_mut(i);
        let own = &mut own[0][..frames];
        if !node.filled {
            own.fill([0.0; 2]);
        }
        for &(from, _, gain) in &node.inputs {
            if before[from].filled {
                node.filled = true;
                add(own, &ready[from][..frames], gain);
            }
        }

        let mut gate = [1.0; 2];
        if let Some(clip) = &node.clip
            && !node.gain.is_silent()
        {
            let (side, step, pos) = match node.kind {
                NodeKind::Ambience {
                    pitch,
                    pan,
                    spatial,
                    ..
                } => (
                    spatial.map_or(Side::Pan(pan), Side::At),
                    free_pitch(pitch),
                    None,
                ),
                NodeKind::Stem { pitch, pan, .. } => {
                    let step = stem_pitch(pitch);
                    let pos = node.group.map(|g| {
                        let group = &self.groups[g];
                        gate = group.gated;
                        node.began
                            .filter(|_| group.runs)
                            .map(|began| group.since_bar(began, self.sr) * step)
                    });
                    (Side::Pan(pan), step, pos)
                }
                _ => unreachable!("only stems and ambiences have clips"),
            };
            let pan = follow(&mut node.pan, side.gains(self.listener), frames, self.sr);
            match pos {
                None => {
                    node.cursor = mix(clip, node.cursor, step, true, own, pan);
                    node.filled = true;
                }
                Some(Some(pos)) => {
                    mix(clip, pos, step, false, own, pan);
                    node.filled = true;
                }
                // Another section is playing.
                Some(None) => {}
            }
        }

        if node.filled || node.dsp.is_ringing() {
            node.filled = true;
            node.dsp.process(own, self.sr);
        }

        let mut gain = node.gain.ramp(frames);
        let duck = [mem::replace(&mut node.duck, node.duck_goal), node.duck_goal];
        for (k, g) in gain.iter_mut().enumerate() {
            *g *= duck[k] * gate[k];
        }
        if let NodeKind::Bus { name, .. } = &node.kind
            && let Some(trim) = self.trims.iter().find(|t| t.name == **name)
        {
            gain = [gain[0] * trim.now[0], gain[1] * trim.now[1]];
        }
        node.counted += frames as u32;
        node.peak = 0.0;
        if gain == [0.0; 2] {
            node.filled = false;
        }
        if node.filled {
            scale(own, gain);
            let mut power = 0.0;
            for s in own.iter() {
                node.peak = node.peak.max(s[0].abs()).max(s[1].abs());
                power += s[0] * s[0] + s[1] * s[1];
            }
            node.power += f64::from(power) * 0.5;
        }
    }

    /// Reports to the main thread, and gives it what is to be freed.
    pub fn publish(&mut self, outbox: &mut Outbox) {
        outbox
            .clocks
            .retain(|(k, _)| self.groups.iter().any(|g| g.desc.key == *k));
        for group in &mut self.groups {
            let mut clock = group.clock(self.sr);
            (group.beat_tick, group.bar_tick) = (false, false);
            match (outbox.clocks.iter_mut()).find(|(k, _)| *k == group.desc.key) {
                Some((_, old)) => {
                    clock.beat_tick |= old.beat_tick;
                    clock.bar_tick |= old.bar_tick;
                    *old = clock;
                }
                None => outbox.clocks.push((group.desc.key, clock)),
            }
        }
        outbox.rms.clear();
        for node in &mut self.nodes {
            if node.counted > 0 {
                node.rms = (node.power / f64::from(node.counted)).sqrt() as f32;
                (node.power, node.counted) = (0.0, 0);
            }
            outbox.rms.push((node.key, node.rms));
        }
        outbox.transitions.extend(self.transitions.drain(..));
        outbox.active_voices = self.voices.len();
        if outbox.trash.is_empty() {
            mem::swap(&mut outbox.trash, &mut self.trash);
        } else {
            outbox.trash.append(&mut self.trash);
        }
    }
}

impl Voice {
    fn end(&mut self, secs: f32, sr: f32) {
        if !self.ending {
            self.ending = true;
            self.gain.set_target(0.0, secs, sr);
            if self.wait.is_some() || self.delay > 0 {
                self.gain = Smoothed::new(0.0);
            }
        }
    }

    /// Adds itself to `out`. Returns whether it is over.
    fn render(
        &mut self,
        out: &mut [[f32; 2]],
        trim: [f32; 2],
        listener: ListenerPose,
        sr: f32,
    ) -> bool {
        let [mut left, mut right] = follow(&mut self.pan, self.side.gains(listener), out.len(), sr);
        let gain = self.gain.ramp(out.len());
        for k in 0..2 {
            left[k] *= gain[k] * trim[k];
            right[k] *= gain[k] * trim[k];
        }
        let sides = [left, right];
        self.pos = mix(&self.clip, self.pos, self.step, self.looping, out, sides);
        let end = self.clip.frames() as f64;
        !self.looping && self.pos >= end + RELEASE as f64 * self.step
    }
}

/// Moves the two sides' gains towards `goal`, most of the way within 15 ms. Returns each side's
/// gain at the two ends of the block.
fn follow(now: &mut Option<[f32; 2]>, goal: [f32; 2], frames: usize, sr: f32) -> [[f32; 2]; 2] {
    let from = now.unwrap_or(goal);
    let k = 1.0 - (-(frames as f32) / (0.015 * sr)).exp();
    let to = [0, 1].map(|c| from[c] + (goal[c] - from[c]) * k);
    *now = Some(to);
    [[from[0], to[0]], [from[1], to[1]]]
}

/// Adds a clip to `out` from `pos` on, `sides` being the gains of left and right at the two ends.
/// Returns the position after it. A clip that isn't looped and ends above silence is let down
/// over a few frames.
fn mix(
    clip: &Clip,
    mut pos: f64,
    step: f64,
    looped: bool,
    out: &mut [[f32; 2]],
    sides: [[f32; 2]; 2],
) -> f64 {
    let frames = clip.frames();
    if frames == 0 {
        return pos + step * out.len() as f64;
    }
    let end = frames as f64;
    let whole = step == 1.0 && pos.fract() == 0.0;
    let slope = sides.map(|[from, to]| (to - from) / out.len() as f32);
    for (k, s) in out.iter_mut().enumerate() {
        if looped && pos >= end {
            pos %= end;
        }
        let x = if pos < end {
            if whole {
                clip.frame(pos as usize)
            } else {
                clip.between(pos)
            }
        } else {
            let over = 1.0 - ((pos - end) / step) as f32 / RELEASE as f32;
            if over <= 0.0 {
                break;
            }
            clip.frame(frames - 1).map(|x| x * over)
        };
        s[0] += x[0] * (sides[0][0] + slope[0] * k as f32);
        s[1] += x[1] * (sides[1][0] + slope[1] * k as f32);
        pos += step;
    }
    pos
}

fn add(to: &mut [[f32; 2]], from: &[[f32; 2]], gain: f32) {
    for (t, f) in to.iter_mut().zip(from) {
        t[0] += f[0] * gain;
        t[1] += f[1] * gain;
    }
}

fn scale(sound: &mut [[f32; 2]], [from, to]: [f32; 2]) {
    if from == 1.0 && to == 1.0 {
        return;
    }
    let slope = (to - from) / sound.len() as f32;
    for (k, s) in sound.iter_mut().enumerate() {
        let gain = from + slope * k as f32;
        s[0] *= gain;
        s[1] *= gain;
    }
}
