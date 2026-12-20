//! Template sounds for the `sounds` scene (test content). Each is a starting
//! point; tweak the levers in the debug window and "Log as code" to keep one.
//!
//! Gentle-sound targets (from UI sound-design guidance, docs/spec/synth.md):
//! - quiet: peak at most `MAX_PEAK` (UI sounds sit well under everything else)
//! - not bright: at most `MAX_BRIGHTNESS` of the energy above 2 kHz, the
//!   region where clicks and blips turn harsh
//! - no hard onset: attack at least `MIN_ATTACK` (an instant attack is a click
//!   across all frequencies, whatever the wave)
//! - mid pitch, roughly 250–900 Hz (deep bass turns to mud on small speakers)
//! - smooth waves (sine, triangle) or low-passed square/saw/noise
//! - 30–100 ms long
//!
//! Presets marked `reference` break these on purpose, for comparison.

use crate::engine::synth::{SoundParams, Wave};
use crate::ui::voice::{PitchMode, VoiceParams};

pub const MAX_PEAK: f32 = 0.4;
pub const MAX_BRIGHTNESS: f32 = 0.08;
pub const MIN_ATTACK: f32 = 0.002;

pub struct Preset {
    pub name: &'static str,
    /// Typing blip (plays per letter) or a one-shot UI sound.
    pub typing: bool,
    /// A deliberately harsher sound kept for comparison.
    pub reference: bool,
    pub hint: &'static str,
    pub voice: VoiceParams,
}

fn blip(name: &'static str, hint: &'static str, sound: SoundParams, voice: VoiceParams) -> Preset {
    Preset { name, typing: true, reference: false, hint, voice: VoiceParams { sound, ..voice } }
}

fn one_shot(name: &'static str, hint: &'static str, sound: SoundParams) -> Preset {
    Preset { name, typing: false, reference: false, hint, voice: VoiceParams { sound, ..VoiceParams::default() } }
}

