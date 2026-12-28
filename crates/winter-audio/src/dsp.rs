//! Zero-allocation real-time DSP primitives for the mixer thread.

use std::{
    collections::VecDeque,
    f32::consts::{FRAC_PI_2, PI},
};

use glam::Vec3;

/// The shortest that a gain may take to change, in seconds. Below about this it clicks.
pub const SHORTEST_FADE: f32 = 0.005;

/// A value that moves to its target in a straight line.
#[derive(Clone, Copy, Debug)]
pub struct Smoothed {
    current: f32,
    target: f32,
    step: f32,
    remaining: u32,
}

impl Smoothed {
    pub fn new(initial: f32) -> Self {
        Self {
            current: initial,
            target: initial,
            step: 0.0,
            remaining: 0,
        }
    }

    pub fn set_target(&mut self, target: f32, fade_secs: f32, sample_rate: f32) {
        if (self.target - target).abs() < 1e-6 {
            return;
        }
        self.target = target;
        let samples = (fade_secs.max(SHORTEST_FADE) * sample_rate)
            .round()
            .max(1.0);
        self.step = (target - self.current) / samples;
        self.remaining = samples as u32;
    }

    #[inline]
    pub fn next(&mut self) -> f32 {
        self.ramp(1)[1]
    }

    /// Moves on by `frames`, and says where it was before and where it is now.
    #[inline]
    pub fn ramp(&mut self, frames: usize) -> [f32; 2] {
        let from = self.current;
        if self.remaining > frames as u32 {
            self.current += self.step * frames as f32;
            self.remaining -= frames as u32;
        } else {
            self.current = self.target;
            self.remaining = 0;
        }
        [from, self.current]
    }

    #[inline]
    pub fn value(&self) -> f32 {
        self.current
    }

    #[inline]
    pub fn is_silent(&self) -> bool {
        self.current <= 1e-6 && self.target <= 1e-6
    }
}

#[inline]
fn flush_denormal(x: f32) -> f32 {
    if x.abs() < 1e-20 { 0.0 } else { x }
}

/// About -100 dB. What stays below it counts as silence.
const QUIET: f32 = 1e-5;

/// Filter response mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterMode {
    Low,
    High,
    Band,
}

/// Stereo Cytomic State-Variable Filter (stable under fast live cutoff sweeps).
#[derive(Clone, Debug)]
pub struct SvfStereo {
    mode: FilterMode,
    cutoff: Smoothed,
    q: Smoothed,
    ic1_l: f32,
    ic2_l: f32,
    ic1_r: f32,
    ic2_r: f32,
}

impl SvfStereo {
    pub fn new(mode: FilterMode, cutoff: f32, q: f32) -> Self {
        Self {
            mode,
            cutoff: Smoothed::new(cutoff),
            q: Smoothed::new(q),
            ic1_l: 0.0,
            ic2_l: 0.0,
            ic1_r: 0.0,
            ic2_r: 0.0,
        }
    }

    /// Whether it still has something to say after its input has gone quiet.
    pub fn is_ringing(&self) -> bool {
        [self.ic1_l, self.ic2_l, self.ic1_r, self.ic2_r]
            .iter()
            .any(|s| s.abs() > QUIET)
    }

    pub fn set_params(&mut self, mode: FilterMode, cutoff: f32, q: f32, fade: f32, sr: f32) {
        self.mode = mode;
        self.cutoff
            .set_target(cutoff.clamp(20.0, sr * 0.45), fade, sr);
        self.q.set_target(q.clamp(0.35, 14.0), fade, sr);
    }

    #[inline]
    pub fn process(&mut self, l: f32, r: f32, sr: f32) -> (f32, f32) {
        let fc = self.cutoff.next().clamp(20.0, sr * 0.45);
        let q = self.q.next().clamp(0.35, 14.0);
        let g = (PI * fc / sr).tan();
        let k = 1.0 / q;
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;

        let v3l = l - self.ic2_l;
        let v1l = a1 * self.ic1_l + a2 * v3l;
        let v2l = self.ic2_l + a2 * self.ic1_l + a3 * v3l;
        self.ic1_l = flush_denormal(2.0 * v1l - self.ic1_l);
        self.ic2_l = flush_denormal(2.0 * v2l - self.ic2_l);

        let v3r = r - self.ic2_r;
        let v1r = a1 * self.ic1_r + a2 * v3r;
        let v2r = self.ic2_r + a2 * self.ic1_r + a3 * v3r;
        self.ic1_r = flush_denormal(2.0 * v1r - self.ic1_r);
        self.ic2_r = flush_denormal(2.0 * v2r - self.ic2_r);

        match self.mode {
            FilterMode::Low => (v2l, v2r),
            FilterMode::Band => (v1l, v1r),
            FilterMode::High => (l - k * v1l - v2l, r - k * v1r - v2r),
        }
    }
}

