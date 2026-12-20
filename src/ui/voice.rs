//! Typing voices: a short synth blip per revealed letter, like Undertale or
//! Animal Crossing dialogue. Spec: docs/spec/dialogue.md (Voice).

use macroquad::audio::Sound;

use crate::engine::audio;
use crate::engine::synth::{self, SoundParams};
use crate::ui::text_box::Revealed;

/// Largest pitch range in semitones (each semitone in range is pre-rendered).
pub const MAX_RANGE: u8 = 12;

/// How a voice picks each blip's pitch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PitchMode {
    /// Always the base pitch.
    Fixed,
    /// A random pitch in range for each blip.
    Random,
    /// Each letter has its own pitch, so a word always sounds the same.
    PerLetter,
    /// Low to high across the page (questions, excitement).
    Rise,
    /// High to low across the page (sad, trailing off).
    Fall,
}

impl PitchMode {
    pub const ALL: [PitchMode; 5] = [PitchMode::Fixed, PitchMode::Random, PitchMode::PerLetter, PitchMode::Rise, PitchMode::Fall];
}

/// Every lever of a typing voice.
#[derive(Debug, Clone, PartialEq)]
pub struct VoiceParams {
    pub sound: SoundParams,
    /// Blip on every Nth letter that counts (1 = every letter).
    pub every_n: u32,
    /// Punctuation is silent too (spaces always are).
    pub skip_punctuation: bool,
    pub pitch: PitchMode,
    /// Pitches stay within ± this many semitones of the base.
    pub range: u8,
    /// Only use notes of the major pentatonic scale (sounds more musical).
    pub pentatonic: bool,
    /// Stop the previous blip when a new one starts (no overlap).
    pub cut_previous: bool,
    pub volume: f32,
}

impl Default for VoiceParams {
    fn default() -> Self {
        Self {
            sound: SoundParams::default(),
            every_n: 1,
            skip_punctuation: true,
            pitch: PitchMode::Fixed,
            range: 0,
            pentatonic: false,
            cut_previous: false,
            volume: 1.0,
        }
    }
}

/// Decides which letters blip and at what pitch. Pure: no sound involved.
#[derive(Debug, Clone)]
pub struct Picker {
    counted: u32,
    rng: u32,
}

impl Picker {
    pub fn new(seed: u32) -> Self {
        Self { counted: 0, rng: seed.max(1) }
    }

    /// Start of a new page: the next counted letter blips.
    pub fn reset(&mut self) {
        self.counted = 0;
    }

    /// The semitone offset to blip at for this letter, or `None` for silence.
    pub fn pick(&mut self, p: &VoiceParams, r: Revealed) -> Option<i32> {
        if r.c.is_whitespace() || (p.skip_punctuation && r.c.is_ascii_punctuation()) {
            return None;
        }
        self.counted += 1;
        if (self.counted - 1) % p.every_n.max(1) != 0 {
            return None;
        }
        let notes = notes(p.range, p.pentatonic);
        let last = notes.len() - 1;
        let i = match p.pitch {
            PitchMode::Fixed => return Some(0),
            PitchMode::Random => self.next_random() as usize % notes.len(),
            PitchMode::PerLetter => letter_hash(r.c) as usize % notes.len(),
            PitchMode::Rise | PitchMode::Fall => {
                let frac = r.index as f32 / (r.total.max(2) - 1) as f32;
                let i = (frac * last as f32).round() as usize;
                if p.pitch == PitchMode::Rise { i } else { last - i }
            }
        };
        Some(notes[i.min(last)])
    }

    /// xorshift32.
    fn next_random(&mut self) -> u32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        x
    }
}

/// Allowed semitone offsets within ± `range`, low to high (always includes 0).
fn notes(range: u8, pentatonic: bool) -> Vec<i32> {
    let r = i32::from(range.min(MAX_RANGE));
    (-r..=r).filter(|s| !pentatonic || [0, 2, 4, 7, 9].contains(&s.rem_euclid(12))).collect()
}

/// A fixed, well-mixed number per letter, ignoring case.
fn letter_hash(c: char) -> u32 {
    let c = c.to_lowercase().next().unwrap_or(c) as u32;
    c.wrapping_mul(2_654_435_761) >> 16
}

