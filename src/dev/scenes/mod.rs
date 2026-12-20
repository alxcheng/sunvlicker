//! Test scenes (debug builds only): each exercises one feature with test
//! content, for QA stage 1 (docs/QA.md).

mod backdrop_presets;
mod battle_bg;
mod dialogue;
mod enemy_fx;
mod turn_order;
mod glyphs;
mod impact_fx;
mod mapgen;
mod menu_trees;
mod menus;
mod poems;
mod sound_presets;
mod sounds;
mod textbox;
mod textbox_edges;
mod tiles;
mod title;
mod transition_presets;
mod transitions;

use macroquad::ui::{hash, Ui};

use crate::engine::input::Input;
use crate::scene::{ProbeStep, SceneEntry, Stage};
use crate::ui::dialogue::Dialogue;

pub const SCENES: &[SceneEntry] = &[
    SceneEntry { name: "glyphs", stage: Stage::Feature, build: glyphs::build },
    SceneEntry { name: "textbox", stage: Stage::Feature, build: textbox::build },
    SceneEntry { name: "textbox_edges", stage: Stage::Feature, build: textbox_edges::build },
    SceneEntry { name: "dialogue", stage: Stage::Feature, build: dialogue::build },
    SceneEntry { name: "sounds", stage: Stage::Feature, build: sounds::build },
    SceneEntry { name: "transitions", stage: Stage::Feature, build: transitions::build },
    SceneEntry { name: "battle_bg", stage: Stage::Feature, build: battle_bg::build },
    SceneEntry { name: "menus", stage: Stage::Feature, build: menus::build },
    SceneEntry { name: "title", stage: Stage::Screen, build: title::build },
    SceneEntry { name: "enemy_fx", stage: Stage::Feature, build: enemy_fx::build },
    SceneEntry { name: "turn_order", stage: Stage::Feature, build: turn_order::build },
    SceneEntry { name: "impact_fx", stage: Stage::Feature, build: impact_fx::build },
    SceneEntry { name: "mapgen", stage: Stage::Feature, build: mapgen::build },
    SceneEntry { name: "tiles", stage: Stage::Feature, build: tiles::build },
];

/// Probe script for dialogue scenes: watch typing start, then for `rounds`
/// rounds, finish the page (capture it) and move on.
fn dialogue_probe_script(rounds: usize) -> Vec<ProbeStep> {
    let mut steps = vec![ProbeStep::Wait(20), ProbeStep::capture("typing")];
    for round in 1..=rounds {
        steps.push(ProbeStep::Advance);
        steps.push(ProbeStep::Wait(1));
        steps.push(ProbeStep::capture(format!("round{round:02}-page-shown")));
        steps.push(ProbeStep::Advance);
        steps.push(ProbeStep::Wait(1));
    }
    steps
}

/// The "next" button steps a dialogue forward, looping back to the start at the end.
fn advance_on_input(dialogue: &mut Dialogue, input: &Input) {
    if input.advance {
        dialogue.advance();
        if dialogue.is_finished() {
            dialogue.restart();
        }
    }
}

/// Debug slider for typing speed, in frames per letter at 60 fps.
fn typing_speed_ui(ui: &mut Ui, dialogue: &mut Dialogue) {
    let mut frames = dialogue.step_seconds * 60.0;
    ui.slider(hash!(), "frames/letter", 1.0..10.0, &mut frames);
    dialogue.step_seconds = frames.round().max(1.0) / 60.0;
}