/// Stereo Schroeder/Freeverb tank with live smoothed room size, damping, and wet mix.
#[derive(Clone, Debug)]
pub struct ReverbStereo {
    combs_l: [Comb; 4],
    combs_r: [Comb; 4],
    ap_l: [AllPass; 2],
    ap_r: [AllPass; 2],
    room: Smoothed,
    damping: Smoothed,
    wet: Smoothed,
    /// How long both input and output have been quiet.
    quiet_frames: u32,
    /// Longer than the longest comb, so that nothing is still under way in one.
    quiet_limit: u32,
}

#[derive(Clone, Debug)]
struct Comb {
    buf: Vec<f32>,
    idx: usize,
    store: f32,
}

impl Comb {
    fn new(len: usize) -> Self {
        Self {
            buf: vec![0.0; len.max(1)],
            idx: 0,
            store: 0.0,
        }
    }

    #[inline]
    fn step(&mut self, input: f32, fb: f32, damp: f32) -> f32 {
        let out = self.buf[self.idx];
        self.store = flush_denormal(out * (1.0 - damp) + self.store * damp);
        self.buf[self.idx] = flush_denormal(input + self.store * fb);
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        out
    }
}

#[derive(Clone, Debug)]
struct AllPass {
    buf: Vec<f32>,
    idx: usize,
}

impl AllPass {
    fn new(len: usize) -> Self {
        Self {
            buf: vec![0.0; len.max(1)],
            idx: 0,
        }
    }

    #[inline]
    fn step(&mut self, input: f32) -> f32 {
        let delayed = self.buf[self.idx];
        let out = delayed - input * 0.5;
        self.buf[self.idx] = flush_denormal(input + delayed * 0.5);
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        out
    }
}

impl ReverbStereo {
    pub fn new(sr: u32, room: f32, damping: f32, wet: f32) -> Self {
        let scale = sr as f32 / 44100.0;
        let s = |n: usize| ((n as f32 * scale).round() as usize).max(16);
        let quiet_limit = sr / 10;
        Self {
            combs_l: [
                Comb::new(s(1116)),
                Comb::new(s(1277)),
                Comb::new(s(1422)),
                Comb::new(s(1557)),
            ],
            combs_r: [
                Comb::new(s(1139)),
                Comb::new(s(1300)),
                Comb::new(s(1445)),
                Comb::new(s(1580)),
            ],
            ap_l: [AllPass::new(s(225)), AllPass::new(s(556))],
            ap_r: [AllPass::new(s(248)), AllPass::new(s(579))],
            room: Smoothed::new(room.clamp(0.1, 0.94)),
            damping: Smoothed::new(damping.clamp(0.05, 0.9)),
            wet: Smoothed::new(wet.clamp(0.0, 1.0)),
            quiet_frames: quiet_limit,
            quiet_limit,
        }
    }

    pub fn is_ringing(&self) -> bool {
        self.quiet_frames < self.quiet_limit
    }

    pub fn set_params(&mut self, room: f32, damping: f32, wet: f32, fade: f32, sr: f32) {
        self.room.set_target(room.clamp(0.1, 0.94), fade, sr);
        self.damping.set_target(damping.clamp(0.05, 0.9), fade, sr);
        self.wet.set_target(wet.clamp(0.0, 1.0), fade, sr);
    }

    #[inline]
    pub fn process(&mut self, l: f32, r: f32) -> (f32, f32) {
        let fb = self.room.next();
        let damp = self.damping.next();
        let wet = self.wet.next();
        let mono = (l + r) * 0.25;
        let mut wl = 0.0;
        let mut wr = 0.0;
        for c in &mut self.combs_l {
            wl += c.step(mono, fb, damp);
        }
        for c in &mut self.combs_r {
            wr += c.step(mono, fb, damp);
        }
        for ap in &mut self.ap_l {
            wl = ap.step(wl);
        }
        for ap in &mut self.ap_r {
            wr = ap.step(wr);
        }
        if l.abs().max(r.abs()).max(wl.abs()).max(wr.abs()) < QUIET {
            self.quiet_frames = self.quiet_frames.saturating_add(1);
        } else {
            self.quiet_frames = 0;
        }
        let dry = 1.0 - wet * 0.35;
        (l * dry + wl * wet, r * dry + wr * wet)
    }
}

