//! Multi-format audio decoding (WAV, OGG Vorbis, MP3, FLAC) into clips at one sample rate.

use std::{fs::File, io::Cursor, path::Path, sync::Arc};

use symphonia::core::{
    audio::SampleBuffer,
    codecs::{CODEC_TYPE_VORBIS, DecoderOptions},
    errors::Error as SymphError,
    formats::FormatOptions,
    io::MediaSourceStream,
    meta::MetadataOptions,
    probe::Hint,
};

use crate::Error;

/// Decoded audio held in memory as 16-bit samples, mono or stereo, at one sample rate.
#[derive(Clone, Debug)]
pub struct Clip {
    sample_rate: u32,
    channels: usize,
    samples: Vec<i16>,
    /// What an ´i16´ is multiplied by. Above 1/32767 only where the source went over full scale.
    scale: f32,
}

impl Clip {
    /// Builds a clip from two channels. The shorter one decides the length.
    pub fn from_stereo(sample_rate: u32, left: &[f32], right: &[f32]) -> Self {
        let frames = left.len().min(right.len());
        Self::pack(sample_rate, &[&left[..frames], &right[..frames]])
    }

    /// Builds a clip of one channel, heard in the middle. It takes half the memory of a stereo one.
    pub fn from_mono(sample_rate: u32, samples: &[f32]) -> Self {
        Self::pack(sample_rate, &[samples])
    }

