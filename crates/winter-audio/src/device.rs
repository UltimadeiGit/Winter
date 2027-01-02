//! Sound out of the machine's default output device, whatever becomes of that device.

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

use cpal::{
    FromSample, SampleFormat, SizedSample, Stream, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};

use crate::{Audio, Error, decode::cubic};

/// How often to look whether the device is still the default one, and still asks for sound.
const LOOK: Duration = Duration::from_millis(500);
/// How long to go without a device before trying again.
const RETRY: Duration = Duration::from_secs(2);

/// Plays an [`Audio`] for as long as this value lives.
///
/// A thread of its own holds the device. If that is unplugged, or another becomes the default, the
/// thread moves over within a second or so. Without any device it goes on rendering into nothing,
/// so that music keeps its time and queued sections still land.
pub struct LiveOutput {
    stop: Option<Sender<()>>,
    thread: Option<JoinHandle<()>>,
    playing: Arc<AtomicBool>,
}

impl LiveOutput {
    /// Makes a mixer at the default device's rate, or at 48 kHz without one, and plays it. Never fails.
    pub fn open() -> (Arc<Audio>, Self) {
        let rate = cpal::default_host()
            .default_output_device()
            .and_then(|d| d.default_output_config().ok())
            .map_or(48_000, |c| c.sample_rate().0);
        let audio = Audio::new(rate);
        let live = Self::play(audio.clone());
        (audio, live)
    }

    /// Plays a mixer that is there already, from where it is. Dropping what this returns and calling
    /// it again later is a pause, in which nothing is rendered. Never fails.
    pub fn play(audio: Arc<Audio>) -> Self {
        let playing = Arc::new(AtomicBool::new(false));
        let (stop, stopped) = mpsc::channel();
        let thread = {
            let playing = playing.clone();
            std::thread::Builder::new()
                .name("winter-audio".into())
                .spawn(move || supervise(&audio, &stopped, &playing))
                .inspect_err(|e| eprintln!("winter-audio: no sound: {e}"))
                .ok()
        };
        Self {
            stop: Some(stop),
            thread,
            playing,
        }
    }

    /// Whether a device is playing just now.
    pub fn is_playing(&self) -> bool {
        self.playing.load(Ordering::Relaxed)
    }
}