/// Stereo echo / ping-pong delay line (up to 2.0 seconds).
#[derive(Clone, Debug)]
pub struct DelayStereo {
    buf_l: Vec<f32>,
    buf_r: Vec<f32>,
    write: usize,
    time_samples: Smoothed,
    feedback: Smoothed,
    wet: Smoothed,
    /// How long nothing worth hearing has been written into the line.
    quiet_frames: usize,
}

impl DelayStereo {
    pub fn new(sr: u32, time_secs: f32, feedback: f32, wet: f32) -> Self {
        let cap = (sr as usize * 2).max(2048);
        let init_samps = (time_secs.clamp(0.005, 1.95) * sr as f32).min((cap - 2) as f32);
        Self {
            buf_l: vec![0.0; cap],
            buf_r: vec![0.0; cap],
            write: 0,
            time_samples: Smoothed::new(init_samps),
            feedback: Smoothed::new(feedback.clamp(0.0, 0.92)),
            wet: Smoothed::new(wet.clamp(0.0, 1.0)),
            quiet_frames: cap,
        }
    }

    pub fn is_ringing(&self) -> bool {
        self.quiet_frames < self.buf_l.len()
    }

    pub fn set_params(&mut self, time_secs: f32, feedback: f32, wet: f32, fade: f32, sr: f32) {
        let max_s = (self.buf_l.len() - 2) as f32;
        let samps = (time_secs.clamp(0.005, 1.95) * sr).min(max_s);
        self.time_samples.set_target(samps, fade, sr);
        self.feedback
            .set_target(feedback.clamp(0.0, 0.92), fade, sr);
        self.wet.set_target(wet.clamp(0.0, 1.0), fade, sr);
    }

    #[inline]
    pub fn process(&mut self, l: f32, r: f32) -> (f32, f32) {
        let cap = self.buf_l.len();
        let delay = self.time_samples.next().clamp(1.0, (cap - 2) as f32);
        let fb = self.feedback.next();
        let wet = self.wet.next();

        let read_pos = self.write as f32 - delay;
        let wrapped = if read_pos < 0.0 {
            read_pos + cap as f32
        } else {
            read_pos
        };
        let i0 = (wrapped as usize) % cap;
        let i1 = (i0 + 1) % cap;
        let frac = wrapped - wrapped.floor();

        let dl = self.buf_l[i0] + (self.buf_l[i1] - self.buf_l[i0]) * frac;
        let dr = self.buf_r[i0] + (self.buf_r[i1] - self.buf_r[i0]) * frac;

        // Subtle stereo cross-feedback for spacious echoes
        self.buf_l[self.write] = flush_denormal(l + (dl * 0.72 + dr * 0.28) * fb);
        self.buf_r[self.write] = flush_denormal(r + (dr * 0.72 + dl * 0.28) * fb);
        if self.buf_l[self.write].abs() < QUIET && self.buf_r[self.write].abs() < QUIET {
            self.quiet_frames = self.quiet_frames.saturating_add(1);
        } else {
            self.quiet_frames = 0;
        }
        self.write += 1;
        if self.write >= cap {
            self.write = 0;
        }
        (l + dl * wet, r + dr * wet)
    }
}

/// How far a `Ducks` edge has turned its target down.
#[derive(Clone, Copy, Debug, Default)]
pub struct DuckerEnv {
    /// The loudest that the trigger has been, falling slowly, so that a low note doesn't open and
    /// close the duck with every swing of its wave.
    level: f32,
    env: f32,
}

/// What a duck is set to. See `Ducks` in `audio.gm`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DuckShape {
    pub amount: f32,
    pub attack: f32,
    pub release: f32,
    pub threshold: f32,
}

impl DuckerEnv {
    /// Moves on by one block in which the trigger peaked at `peak`. Returns the target's gain.
    pub fn step(&mut self, peak: f32, shape: &DuckShape, frames: usize, sr: f32) -> f32 {
        let after = |secs: f32| (-(frames as f32) / (secs * sr)).exp();
        self.level = peak.max(self.level * after(0.04));
        let goal = if self.level > shape.threshold {
            1.0
        } else {
            0.0
        };
        let time = if goal > self.env {
            shape.attack.max(0.002)
        } else {
            shape.release.max(0.01)
        };
        self.env = flush_denormal(goal + after(time) * (self.env - goal));
        1.0 - self.env * shape.amount.clamp(0.0, 1.0)
    }
}

