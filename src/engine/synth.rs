//! A tiny retro sound synthesizer (sfxr / NES style): one oscillator, a pitch
//! path, a volume envelope, filters and lo-fi effects, rendered to samples
//! and loaded as a macroquad `Sound`. No sample files. Spec: docs/spec/synth.md.

use std::f32::consts::TAU;

use macroquad::audio::Sound;

pub const SAMPLE_RATE: u32 = 44_100;

/// Shortest attack and release, so every sound starts and ends at silence
/// (no clicks).
pub const MIN_ATTACK: f32 = 0.000_5;
pub const MIN_RELEASE: f32 = 0.001;

/// Noise clocks its shift register this many times per cycle of `freq`.
const NOISE_CLOCKS_PER_CYCLE: f32 = 8.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wave {
    /// Pulse wave; `duty` is the high fraction (NES: 0.125, 0.25, 0.5).
    Square,
    Triangle,
    Saw,
    Sine,
    /// 15-bit shift-register noise: a hiss.
    Noise,
    /// Short-loop noise (NES "mode 1"): a metallic, pitched buzz.
    MetallicNoise,
}

impl Wave {
    pub const ALL: [Wave; 6] = [Wave::Square, Wave::Triangle, Wave::Saw, Wave::Sine, Wave::Noise, Wave::MetallicNoise];
}

/// Every lever of one sound. Times are seconds, `freq` is Hz.
#[derive(Debug, Clone, PartialEq)]
pub struct SoundParams {
    pub wave: Wave,
    pub freq: f32,
    /// Square only: fraction of each cycle that is high, 0.05..0.95.
    pub duty: f32,
    /// Change in duty per second.
    pub duty_sweep: f32,
    pub attack: f32,
    pub hold: f32,
    pub release: f32,
    /// Extra volume at the start of hold, fading to none by its end (0 = off).
    pub punch: f32,
    /// Pitch slide in octaves per second (negative = down).
    pub slide: f32,
    /// Change of slide, in octaves per second².
    pub slide_accel: f32,
    /// Vibrato depth in semitones (0 = off) and speed in Hz.
    pub vibrato_depth: f32,
    pub vibrato_speed: f32,
    /// After `arp_time` seconds, jump by `arp_semitones` (arp_time 0 = off).
    pub arp_semitones: f32,
    pub arp_time: f32,
    /// Restart the pitch path (slide + arp) every this many seconds (0 = off).
    pub retrigger: f32,
    /// One-pole low-pass amount: 1 = off, smaller = more muffled.
    pub lowpass: f32,
    /// One-pole high-pass amount: 0 = off, larger = thinner.
    pub highpass: f32,
    /// Amplitude resolution in bits, 1..=16 (16 = clean, 4 = NES-crunchy).
    pub bits: u8,
    /// Hold each sample this many samples (1 = off): lo-fi grit.
    pub downsample: u8,
    pub volume: f32,
    /// Seed for the noise register.
    pub seed: u32,
}

impl Default for SoundParams {
    /// A plain 25% square blip at 440 Hz.
    fn default() -> Self {
        Self {
            wave: Wave::Square,
            freq: 440.0,
            duty: 0.25,
            duty_sweep: 0.0,
            attack: 0.002,
            hold: 0.03,
            release: 0.02,
            punch: 0.0,
            slide: 0.0,
            slide_accel: 0.0,
            vibrato_depth: 0.0,
            vibrato_speed: 0.0,
            arp_semitones: 0.0,
            arp_time: 0.0,
            retrigger: 0.0,
            lowpass: 1.0,
            highpass: 0.0,
            bits: 16,
            downsample: 1,
            volume: 0.5,
            seed: 1,
        }
    }
}

impl SoundParams {
    fn attack_s(&self) -> f32 {
        self.attack.max(MIN_ATTACK)
    }

    fn release_s(&self) -> f32 {
        self.release.max(MIN_RELEASE)
    }

    pub fn duration(&self) -> f32 {
        self.attack_s() + self.hold.max(0.0) + self.release_s()
    }

    /// The same sound, `semitones` higher (negative = lower).
    pub fn transposed(&self, semitones: i32) -> Self {
        Self { freq: self.freq * 2f32.powf(semitones as f32 / 12.0), ..self.clone() }
    }

    /// Volume envelope at time `t`, including punch. 0 at t = 0 and t >= duration.
    pub fn envelope(&self, t: f32) -> f32 {
        let (a, h, r) = (self.attack_s(), self.hold.max(0.0), self.release_s());
        if t < a {
            t / a
        } else if t < a + h {
            1.0 + self.punch * (1.0 - (t - a) / h)
        } else {
            (1.0 - (t - a - h) / r).max(0.0)
        }
    }

    /// Oscillator frequency at time `t`.
    fn freq_at(&self, t: f32) -> f32 {
        let local = if self.retrigger > 0.0 { t % self.retrigger } else { t };
        let octaves = self.slide * local + 0.5 * self.slide_accel * local * local;
        let vibrato = self.vibrato_depth * (TAU * self.vibrato_speed * t).sin();
        let arp = if self.arp_time > 0.0 && local >= self.arp_time { self.arp_semitones } else { 0.0 };
        (self.freq * 2f32.powf(octaves + (vibrato + arp) / 12.0)).clamp(1.0, SAMPLE_RATE as f32 / 2.0)
    }
}

