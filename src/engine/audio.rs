//! Sound playback, with a global mute (the probe runs silent), and looping
//! music that stops when its owner is dropped.

use std::sync::atomic::{AtomicBool, Ordering};

use macroquad::audio::{play_sound, stop_sound, PlaySoundParams, Sound};

static MUTED: AtomicBool = AtomicBool::new(false);

pub fn set_muted(muted: bool) {
    MUTED.store(muted, Ordering::Relaxed);
}

/// Plays `sound` once. Overlaps any copies of it already playing.
pub fn play(sound: &Sound, volume: f32) {
    if !MUTED.load(Ordering::Relaxed) {
        play_sound(sound, PlaySoundParams { looped: false, volume });
    }
}

/// Stops every playing copy of `sound`.
pub fn stop(sound: &Sound) {
    stop_sound(sound);
}

/// Loads a WAV or OGG file's bytes as a `Sound`. Desktop only: macroquad
/// loads sounds synchronously there, so the future is ready on the first poll.
pub fn load_bytes(bytes: &[u8]) -> Result<Sound, String> {
    use std::future::Future;
    use std::task::{Context, Poll, Waker};

    let mut future = std::pin::pin!(macroquad::audio::load_sound_from_bytes(bytes));
    match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(Ok(sound)) => Ok(sound),
        Poll::Ready(Err(e)) => Err(e.to_string()),
        Poll::Pending => Err("sound loading needs to be synchronous (desktop); on wasm, await load_sound_from_bytes".to_owned()),
    }
}

/// A WAV file played at `factor` times its speed: same samples, header sample
/// rate (and byte rate) scaled by `factor`. 0.5 = an octave lower and twice as
/// long, like slowing a tape. Returns the bytes unchanged if there's no
/// `fmt ` chunk.
pub fn repitch_wav(bytes: &[u8], factor: f32) -> Vec<u8> {
    let mut out = bytes.to_vec();
    let mut pos = 12; // after "RIFF", size, "WAVE"
    while pos + 8 <= out.len() {
        let id = &out[pos..pos + 4];
        let size = u32::from_le_bytes(out[pos + 4..pos + 8].try_into().unwrap()) as usize;
        if id == b"fmt " && pos + 20 <= out.len() {
            for field in [pos + 12, pos + 16] {
                let v = u32::from_le_bytes(out[field..field + 4].try_into().unwrap());
                let scaled = ((v as f32 * factor).round() as u32).max(1);
                out[field..field + 4].copy_from_slice(&scaled.to_le_bytes());
            }
            break;
        }
        pos += 8 + size + size % 2;
    }
    out
}

/// A looping track. Dropping it stops it, so leaving a screen ends its music.
pub struct Music {
    sound: Sound,
    volume: f32,
    playing: bool,
}

impl Music {
    pub fn new(sound: Sound, volume: f32) -> Self {
        Self { sound, volume, playing: false }
    }

    /// Starts looping from the beginning (nothing while muted).
    pub fn play(&mut self) {
        self.stop();
        if !MUTED.load(Ordering::Relaxed) {
            play_sound(&self.sound, PlaySoundParams { looped: true, volume: self.volume });
            self.playing = true;
        }
    }

    pub fn stop(&mut self) {
        if self.playing {
            stop_sound(&self.sound);
            self.playing = false;
        }
    }

    pub fn is_playing(&self) -> bool {
        self.playing
    }

    pub fn volume(&self) -> f32 {
        self.volume
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        if self.playing {
            macroquad::audio::set_sound_volume(&self.sound, self.volume);
        }
    }
}

impl Drop for Music {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Length in seconds of a PCM WAV: the "data" chunk's size over the byte
/// rate from "fmt ". `None` if either chunk is missing.
pub fn wav_seconds(bytes: &[u8]) -> Option<f32> {
    let (mut pos, mut byte_rate, mut data) = (12, None, None);
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().ok()?) as usize;
        if id == b"fmt " && pos + 20 <= bytes.len() {
            byte_rate = Some(u32::from_le_bytes(bytes[pos + 16..pos + 20].try_into().ok()?));
        } else if id == b"data" {
            data = Some(size);
        }
        pos += 8 + size + size % 2;
    }
    Some(data? as f32 / byte_rate?.max(1) as f32)
}

/// 16-bit PCM WAV → (channels, rate, interleaved samples in [-1, 1]).
/// `None` for any other format.
pub fn wav_pcm16(bytes: &[u8]) -> Option<(usize, u32, Vec<f32>)> {
    let (mut pos, mut fmt, mut data) = (12, None, None);
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().ok()?) as usize;
        let body = bytes.get(pos + 8..(pos + 8 + size).min(bytes.len()))?;
        if id == b"fmt " && body.len() >= 16 {
            let channels = u16::from_le_bytes([body[2], body[3]]) as usize;
            let rate = u32::from_le_bytes(body[4..8].try_into().ok()?);
            let bits = u16::from_le_bytes([body[14], body[15]]);
            fmt = Some((channels, rate, bits));
        } else if id == b"data" {
            data = Some(body);
        }
        pos += 8 + size + size % 2;
    }
    let (channels, rate, bits) = fmt?;
    if bits != 16 || channels == 0 {
        return None;
    }
    let samples = data?.chunks_exact(2).map(|b| f32::from(i16::from_le_bytes([b[0], b[1]])) / 32768.0).collect();
    Some((channels, rate, samples))
}