/// A playable voice: the levers plus one pre-rendered sound per semitone in range.
pub struct Voice {
    params: VoiceParams,
    picker: Picker,
    /// `sounds[k]` is offset `k - range`.
    sounds: Vec<Sound>,
    last: Option<usize>,
}

impl Voice {
    pub fn new(params: VoiceParams) -> Self {
        let r = i32::from(params.range.min(MAX_RANGE));
        let sounds = (-r..=r).map(|s| synth::load(&synth::render(&params.sound.transposed(s)))).collect();
        Self { picker: Picker::new(params.sound.seed), params, sounds, last: None }
    }

    pub fn reset(&mut self) {
        self.picker.reset();
    }

    /// Called for each revealed letter; plays a blip if this letter gets one.
    pub fn reveal(&mut self, r: Revealed) {
        if let Some(offset) = self.picker.pick(&self.params, r) {
            self.play(offset);
        }
    }

    /// Plays the blip `offset` semitones from the base (clamped to range).
    pub fn play(&mut self, offset: i32) {
        let range = i32::from(self.params.range.min(MAX_RANGE));
        let k = (offset.clamp(-range, range) + range) as usize;
        if self.params.cut_previous {
            if let Some(last) = self.last {
                audio::stop(&self.sounds[last]);
            }
        }
        audio::play(&self.sounds[k], self.params.volume);
        self.last = Some(k);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reveal(c: char, index: usize, total: usize) -> Revealed {
        Revealed { c, index, total }
    }

    fn picks(p: &VoiceParams, text: &str) -> Vec<Option<i32>> {
        let mut picker = Picker::new(1);
        let n = text.chars().count();
        text.chars().enumerate().map(|(i, c)| picker.pick(p, reveal(c, i, n))).collect()
    }

    #[test]
    fn spaces_and_punctuation_are_silent() {
        let p = VoiceParams::default();
        assert_eq!(picks(&p, "a b!"), vec![Some(0), None, Some(0), None]);
        let p = VoiceParams { skip_punctuation: false, ..p };
        assert_eq!(picks(&p, "a b!"), vec![Some(0), None, Some(0), Some(0)]);
    }

    #[test]
    fn every_n_counts_only_sounding_letters() {
        let p = VoiceParams { every_n: 2, ..Default::default() };
        assert_eq!(picks(&p, "ab cd"), vec![Some(0), None, None, Some(0), None]);
    }

    #[test]
    fn per_letter_is_consistent_and_in_range() {
        let p = VoiceParams { pitch: PitchMode::PerLetter, range: 5, ..Default::default() };
        let a = picks(&p, "hello Hello");
        assert_eq!(a[..5], a[6..]); // case-insensitive, same word same tune
        assert!(a.iter().flatten().all(|s| (-5..=5).contains(s)));
    }

    #[test]
    fn random_stays_in_range_and_pentatonic() {
        let p = VoiceParams { pitch: PitchMode::Random, range: 12, pentatonic: true, ..Default::default() };
        let all = picks(&p, &"x".repeat(200));
        assert!(all.iter().flatten().all(|s| (-12..=12).contains(s) && [0, 2, 4, 7, 9].contains(&s.rem_euclid(12))));
        let distinct: std::collections::BTreeSet<_> = all.iter().flatten().collect();
        assert!(distinct.len() > 5, "random should vary: {distinct:?}");
    }

    #[test]
    fn rise_and_fall_span_the_range() {
        let p = VoiceParams { pitch: PitchMode::Rise, range: 3, ..Default::default() };
        let rise = picks(&p, "abcdefg");
        assert_eq!(rise.first(), Some(&Some(-3)));
        assert_eq!(rise.last(), Some(&Some(3)));
        let p = VoiceParams { pitch: PitchMode::Fall, ..p };
        assert_eq!(picks(&p, "abcdefg").first(), Some(&Some(3)));
    }

    #[test]
    fn notes_include_zero() {
        assert_eq!(notes(0, false), vec![0]);
        assert_eq!(notes(0, true), vec![0]);
        assert_eq!(notes(3, true), vec![-3, 0, 2]);
    }
}