/// Renders the sound to mono samples in [-1, 1] at `SAMPLE_RATE`.
/// There are `round(duration × rate) + 1` samples, so the last one sits at
/// exactly `duration`. The first and last samples are 0.
pub fn render(p: &SoundParams) -> Vec<f32> {
    let rate = SAMPLE_RATE as f32;
    let n = (p.duration() * rate).round() as usize + 1;
    let mut out = Vec::with_capacity(n);

    let mut phase = 0.0f32;
    let mut noise_phase = 0.0f32;
    let mut lfsr: u16 = ((p.seed as u16) & 0x7fff).max(1);
    let mut low = 0.0f32; // low-pass state
    let mut high_low = 0.0f32; // low-passed signal subtracted for high-pass
    let mut held = 0.0f32;
    let downsample = p.downsample.max(1) as usize;
    let levels = 2f32.powi(i32::from(p.bits.clamp(1, 16)) - 1);

    for i in 0..n {
        let t = i as f32 / rate;
        let f = p.freq_at(t);
        phase = (phase + f / rate).fract();

        let x = match p.wave {
            Wave::Square => {
                let duty = (p.duty + p.duty_sweep * t).clamp(0.05, 0.95);
                if phase < duty { 1.0 } else { -1.0 }
            }
            Wave::Triangle => 4.0 * (phase - 0.5).abs() - 1.0,
            Wave::Saw => 2.0 * phase - 1.0,
            Wave::Sine => (TAU * phase).sin(),
            Wave::Noise | Wave::MetallicNoise => {
                noise_phase += f * NOISE_CLOCKS_PER_CYCLE / rate;
                while noise_phase >= 1.0 {
                    noise_phase -= 1.0;
                    let tap = if p.wave == Wave::MetallicNoise { 6 } else { 1 };
                    let bit = (lfsr ^ (lfsr >> tap)) & 1;
                    lfsr = (lfsr >> 1) | (bit << 14);
                }
                if lfsr & 1 == 1 { 1.0 } else { -1.0 }
            }
        };

        // Filters: one-pole low-pass, then high-pass (signal minus its low-pass).
        low += p.lowpass.clamp(0.0, 1.0) * (x - low);
        high_low += p.highpass.clamp(0.0, 1.0) * (low - high_low);
        let x = low - high_low;

        if i % downsample == 0 {
            held = x;
        }
        // The last sample is at `duration`, where the envelope is 0; don't
        // let float rounding of `t` leave a tiny click.
        let envelope = if i + 1 == n { 0.0 } else { p.envelope(t) };
        let x = held * envelope * p.volume;
        let x = (x * levels).round() / levels;
        out.push(x.clamp(-1.0, 1.0));
    }
    out
}

/// 16-bit PCM mono WAV file bytes.
pub fn wav_bytes(samples: &[f32], rate: u32) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + data_len as usize);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data_len).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes()); // fmt chunk size
    b.extend_from_slice(&1u16.to_le_bytes()); // PCM
    b.extend_from_slice(&1u16.to_le_bytes()); // mono
    b.extend_from_slice(&rate.to_le_bytes());
    b.extend_from_slice(&(rate * 2).to_le_bytes()); // bytes per second
    b.extend_from_slice(&2u16.to_le_bytes()); // bytes per frame
    b.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data_len.to_le_bytes());
    for &s in samples {
        b.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes());
    }
    b
}

/// Loads samples as a playable `Sound`. Desktop only: macroquad loads sounds
/// synchronously there, so the future is ready on the first poll.
pub fn load(samples: &[f32]) -> Sound {
    let bytes = wav_bytes(samples, SAMPLE_RATE);
    crate::engine::audio::load_bytes(&bytes).unwrap_or_else(|e| panic!("synth: couldn't load a generated sound: {e}"))
}

/// Frequency above which energy counts as "bright" (the 2–5 kHz region is
/// where UI sounds turn harsh).
pub const BRIGHT_HZ: f32 = 2000.0;

/// Share of the sound's energy above about `BRIGHT_HZ`, 0..1: a harshness
/// measure. Uses a one-pole high-pass at `BRIGHT_HZ` (6 dB/octave, so it is
/// approximate). Pure sines: 440 Hz ≈ 0.05, 4 kHz ≈ 0.6.
pub fn brightness(samples: &[f32]) -> f32 {
    let a = (-std::f32::consts::TAU * BRIGHT_HZ / SAMPLE_RATE as f32).exp();
    let (mut y, mut prev) = (0.0f32, 0.0f32);
    let (mut high, mut total) = (0.0f32, 0.0f32);
    for &x in samples {
        y = a * (y + x - prev);
        prev = x;
        high += y * y;
        total += x * x;
    }
    if total > 0.0 { (high / total).min(1.0) } else { 0.0 }
}