    fn pack(sample_rate: u32, channels: &[&[f32]]) -> Self {
        let peak = channels
            .iter()
            .flat_map(|c| c.iter())
            .fold(1.0f32, |p, s| p.max(s.abs()));
        let scale = if peak.is_finite() { peak } else { 1.0 } / 32767.0;
        let frames = channels[0].len();
        let mut samples = Vec::with_capacity(frames * channels.len());
        for i in 0..frames {
            samples.extend(channels.iter().map(|c| (c[i] / scale).round() as i16));
        }
        Self {
            sample_rate: sample_rate.max(1),
            channels: channels.len(),
            samples,
            scale,
        }
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn frames(&self) -> usize {
        self.samples.len() / self.channels
    }

    pub fn is_mono(&self) -> bool {
        self.channels == 1
    }

    pub fn duration_secs(&self) -> f64 {
        self.frames() as f64 / f64::from(self.sample_rate)
    }

    /// The bytes that its samples take.
    pub fn memory(&self) -> usize {
        self.samples.capacity() * size_of::<i16>()
    }

    /// One frame. Panics beyond the end.
    #[inline]
    pub(crate) fn frame(&self, i: usize) -> [f32; 2] {
        if self.channels == 1 {
            [f32::from(self.samples[i]) * self.scale; 2]
        } else {
            [
                f32::from(self.samples[i * 2]) * self.scale,
                f32::from(self.samples[i * 2 + 1]) * self.scale,
            ]
        }
    }

    /// Between frames, by a cubic curve through the four nearest. The edges are held.
    #[inline]
    pub(crate) fn between(&self, pos: f64) -> [f32; 2] {
        let last = self.frames() - 1;
        let i = (pos as usize).min(last);
        let four = [
            self.frame(i.saturating_sub(1)),
            self.frame(i),
            self.frame((i + 1).min(last)),
            self.frame((i + 2).min(last)),
        ];
        cubic(&four, (pos - i as f64) as f32)
    }

    /// The same sound at another rate, its length right to within half a frame.
    pub fn resample(&self, target_rate: u32) -> Self {
        if self.sample_rate == target_rate || self.samples.is_empty() {
            return self.clone();
        }
        let channels: Vec<Vec<f32>> = (0..self.channels)
            .map(|c| {
                let one: Vec<f32> = self
                    .samples
                    .iter()
                    .skip(c)
                    .step_by(self.channels)
                    .map(|&s| f32::from(s) * self.scale)
                    .collect();
                resample(&one, self.sample_rate, target_rate)
            })
            .collect();
        let refs: Vec<&[f32]> = channels.iter().map(Vec::as_slice).collect();
        Self::pack(target_rate, &refs)
    }
}

/// A point between ´four[1]´ and ´four[2]´ on a Catmull-Rom curve.
#[inline]
pub(crate) fn cubic(four: &[[f32; 2]; 4], t: f32) -> [f32; 2] {
    let one = |c: usize| {
        let [a, b, d, e] = [four[0][c], four[1][c], four[2][c], four[3][c]];
        let c1 = 0.5 * (d - a);
        let c2 = a - 2.5 * b + 2.0 * d - 0.5 * e;
        let c3 = 0.5 * (e - a) + 1.5 * (b - d);
        ((c3 * t + c2) * t + c1) * t + b
    };
    [one(0), one(1)]
}

/// Zero crossings of the sinc on each side.
const LOBES: f64 = 32.0;
/// Where the filter is half way down, as a share of the lower of the two Nyquist rates.
const EDGE: f64 = 0.92;

/// Windowed-sinc resampling of one channel.
fn resample(input: &[f32], from: u32, to: u32) -> Vec<f32> {
    let g = gcd(from, to);
    let (up, down) = (u64::from(to / g), u64::from(from / g));
    let cutoff = EDGE * (f64::from(to) / f64::from(from)).min(1.0);
    let half = (LOBES / cutoff).ceil() as i64;
    // One set of weights for each place that an output frame can have between two input frames.
    let weights: Vec<Vec<f32>> = (0..up)
        .map(|phase| kernel(phase as f64 / up as f64, cutoff, half))
        .collect();
    let frames = (input.len() as u64 * up + down / 2) / down;
    let last = input.len() as i64 - 1;
    (0..frames.max(1))
        .map(|i| {
            let at = i * down;
            let first = (at / up) as i64 - half + 1;
            let w = &weights[(at % up) as usize];
            if first >= 0 && first + w.len() as i64 <= input.len() as i64 {
                let part = &input[first as usize..first as usize + w.len()];
                part.iter().zip(w).map(|(a, b)| a * b).sum()
            } else {
                // Beyond an edge its own value goes on. Zeros would dent the seam of a loop.
                (first..)
                    .zip(w)
                    .map(|(j, b)| input[j.clamp(0, last) as usize] * b)
                    .sum()
            }
        })
        .collect()
}

fn kernel(frac: f64, cutoff: f64, half: i64) -> Vec<f32> {
    use std::f64::consts::PI;
    const BETA: f64 = 8.0;
    let w: Vec<f64> = (1 - half..=half)
        .map(|k| {
            let x = k as f64 - frac;
            let r = x / half as f64;
            let window = bessel_i0(BETA * (1.0 - r * r).max(0.0).sqrt());
            let p = PI * x * cutoff;
            window * if p.abs() < 1e-9 { 1.0 } else { p.sin() / p }
        })
        .collect();
    let sum: f64 = w.iter().sum();
    w.iter().map(|x| (x / sum) as f32).collect()
}

fn bessel_i0(x: f64) -> f64 {
    let (mut sum, mut term) = (1.0, 1.0);
    for k in 1..40 {
        term *= (x / (2.0 * f64::from(k))).powi(2);
        sum += term;
    }
    sum
}

fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// Decodes an audio file from disk and resamples to `target_rate`.
pub fn decode_file(path: &Path, target_rate: u32) -> Result<Arc<Clip>, Error> {
    let file = File::open(path)?;
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    decode_stream(mss, hint, target_rate)
}

/// Decodes audio bytes in memory (optionally using an extension hint like `"ogg"` or `"wav"`).
pub fn decode_bytes(
    bytes: Vec<u8>,
    ext_hint: Option<&str>,
    target_rate: u32,
) -> Result<Arc<Clip>, Error> {
    let mut hint = Hint::new();
    if let Some(ext) = ext_hint {
        hint.with_extension(ext);
    }
    let mss = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
    decode_stream(mss, hint, target_rate)
}

fn decode_stream(mss: MediaSourceStream, hint: Hint, target_rate: u32) -> Result<Arc<Clip>, Error> {
    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            // Without this the padding that fills an encoder's last block becomes silence at the seam
            // of every loop.
            &FormatOptions {
                enable_gapless: true,
                ..Default::default()
            },
            &MetadataOptions::default(),
        )
        .map_err(|e| Error::Decode(format!("probe failed: {e}")))?;

