//! The real game: screens that ship in release builds.
//!
//! Rules: nothing here may use `crate::dev` (it doesn't exist in release builds)
//! or test content from `assets/test/`. A feature joins the game only after
//! passing QA as a dev scene and on its screen (docs/QA.md).

pub mod battle;
pub mod credits;
pub mod effects;
pub mod enemies;
pub mod music;
pub mod world;
mod title;

use crate::scene::{SceneEntry, Stage};

pub const SCENES: &[SceneEntry] = &[
    SceneEntry { name: "game", stage: Stage::Game, build: title::build },
];