pub fn presets() -> Vec<Preset> {
    let d = SoundParams::default();
    let v = VoiceParams::default();
    let mut list = vec![
        blip(
            "Soft blip",
            "Quiet sine, rounded start. The safest all-round text voice.",
            SoundParams { wave: Wave::Sine, freq: 520.0, attack: 0.004, hold: 0.015, release: 0.035, volume: 0.3, ..d.clone() },
            VoiceParams { every_n: 2, pitch: PitchMode::Random, range: 2, pentatonic: true, ..v.clone() },
        ),
        blip(
            "Warm pop",
            "Muffled triangle with a little punch. Friendly.",
            SoundParams { wave: Wave::Triangle, freq: 400.0, attack: 0.003, hold: 0.01, release: 0.04, punch: 0.3, lowpass: 0.35, volume: 0.32, ..d.clone() },
            VoiceParams { every_n: 2, pitch: PitchMode::Random, range: 2, pentatonic: true, ..v.clone() },
        ),
        blip(
            "Soft click",
            "Muffled noise, no pitch, rounded edges. A flat, gentle click.",
            SoundParams { wave: Wave::Noise, freq: 3000.0, attack: 0.002, hold: 0.004, release: 0.03, lowpass: 0.07, volume: 0.38, seed: 3, ..d.clone() },
            VoiceParams { cut_previous: true, ..v.clone() },
        ),
        blip(
            "Wood tock",
            "Short sine with a slight drop. A soft knock.",
            SoundParams { wave: Wave::Sine, freq: 340.0, attack: 0.002, hold: 0.004, release: 0.035, slide: -1.5, volume: 0.35, ..d.clone() },
            VoiceParams { cut_previous: true, ..v.clone() },
        ),
        blip(
            "Felt tap",
            "Short, muffled triangle. Rounder than a click, barely a note.",
            SoundParams { wave: Wave::Triangle, freq: 280.0, attack: 0.002, hold: 0.005, release: 0.035, lowpass: 0.25, volume: 0.4, ..d.clone() },
            VoiceParams { cut_previous: true, ..v.clone() },
        ),
        blip(
            "Bubble",
            "Sine with a gentle upward slide. Cute.",
            SoundParams { wave: Wave::Sine, freq: 560.0, attack: 0.003, hold: 0.012, release: 0.03, slide: 2.5, volume: 0.28, ..d.clone() },
            VoiceParams { every_n: 2, pitch: PitchMode::Random, range: 4, pentatonic: true, ..v.clone() },
        ),
        blip(
            "Muted square",
            "NES-style 50% square, heavily low-passed. Retro, but soft.",
            SoundParams { freq: 440.0, duty: 0.5, attack: 0.003, hold: 0.02, release: 0.03, lowpass: 0.12, volume: 0.35, ..d.clone() },
            VoiceParams { every_n: 2, ..v.clone() },
        ),
        blip(
            "Animalese",
            "Muted square, each letter its own note. Words always sound the same.",
            SoundParams { freq: 460.0, duty: 0.5, attack: 0.003, hold: 0.02, release: 0.025, lowpass: 0.12, volume: 0.32, ..d.clone() },
            VoiceParams { pitch: PitchMode::PerLetter, range: 5, pentatonic: true, cut_previous: true, ..v.clone() },
        ),
        blip(
            "Typewriter",
            "Low-passed noise tick. Narration, letters, terminals.",
            SoundParams { wave: Wave::Noise, freq: 3000.0, attack: 0.002, hold: 0.004, release: 0.025, lowpass: 0.1, volume: 0.35, seed: 7, ..d.clone() },
            VoiceParams { skip_punctuation: false, cut_previous: true, ..v.clone() },
        ),
        blip(
            "Chirp",
            "Sine sliding down. Birds, small creatures.",
            SoundParams { wave: Wave::Sine, freq: 700.0, attack: 0.002, hold: 0.01, release: 0.025, slide: -4.0, volume: 0.25, ..d.clone() },
            VoiceParams { every_n: 2, pitch: PitchMode::Random, range: 3, pentatonic: true, ..v.clone() },
        ),
        blip(
            "Gruff",
            "Low-passed saw, lower pitch. Big, grumpy character.",
            SoundParams { wave: Wave::Saw, freq: 230.0, attack: 0.004, hold: 0.03, release: 0.04, lowpass: 0.08, volume: 0.38, ..d.clone() },
            VoiceParams { every_n: 3, pitch: PitchMode::Random, range: 2, ..v.clone() },
        ),
        blip(
            "Robot",
            "Metallic noise, muffled, 6-bit. Machines, computers.",
            SoundParams { wave: Wave::MetallicNoise, freq: 300.0, attack: 0.003, hold: 0.025, release: 0.025, lowpass: 0.12, bits: 6, volume: 0.36, ..d.clone() },
            VoiceParams { every_n: 2, ..v.clone() },
        ),
        blip(
            "Lo-fi",
            "Bit-crushed triangle, filtered. Old hardware, rising pitch.",
            SoundParams { wave: Wave::Triangle, freq: 420.0, attack: 0.003, hold: 0.02, release: 0.03, bits: 5, downsample: 3, lowpass: 0.25, volume: 0.35, ..d.clone() },
            VoiceParams { every_n: 2, pitch: PitchMode::Rise, range: 5, pentatonic: true, ..v.clone() },
        ),
        blip(
            "Wobble",
            "Sine with slow vibrato. Nervous, ghostly, old.",
            SoundParams { wave: Wave::Sine, freq: 450.0, attack: 0.005, hold: 0.04, release: 0.04, vibrato_depth: 0.6, vibrato_speed: 12.0, volume: 0.28, ..d.clone() },
            VoiceParams { every_n: 3, cut_previous: true, ..v.clone() },
        ),
        one_shot(
            "Next page",
            "Triangle, a fifth up. Confirm, next, select.",
            SoundParams { wave: Wave::Triangle, freq: 480.0, attack: 0.004, hold: 0.08, release: 0.06, arp_semitones: 7.0, arp_time: 0.045, lowpass: 0.5, volume: 0.3, ..d.clone() },
        ),
        one_shot(
            "Dialogue end",
            "Sine sliding gently down. Close, back.",
            SoundParams { wave: Wave::Sine, freq: 620.0, attack: 0.005, hold: 0.08, release: 0.08, slide: -1.5, volume: 0.3, ..d.clone() },
        ),
        one_shot(
            "Error",
            "Low triangle wobbling a half step. Gentle \"can't do that\".",
            SoundParams { wave: Wave::Triangle, freq: 260.0, attack: 0.004, hold: 0.16, release: 0.05, arp_semitones: -1.0, arp_time: 0.04, retrigger: 0.08, lowpass: 0.3, volume: 0.35, ..d.clone() },
        ),
    ];
    // Saved from ticket T008 exactly as the tester left the levers: a possible
    // attack or death sound. Harsh on purpose (instant attack, unfiltered noise).
    list.push(Preset {
        reference: true,
        ..one_shot(
            "Attack/death? (T008)",
            "Your settings from T008: punchy noise burst with a stuttering tail.",
            SoundParams {
                wave: Wave::Noise,
                freq: 606.3693,
                duty: 0.49726033,
                attack: 0.0,
                hold: 0.18,
                release: 0.5,
                punch: 2.0,
                arp_semitones: -1.0,
                arp_time: 0.03,
                retrigger: 0.06,
                volume: 0.4,
                ..d.clone()
            },
        )
    });
    list.push(Preset {
        reference: true,
        ..blip(
            "Classic NES (bright)",
            "Reference: raw 25% square, instant attack, 4-bit. What 'harsh' sounds like.",
            SoundParams { freq: 600.0, duty: 0.25, attack: 0.0, hold: 0.025, release: 0.015, bits: 4, volume: 0.3, ..d },
            VoiceParams { every_n: 2, ..v },
        )
    });
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::synth::{brightness, render};

    /// Every non-reference preset meets the gentle-sound targets.
    #[test]
    fn presets_are_gentle() {
        let mut problems = Vec::new();
        for p in presets().iter().filter(|p| !p.reference) {
            let s = &p.voice.sound;
            let samples = render(s);
            let peak = samples.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            let bright = brightness(&samples);
            let ms = s.duration() * 1000.0;
            if peak > MAX_PEAK {
                problems.push(format!("{}: peak {peak:.2} > {MAX_PEAK}", p.name));
            }
            if bright > MAX_BRIGHTNESS {
                problems.push(format!("{}: brightness {bright:.2} > {MAX_BRIGHTNESS}", p.name));
            }
            if s.attack < MIN_ATTACK {
                problems.push(format!("{}: attack {:.1} ms < {:.1} ms", p.name, s.attack * 1000.0, MIN_ATTACK * 1000.0));
            }
            if p.typing && !(30.0..=100.0).contains(&ms) {
                problems.push(format!("{}: {ms:.0} ms, outside 30–100 ms", p.name));
            }
        }
        assert!(problems.is_empty(), "\n{}", problems.join("\n"));
    }
}
