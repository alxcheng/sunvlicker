//! Music tracks bundled into the game (credits: `credits.rs`).

/// Title screen: "ambient" by Treethletress999 (CC BY 4.0), an 84 s ambient
/// piano piece, converted from the original MP3 to 16 kHz mono 16-bit WAV
/// because macroquad's decoder reads WAV/OGG only.
pub const TITLE_THEME_WAV: &[u8] = include_bytes!("../../assets/music/ambient_piano_by_treethletress999.wav");

/// Title screen, under the theme: "ambient01_office.wav" by AniCator
/// (CC BY 4.0), an 11.5 s seamless office room-tone loop (44.1 kHz stereo).
pub const TITLE_AMBIENCE_WAV: &[u8] = include_bytes!("../../assets/music/office_room_tone_loop_by_anicator.wav");

/// Battles: "136 BPM Industrial Ambient Loop #13985" by looplicator
/// (CC BY 4.0), a 14.1 s seamless loop, converted from 32-bit to 16-bit WAV
/// (44.1 kHz stereo).
pub const BATTLE_THEME_WAV: &[u8] = include_bytes!("../../assets/music/industrial_ambient_loop_136bpm_by_looplicator.wav");