/// The loudest that the mix may come out, about -0.3 dB.
pub const CEILING: f32 = 0.97;

/// Turns the mix down before a peak arrives, and up again after it. Below the ceiling it changes
/// nothing. The sound comes out `latency` frames late.
#[derive(Debug)]
pub struct Limiter {
    line: Vec<[f32; 2]>,
    /// The last gains, which are averaged so that turning down takes the whole of the look-ahead.
    gains: Vec<f32>,
    sum: f32,
    at: usize,
    /// The gains that recent peaks need, as (frame, gain). Falling away at the front, rising.
    needs: VecDeque<(u64, f32)>,
    frame: u64,
    env: f32,
    release: f32,
    /// Frames in a row for which nothing had to be turned down.
    idle: usize,
}

impl Limiter {
    pub fn new(sr: u32) -> Self {
        let len = (sr as f32 * 0.003).ceil() as usize;
        Self {
            line: vec![[0.0; 2]; len],
            gains: vec![1.0; len],
            sum: len as f32,
            at: 0,
            needs: VecDeque::with_capacity(len + 1),
            frame: 0,
            env: 1.0,
            release: 1.0 - (-1.0 / (0.08 * sr as f32)).exp(),
            idle: len,
        }
    }

    pub fn latency(&self) -> usize {
        self.line.len() - 1
    }

    #[inline]
    pub fn process(&mut self, input: [f32; 2]) -> [f32; 2] {
        let len = self.line.len();
        self.frame += 1;
        let peak = input[0].abs().max(input[1].abs());
        if peak > CEILING {
            let need = CEILING / peak;
            while self.needs.back().is_some_and(|&(_, g)| g >= need) {
                self.needs.pop_back();
            }
            self.needs.push_back((self.frame, need));
        }
        if let Some(&(frame, _)) = self.needs.front()
            && frame + len as u64 <= self.frame
        {
            self.needs.pop_front();
        }
        let goal = self.needs.front().map_or(1.0, |&(_, g)| g);
        self.env = if goal < self.env {
            goal
        } else {
            self.env + (goal - self.env) * self.release
        };
        if self.env > 0.9999 {
            self.env = 1.0;
        }

        self.line[self.at] = input;
        self.sum += self.env - self.gains[self.at];
        self.gains[self.at] = self.env;
        self.idle = if self.env == 1.0 { self.idle + 1 } else { 0 };
        self.at += 1;
        if self.at == len {
            self.at = 0;
            // Adding and taking away for hours would let rounding errors pile up.
            self.sum = self.gains.iter().sum();
        }
        let out = self.line[self.at];
        if self.idle >= len {
            return out;
        }
        let gain = self.sum / len as f32;
        out.map(|s| (s * gain).clamp(-1.0, 1.0))
    }
}

/// Equal-power stereo panner (`pan` in -1..+1).
#[inline]
pub fn pan_gains(pan: f32) -> (f32, f32) {
    let angle = (pan.clamp(-1.0, 1.0) + 1.0) * 0.5 * FRAC_PI_2;
    (angle.cos(), angle.sin())
}

/// Listener frame for 2D/3D spatial audio.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ListenerPose {
    pub position: Vec3,
    pub forward: Vec3,
    pub right: Vec3,
}

impl Default for ListenerPose {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            forward: Vec3::NEG_Z,
            right: Vec3::X,
        }
    }
}

/// Computes `(left_gain, right_gain)` from a 2D/3D source position relative to listener.
pub fn spatial_gains(
    listener: ListenerPose,
    source: Vec3,
    ref_dist: f32,
    max_dist: f32,
) -> (f32, f32) {
    let delta = source - listener.position;
    let dist = delta.length();
    let ref_d = ref_dist.max(0.05);
    let max_d = max_dist.max(ref_d + 0.1);
    let atten = if dist >= max_d {
        0.0
    } else if dist <= ref_d {
        1.0
    } else {
        // Smooth inverse-clamped rolloff reaching 0 cleanly at max_d
        let linear_fade = 1.0 - ((dist - ref_d) / (max_d - ref_d));
        let inv = ref_d / dist;
        inv * linear_fade
    };
    // Within `ref_dist` the side fades out, so that what passes through the listener doesn't jump
    // from one ear to the other.
    let pan = delta.dot(listener.right.normalize_or(Vec3::X)) / dist.max(ref_d);
    let (gl, gr) = pan_gains(pan);
    (gl * atten, gr * atten)
}