/// Interleaved samples → a 16-bit PCM WAV file.
pub fn pcm16_wav(channels: usize, rate: u32, samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let block = (channels * 2) as u16;
    let mut b = Vec::with_capacity(44 + samples.len() * 2);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data_len).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&(channels as u16).to_le_bytes());
    b.extend_from_slice(&rate.to_le_bytes());
    b.extend_from_slice(&(rate * u32::from(block)).to_le_bytes());
    b.extend_from_slice(&block.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        b.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes());
    }
    b
}

/// Frames at the end of a loop bent toward its first frame (`seam_smooth`).
pub const SEAM_FRAMES: usize = 256;

/// Removes the click where a loop wraps: over the last `SEAM_FRAMES` frames,
/// adds a ramp (0 → full) of the gap between the frame after the last one
/// (the first frame) and where the waveform was heading (the last frame), so
/// the end meets the start. Nothing else changes.
pub fn seam_smooth(channels: usize, samples: &mut [f32]) {
    let frames = samples.len() / channels.max(1);
    let n = SEAM_FRAMES.min(frames / 2);
    if n == 0 {
        return;
    }
    for c in 0..channels {
        let gap = samples[c] - samples[(frames - 1) * channels + c];
        for k in 0..n {
            let f = frames - n + k;
            samples[f * channels + c] += gap * (k + 1) as f32 / (n + 1) as f32;
        }
    }
}

/// A loop played `speed` times faster, like tape (the pitch moves too),
/// resampled with linear interpolation that wraps around the loop, so the
/// result is still a seamless loop. Length is `round(frames / speed)` frames
/// at the original rate (so the audio backend doesn't resample it again).
pub fn loop_at_speed(channels: usize, samples: &[f32], speed: f32) -> Vec<f32> {
    let frames = samples.len() / channels.max(1);
    if frames == 0 {
        return Vec::new();
    }
    let out_frames = ((frames as f64 / f64::from(speed)).round() as usize).max(1);
    let step = frames as f64 / out_frames as f64;
    let mut out = Vec::with_capacity(out_frames * channels);
    for i in 0..out_frames {
        let pos = i as f64 * step;
        let a = pos.floor() as usize % frames;
        let b = (a + 1) % frames;
        let t = (pos - pos.floor()) as f32;
        for c in 0..channels {
            let (x, y) = (samples[a * channels + c], samples[b * channels + c]);
            out.push(x + (y - x) * t);
        }
    }
    out
}

/// A looping track that can play faster. macroquad can't change a playing
/// sound's rate, so each speed is the track resampled (`loop_at_speed`:
/// faster and higher, like tape) and loaded once. A new speed is prepared as
/// soon as it is asked for, and starts at the next loop seam: the new copy
/// begins, then the old one stops, so there's no gap. Dropping it stops it.
/// Only 16-bit PCM WAV; anything else plays at speed 1 only.
pub struct TempoMusic {
    /// Seam-smoothed track (None if not 16-bit WAV).
    pcm: Option<(usize, u32, Vec<f32>)>,
    bytes: &'static [u8],
    volume: f32,
    speed: f32,
    target: f32,
    /// Loaded speeds: (speed × 100, sound, loop seconds).
    loaded: Vec<(u32, Sound, f64)>,
    /// `get_time()` of the next seam.
    seam_at: f64,
    playing: bool,
}

impl TempoMusic {
    pub fn new(bytes: &'static [u8], volume: f32) -> Self {
        let pcm = wav_pcm16(bytes).map(|(ch, rate, mut s)| {
            seam_smooth(ch, &mut s);
            (ch, rate, s)
        });
        Self { pcm, bytes, volume, speed: 1.0, target: 1.0, loaded: Vec::new(), seam_at: 0.0, playing: false }
    }

    fn key(speed: f32) -> u32 {
        (speed * 100.0).round() as u32
    }

    /// The sound and loop length for `speed`, loading it if needed.
    fn sound(&mut self, speed: f32) -> (Sound, f64) {
        let key = Self::key(speed);
        if let Some((_, s, len)) = self.loaded.iter().find(|(k, ..)| *k == key) {
            return (s.clone(), *len);
        }
        let (wav, len) = match &self.pcm {
            Some((ch, rate, s)) => {
                let out = loop_at_speed(*ch, s, key as f32 / 100.0);
                let len = (out.len() / ch) as f64 / f64::from(*rate);
                (pcm16_wav(*ch, *rate, &out), len)
            }
            None => (self.bytes.to_vec(), f64::from(wav_seconds(self.bytes).unwrap_or(1.0))),
        };
        let s = load_bytes(&wav).expect("music WAV");
        self.loaded.push((key, s.clone(), len));
        (s, len)
    }

    fn effective(&self, speed: f32) -> f32 {
        if self.pcm.is_some() { speed } else { 1.0 }
    }

