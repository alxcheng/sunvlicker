//! Placeholder battle sound effects, made with the synth (replace with real
//! sounds later): a punch for hits and a crumble for an enemy turning to dust.
//! A heal sound comes later (the user will provide it). Each sound is a mix of
//! synth layers. Spec: docs/spec/synth.md (Battle sounds).

use macroquad::audio::Sound;

use crate::engine::audio;
use crate::engine::synth::{self, SoundParams, Wave};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BattleSound {
    /// A hit landing: a low thump under a short noise smack.
    Hit,
    /// An enemy dying: long dark noise crumbling away.
    Dust,
}

impl BattleSound {
    pub const ALL: [BattleSound; 2] = [BattleSound::Hit, BattleSound::Dust];

    pub fn layers(self) -> Vec<SoundParams> {
        let d = SoundParams::default();
        match self {
            BattleSound::Hit => vec![
                // Longer (T031): the thump rings 0.45 s, the smack trails off.
                SoundParams { wave: Wave::Sine, freq: 150.0, attack: 0.002, hold: 0.07, release: 0.38, punch: 1.0, slide: -1.6, volume: 0.6, ..d.clone() },
                SoundParams { wave: Wave::Noise, freq: 1400.0, attack: 0.002, hold: 0.04, release: 0.22, punch: 1.0, slide: -2.0, lowpass: 0.3, volume: 0.35, ..d },
            ],
            BattleSound::Dust => vec![
                SoundParams { wave: Wave::Noise, freq: 3000.0, attack: 0.04, hold: 0.45, release: 0.8, slide: -1.2, lowpass: 0.18, downsample: 2, volume: 0.4, ..d.clone() },
                SoundParams { wave: Wave::Noise, freq: 600.0, attack: 0.01, hold: 0.25, release: 0.5, retrigger: 0.07, slide: -4.0, lowpass: 0.12, volume: 0.2, seed: 7, ..d },
            ],
        }
    }

    /// The layers rendered and summed, clipped to [-1, 1].
    pub fn render(self) -> Vec<f32> {
        let layers: Vec<Vec<f32>> = self.layers().iter().map(synth::render).collect();
        let n = layers.iter().map(Vec::len).max().unwrap_or(0);
        (0..n).map(|i| layers.iter().map(|l| l.get(i).copied().unwrap_or(0.0)).sum::<f32>().clamp(-1.0, 1.0)).collect()
    }
}

/// Every battle sound, rendered once.
pub struct BattleSounds {
    sounds: Vec<Sound>,
    pub volume: f32,
}

impl BattleSounds {
    pub fn new() -> Self {
        Self { sounds: BattleSound::ALL.iter().map(|s| synth::load(&s.render())).collect(), volume: 1.0 }
    }

    pub fn play(&self, sound: BattleSound) {
        let i = BattleSound::ALL.iter().position(|&s| s == sound).unwrap_or(0);
        audio::play(&self.sounds[i], self.volume);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn battle_sounds_are_short_and_never_clip() {
        for s in BattleSound::ALL {
            let samples = s.render();
            let secs = samples.len() as f32 / synth::SAMPLE_RATE as f32;
            assert!(secs > 0.05 && secs < 2.0, "{s:?} {secs}");
            assert!(samples.iter().all(|x| x.abs() <= 1.0));
            assert_eq!(samples.first().copied(), Some(0.0));
        }
    }
}