impl Drop for LiveOutput {
    fn drop(&mut self) {
        self.stop.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// What the callback tells the thread.
#[derive(Default)]
struct Signs {
    broken: AtomicBool,
    calls: AtomicU32,
}

/// Holds one device after another until it is told to stop.
fn supervise(audio: &Arc<Audio>, stopped: &Receiver<()>, playing: &AtomicBool) {
    let mut last_error = String::new();
    loop {
        match open_stream(audio) {
            Ok((stream, name, signs)) => {
                last_error.clear();
                playing.store(true, Ordering::Relaxed);
                let stop = watch(&name, &signs, stopped);
                playing.store(false, Ordering::Relaxed);
                drop(stream);
                if stop {
                    return;
                }
            }
            Err(e) => {
                let error = e.to_string();
                if error != last_error {
                    eprintln!("winter-audio: silent for now: {error}");
                    last_error = error;
                }
                if play_to_nobody(audio, stopped) {
                    return;
                }
            }
        }
    }
}

/// Waits until the device is no longer the right one. Returns whether to stop for good.
fn watch(name: &str, signs: &Signs, stopped: &Receiver<()>) -> bool {
    let mut calls = 0;
    let mut quiet_looks = 0;
    loop {
        match stopped.recv_timeout(LOOK) {
            Err(RecvTimeoutError::Timeout) => {}
            _ => return true,
        }
        let now = signs.calls.load(Ordering::Relaxed);
        quiet_looks = if now == calls { quiet_looks + 1 } else { 0 };
        calls = now;
        let default = cpal::default_host()
            .default_output_device()
            .and_then(|d| d.name().ok());
        if signs.broken.load(Ordering::Relaxed)
            || quiet_looks >= 4
            || default.as_deref() != Some(name)
        {
            return false;
        }
    }
}

/// Renders in step with the clock on the wall for a while. Returns whether to stop for good.
fn play_to_nobody(audio: &Audio, stopped: &Receiver<()>) -> bool {
    let start = Instant::now();
    let mut done = 0;
    let mut sound = Vec::new();
    while start.elapsed() < RETRY {
        match stopped.recv_timeout(Duration::from_millis(10)) {
            Err(RecvTimeoutError::Timeout) => {}
            _ => return true,
        }
        let due = (start.elapsed().as_secs_f64() * f64::from(audio.sample_rate())) as usize;
        sound.resize((due - done) * 2, 0.0);
        audio.render_interleaved(&mut sound);
        done = due;
    }
    false
}

fn open_stream(audio: &Arc<Audio>) -> Result<(Stream, String, Arc<Signs>), Error> {
    let failed = |what: &str, e: &dyn std::fmt::Display| Error::Device(format!("{what}: {e}"));
    let device = cpal::default_host()
        .default_output_device()
        .ok_or_else(|| Error::Device("there is no output device".into()))?;
    let name = device.name().map_err(|e| failed("no name", &e))?;
    let supported = device
        .default_output_config()
        .map_err(|e| failed("no output format", &e))?;
    let format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let signs = Arc::new(Signs::default());
    let feed = Feed::new(audio.clone(), config.sample_rate.0);
    let stream = match format {
        SampleFormat::F32 => build::<f32>(&device, &config, feed, &signs),
        SampleFormat::F64 => build::<f64>(&device, &config, feed, &signs),
        SampleFormat::I16 => build::<i16>(&device, &config, feed, &signs),
        SampleFormat::U16 => build::<u16>(&device, &config, feed, &signs),
        SampleFormat::I32 => build::<i32>(&device, &config, feed, &signs),
        SampleFormat::U8 => build::<u8>(&device, &config, feed, &signs),
        other => {
            return Err(Error::Device(format!(
                "samples of type {other} are unknown"
            )));
        }
    }
    .map_err(|e| failed("no stream", &e))?;
    stream.play().map_err(|e| failed("not started", &e))?;
    Ok((stream, name, signs))
}

fn build<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: &StreamConfig,
    mut feed: Feed,
    signs: &Arc<Signs>,
) -> Result<Stream, cpal::BuildStreamError> {
    let channels = usize::from(config.channels.max(1));
    let (called, failed) = (signs.clone(), signs.clone());
    device.build_output_stream(
        config,
        move |out: &mut [T], _: &cpal::OutputCallbackInfo| {
            called.calls.fetch_add(1, Ordering::Relaxed);
            let sound = feed.next(out.len() / channels);
            for (to, &[l, r]) in out.chunks_exact_mut(channels).zip(sound) {
                match to {
                    [one] => *one = T::from_sample(((l + r) * 0.5).clamp(-1.0, 1.0)),
                    [left, right, others @ ..] => {
                        *left = T::from_sample(l.clamp(-1.0, 1.0));
                        *right = T::from_sample(r.clamp(-1.0, 1.0));
                        others.fill(T::EQUILIBRIUM);
                    }
                    [] => {}
                }
            }
        },
        move |_| failed.broken.store(true, Ordering::Relaxed),
        None,
    )
}

/// Fetches sound for a device. If that is not the one the mixer was made for, its rate may
/// be another, and the sound is stretched to fit.
struct Feed {
    audio: Arc<Audio>,
    /// Frames of the mixer to one of the device.
    step: f64,
    /// How far the next frame lies between the middle two of `four`.
    at: f64,
    four: [[f32; 2]; 4],
    made: Vec<[f32; 2]>,
    out: Vec<[f32; 2]>,
}

impl Feed {
    fn new(audio: Arc<Audio>, rate: u32) -> Self {
        Self {
            step: f64::from(audio.sample_rate()) / f64::from(rate),
            audio,
            at: 0.0,
            four: [[0.0; 2]; 4],
            made: Vec::with_capacity(8192),
            out: Vec::with_capacity(8192),
        }
    }

    fn next(&mut self, frames: usize) -> &[[f32; 2]] {
        self.out.resize(frames, [0.0; 2]);
        if self.step == 1.0 {
            self.audio.render_interleaved(self.out.as_flattened_mut());
            return &self.out;
        }
        // Just what this call uses up, so that nothing is left over.
        let needed = (self.at + frames as f64 * self.step) as usize;
        self.made.resize(needed, [0.0; 2]);
        self.audio.render_interleaved(self.made.as_flattened_mut());
        let mut made = self.made.iter();
        for out in &mut self.out {
            *out = cubic(&self.four, self.at as f32);
            self.at += self.step;
            while self.at >= 1.0
                && let Some(&next) = made.next()
            {
                self.four.rotate_left(1);
                self.four[3] = next;
                self.at -= 1.0;
            }
        }
        for &next in made {
            self.four.rotate_left(1);
            self.four[3] = next;
            self.at -= 1.0;
        }
        &self.out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Clip, PlayParams};

    #[test]
    fn another_rate_keeps_the_pitch() {
        let audio = Audio::new(48_000);
        let tone: Vec<f32> = (0..96_000)
            .map(|i| (i as f32 * 480.0 / 48_000.0 * std::f32::consts::TAU).sin() * 0.5)
            .collect();
        audio.register_clip("tone", Arc::new(Clip::from_mono(48_000, &tone)));
        audio.play(PlayParams::clip("tone")).unwrap();
        let mut feed = Feed::new(audio, 44_100);
        let mut sound = Vec::new();
        for frames in [441, 1000, 37, 7000, 5000, 13_000] {
            sound.extend(feed.next(frames).iter().map(|s| s[0]));
        }
        // One second, less the start: 480 waves in 44 100 frames.
        let part = &sound[1000..1000 + 22_050];
        let rises = part
            .windows(2)
            .filter(|w| w[0] < 0.0 && w[1] >= 0.0)
            .count();
        assert!((239..=241).contains(&rises), "{rises}");
        let steps = part.windows(2).map(|w| (w[1] - w[0]).abs());
        assert!(steps.fold(0.0, f32::max) < 0.04);
    }
}