/// Lowest and highest sample in each of `columns` equal slices (for drawing).
pub fn min_max_columns(samples: &[f32], columns: usize) -> Vec<(f32, f32)> {
    (0..columns)
        .map(|c| {
            let start = c * samples.len() / columns;
            let end = ((c + 1) * samples.len() / columns).max(start + 1).min(samples.len());
            samples[start.min(end)..end].iter().fold((0.0f32, 0.0f32), |(lo, hi), &s| (lo.min(s), hi.max(s)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zero_crossings(s: &[f32]) -> usize {
        s.windows(2).filter(|w| (w[0] < 0.0) != (w[1] < 0.0) && w[0] != 0.0 && w[1] != 0.0).count()
    }

    #[test]
    fn length_and_silent_ends() {
        let p = SoundParams { hold: 0.1, ..Default::default() };
        let s = render(&p);
        assert_eq!(s.len(), (p.duration() * SAMPLE_RATE as f32).round() as usize + 1);
        assert_eq!(s[0], 0.0);
        assert_eq!(*s.last().unwrap(), 0.0);
    }

    #[test]
    fn every_wave_stays_in_range_and_ends_silent() {
        for wave in Wave::ALL {
            let p = SoundParams { wave, punch: 2.0, volume: 1.0, slide: 3.0, ..Default::default() };
            let s = render(&p);
            assert!(s.iter().all(|x| x.is_finite() && x.abs() <= 1.0), "{wave:?}");
            assert!(s.iter().any(|x| x.abs() > 0.1), "{wave:?} is silent");
            assert_eq!(*s.last().unwrap(), 0.0, "{wave:?}");
        }
    }

    #[test]
    fn square_pitch_matches_freq() {
        let p = SoundParams { duty: 0.5, attack: 0.0, hold: 1.0, release: 0.0, ..Default::default() };
        let crossings = zero_crossings(&render(&p));
        assert!((870..=890).contains(&crossings), "{crossings} crossings, expected ~880");
        let crossings = zero_crossings(&render(&p.transposed(12)));
        assert!((1750..=1770).contains(&crossings), "octave up: {crossings}");
    }

    #[test]
    fn noise_is_deterministic_per_seed() {
        let p = SoundParams { wave: Wave::Noise, freq: 2000.0, ..Default::default() };
        assert_eq!(render(&p), render(&p));
        assert_ne!(render(&p), render(&SoundParams { seed: 99, ..p.clone() }));
    }

    #[test]
    fn bits_limit_levels() {
        let p = SoundParams { bits: 4, volume: 1.0, wave: Wave::Sine, hold: 0.2, ..Default::default() };
        let mut levels: Vec<i32> = render(&p).iter().map(|x| (x * 1000.0).round() as i32).collect();
        levels.sort();
        levels.dedup();
        assert!(levels.len() <= 17, "{} levels", levels.len()); // -8/8 ..= 8/8
    }

    #[test]
    fn envelope_shape() {
        let p = SoundParams { attack: 0.1, hold: 0.1, release: 0.1, punch: 1.0, ..Default::default() };
        assert_eq!(p.envelope(0.0), 0.0);
        assert!((p.envelope(0.05) - 0.5).abs() < 1e-6);
        assert!((p.envelope(0.1) - 2.0).abs() < 1e-6); // full punch at the start of hold
        assert!((p.envelope(0.25) - 0.5).abs() < 1e-5);
        assert_eq!(p.envelope(0.3), 0.0);
    }

    #[test]
    fn wav_header() {
        let b = wav_bytes(&[0.0, 1.0, -1.0], 44_100);
        assert_eq!(b.len(), 44 + 6);
        assert_eq!(&b[0..4], b"RIFF");
        assert_eq!(u32::from_le_bytes(b[4..8].try_into().unwrap()), 36 + 6);
        assert_eq!(&b[8..16], b"WAVEfmt ");
        assert_eq!(u32::from_le_bytes(b[24..28].try_into().unwrap()), 44_100);
        assert_eq!(&b[36..40], b"data");
        assert_eq!(i16::from_le_bytes([b[46], b[47]]), 32767);
        assert_eq!(i16::from_le_bytes([b[48], b[49]]), -32767);
    }

    #[test]
    fn brightness_rises_with_pitch_and_edges() {
        let sine = |freq| SoundParams { wave: Wave::Sine, freq, attack: 0.005, hold: 0.2, release: 0.05, ..Default::default() };
        let low = brightness(&render(&sine(440.0)));
        let high = brightness(&render(&sine(4000.0)));
        assert!(low < 0.1, "440 Hz sine: {low}");
        assert!(high > 0.5, "4 kHz sine: {high}");
        let square = brightness(&render(&SoundParams { wave: Wave::Square, ..sine(440.0) }));
        assert!(square > low, "square {square} should be brighter than sine {low}");
        assert_eq!(brightness(&[0.0; 10]), 0.0);
    }

    #[test]
    fn min_max_covers_all_samples() {
        let cols = min_max_columns(&[0.0, 0.5, -0.5, 0.2], 2);
        assert_eq!(cols, vec![(0.0, 0.5), (-0.5, 0.2)]);
    }
}