    /// Starts from the beginning at the target speed.
    pub fn play(&mut self) {
        self.stop();
        self.speed = self.effective(self.target);
        if !MUTED.load(Ordering::Relaxed) {
            let (s, len) = self.sound(self.speed);
            play_sound(&s, PlaySoundParams { looped: true, volume: self.volume });
            self.seam_at = macroquad::time::get_time() + len;
            self.playing = true;
        }
    }

    pub fn stop(&mut self) {
        if self.playing {
            let (s, _) = self.sound(self.speed);
            stop_sound(&s);
            self.playing = false;
        }
    }

    /// The speed to switch to at the next seam (1 = as recorded). Prepares
    /// it now, so the seam itself does no work.
    pub fn set_target(&mut self, speed: f32) {
        let target = self.effective((speed * 100.0).round() / 100.0);
        if target != self.target {
            self.target = target;
            if self.playing {
                self.sound(target);
            }
        }
    }

    /// Call every frame (`dt` = this frame's length): at the frame nearest
    /// the seam, switches to the target speed.
    pub fn update(&mut self, dt: f32) {
        if !self.playing {
            return;
        }
        let now = macroquad::time::get_time();
        // Switch on the frame closest to the seam (half a frame early at most).
        if now + f64::from(dt) / 2.0 < self.seam_at {
            return;
        }
        if self.target == self.speed {
            let (_, len) = self.sound(self.speed);
            self.seam_at += len;
            return;
        }
        let (old, _) = self.sound(self.speed);
        let (new, len) = self.sound(self.target);
        play_sound(&new, PlaySoundParams { looped: true, volume: self.volume });
        stop_sound(&old);
        self.speed = self.target;
        self.seam_at = now.max(self.seam_at) + len;
    }

    pub fn speed(&self) -> f32 {
        self.speed
    }

    pub fn target(&self) -> f32 {
        self.target
    }

    pub fn is_playing(&self) -> bool {
        self.playing
    }

    pub fn volume(&self) -> f32 {
        self.volume
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        if self.playing {
            let (s, _) = self.sound(self.speed);
            macroquad::audio::set_sound_volume(&s, self.volume);
        }
    }
}

impl Drop for TempoMusic {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_seconds_reads_the_data_length() {
        let wav = crate::engine::synth::wav_bytes(&vec![0.0; 44_100], 44_100);
        let s = wav_seconds(&wav).unwrap();
        assert!((s - 1.0).abs() < 1e-3, "{s}");
        assert!((wav_seconds(&repitch_wav(&wav, 2.0)).unwrap() - 0.5).abs() < 1e-3);
    }

    #[test]
    fn pcm16_round_trips() {
        let s = vec![0.0, 0.5, -0.5, 0.25];
        let (ch, rate, back) = wav_pcm16(&pcm16_wav(2, 44_100, &s)).unwrap();
        assert_eq!((ch, rate), (2, 44_100));
        for (a, b) in s.iter().zip(&back) {
            assert!((a - b).abs() < 1e-4);
        }
    }

    #[test]
    fn loop_at_speed_keeps_the_loop_seamless() {
        // One sine cycle per 100 frames, 1000 frames: a perfect loop.
        let src: Vec<f32> = (0..1000).map(|i| (i as f32 / 100.0 * std::f32::consts::TAU).sin()).collect();
        for speed in [0.8, 1.0, 1.25, 1.3] {
            let out = loop_at_speed(1, &src, speed);
            assert_eq!(out.len(), (1000.0 / speed).round() as usize);
            let max_step = out.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
            let seam = (out[0] - out[out.len() - 1]).abs();
            assert!(seam <= max_step * 1.01, "speed {speed}: seam {seam} > step {max_step}");
        }
        assert_eq!(loop_at_speed(2, &[0.1, 0.2, 0.3, 0.4], 1.0), vec![0.1, 0.2, 0.3, 0.4]);
    }

    #[test]
    fn seam_smooth_meets_the_start() {
        // A ramp that jumps from 1 back to 0 at the wrap.
        let mut s: Vec<f32> = (0..1000).map(|i| i as f32 / 1000.0).collect();
        let before = s[..1000 - SEAM_FRAMES].to_vec();
        seam_smooth(1, &mut s);
        assert_eq!(s[..1000 - SEAM_FRAMES], before[..]);
        assert!((s[999] - s[0]).abs() < 0.01, "end {} start {}", s[999], s[0]);
    }

    #[test]
    fn repitch_halves_rate_and_keeps_samples() {
        let wav = crate::engine::synth::wav_bytes(&[0.0, 0.5, -0.5, 0.25], 44_100);
        let half = repitch_wav(&wav, 0.5);
        let rate = |b: &[u8]| u32::from_le_bytes(b[24..28].try_into().unwrap());
        let byte_rate = |b: &[u8]| u32::from_le_bytes(b[28..32].try_into().unwrap());
        assert_eq!((rate(&half), byte_rate(&half)), (22_050, byte_rate(&wav) / 2));
        assert_eq!(half[36..], wav[36..]);
    }
}