    let mut format = probed.format;
    let track = format
        .default_track()
        .ok_or_else(|| Error::Decode("no default audio track".into()))?;
    let track_id = track.id;
    let src_rate = track.codec_params.sample_rate.unwrap_or(target_rate);

    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| Error::Decode(format!("unsupported codec: {e}")))?;

    let mut left: Vec<f32> = Vec::new();
    let mut right: Vec<f32> = Vec::new();
    let mut sample_buf: Option<SampleBuffer<f32>> = None;

    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(SymphError::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(SymphError::ResetRequired) => {
                decoder.reset();
                continue;
            }
            Err(e) => return Err(Error::Decode(format!("packet read failed: {e}"))),
        };
        if packet.track_id() != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(d) => d,
            Err(SymphError::DecodeError(_)) => continue,
            Err(e) => return Err(Error::Decode(format!("decode error: {e}"))),
        };
        let spec = *decoded.spec();
        let channels = spec.channels.count().max(1);
        let frames = decoded.frames();
        let sbuf =
            sample_buf.get_or_insert_with(|| SampleBuffer::new(decoded.capacity() as u64, spec));
        if sbuf.capacity() < frames * channels {
            *sbuf = SampleBuffer::new(decoded.capacity() as u64, spec);
        }
        sbuf.copy_interleaved_ref(decoded);
        let data = sbuf.samples();
        if channels == 1 {
            left.extend(data.iter().take(frames));
        } else {
            for frame in data.chunks_exact(channels).take(frames) {
                left.push(frame[0]);
                right.push(frame[1]);
            }
        }
    }

    // The container knows the length to the frame. An encoder's blocks may run past it.
    if let Some(frames) = (format.tracks().iter())
        .find(|t| t.id == track_id && t.codec_params.codec == CODEC_TYPE_VORBIS)
        .and_then(|t| t.codec_params.n_frames)
    {
        left.truncate(frames as usize);
        right.truncate(frames as usize);
    }
    if left.is_empty() {
        return Err(Error::Decode("no audio in it".into()));
    }
    let ready = |c: Vec<f32>| {
        if src_rate == target_rate {
            c
        } else {
            resample(&c, src_rate, target_rate)
        }
    };
    let left = ready(left);
    Ok(Arc::new(if right.is_empty() {
        Clip::from_mono(target_rate, &left)
    } else {
        Clip::from_stereo(target_rate, &left, &ready(right))
    }))
}

/// Writes an interleaved stereo f32 slice to a 16-bit PCM WAV file (useful for offline exports/tests).
pub fn write_wav(path: &Path, interleaved_stereo: &[f32], sample_rate: u32) -> Result<(), Error> {
    use std::io::{BufWriter, Write};
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let frames = interleaved_stereo.len() / 2;
    let data_bytes = (frames * 4) as u32;
    let mut w = BufWriter::new(File::create(path)?);
    w.write_all(b"RIFF")?;
    w.write_all(&(36 + data_bytes).to_le_bytes())?;
    w.write_all(b"WAVE")?;
    w.write_all(b"fmt ")?;
    w.write_all(&16u32.to_le_bytes())?;
    w.write_all(&1u16.to_le_bytes())?;
    w.write_all(&2u16.to_le_bytes())?;
    w.write_all(&sample_rate.to_le_bytes())?;
    w.write_all(&(sample_rate * 4).to_le_bytes())?;
    w.write_all(&4u16.to_le_bytes())?;
    w.write_all(&16u16.to_le_bytes())?;
    w.write_all(b"data")?;
    w.write_all(&data_bytes.to_le_bytes())?;
    for &s in &interleaved_stereo[..frames * 2] {
        let q = (s.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        w.write_all(&q.to_le_bytes())?;
    }
    w.flush()?;
    Ok(())
}
