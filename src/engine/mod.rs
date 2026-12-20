//! Platform layer shared by game and dev code: the fixed game screen, input
//! as game actions, the event log, and sound (synth + playback).

pub mod audio;
pub mod input;
pub mod logbook;
pub mod screen;
pub mod synth;
