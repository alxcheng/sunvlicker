//! Menu blips (move, confirm, back, error), made with the synth so they
//! match the typing voices: soft, low-passed, no instant attacks.

use macroquad::audio::Sound;

use crate::engine::audio;
use crate::engine::synth::{self, SoundParams, Wave};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuSound {
    Move,
    Confirm,
    Back,
    Error,
}

impl MenuSound {
    pub const ALL: [MenuSound; 4] = [MenuSound::Move, MenuSound::Confirm, MenuSound::Back, MenuSound::Error];

    pub fn params(self) -> SoundParams {
        let d = SoundParams::default();
        match self {
            // A short soft tick.
            MenuSound::Move => SoundParams { wave: Wave::Triangle, freq: 560.0, attack: 0.003, hold: 0.02, release: 0.03, lowpass: 0.45, volume: 0.25, ..d },
            // Triangle a fifth up (the "Next page" sound).
            MenuSound::Confirm => SoundParams { wave: Wave::Triangle, freq: 480.0, attack: 0.004, hold: 0.08, release: 0.06, arp_semitones: 7.0, arp_time: 0.045, lowpass: 0.5, volume: 0.3, ..d },
            // Sine sliding down.
            MenuSound::Back => SoundParams { wave: Wave::Sine, freq: 620.0, attack: 0.005, hold: 0.05, release: 0.07, slide: -1.5, volume: 0.28, ..d },
            // Low triangle wobbling a half step.
            MenuSound::Error => SoundParams { wave: Wave::Triangle, freq: 260.0, attack: 0.004, hold: 0.16, release: 0.05, arp_semitones: -1.0, arp_time: 0.04, retrigger: 0.08, lowpass: 0.3, volume: 0.35, ..d },
        }
    }
}

/// The four sounds, rendered once.
pub struct MenuSounds {
    sounds: Vec<Sound>,
    pub volume: f32,
    pub enabled: bool,
}

impl MenuSounds {
    pub fn new() -> Self {
        let sounds = MenuSound::ALL.iter().map(|s| synth::load(&synth::render(&s.params()))).collect();
        Self { sounds, volume: 1.0, enabled: true }
    }

    pub fn play(&self, sound: MenuSound) {
        if self.enabled {
            let i = MenuSound::ALL.iter().position(|&s| s == sound).unwrap_or(0);
            audio::play(&self.sounds[i], self.volume);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::synth::{brightness, render};

    /// Same gentle targets as the typing sounds (docs/spec/synth.md).
    #[test]
    fn menu_sounds_are_gentle() {
        for s in MenuSound::ALL {
            let p = s.params();
            let samples = render(&p);
            let peak = samples.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(peak <= 0.4, "{s:?} peak {peak}");
            assert!(brightness(&samples) <= 0.08, "{s:?} brightness");
            assert!(p.attack >= 0.002, "{s:?} attack");
        }
    }
}
