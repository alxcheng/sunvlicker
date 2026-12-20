//! Entry point and frame loop. Layout of `src/` (see README.md):
//!   engine/  platform layer: game screen, input, event log      (ships)
//!   ui/      reusable UI: glyphs, text boxes, dialogue           (ships)
//!   game/    real game screens                                    (ships)
//!   scene.rs scene contract + registry + FOCUS                    (ships)
//!   dev/     debug window, tickets, probe, test scenes   (debug builds only)

// Release builds compile `dev` out, leaving its hooks unused.
#![cfg_attr(not(debug_assertions), allow(dead_code, unused_mut))]

#[cfg(debug_assertions)]
mod dev;
mod engine;
mod game;
mod scene;
mod ui;

use macroquad::prelude::*;

use engine::input::Input;
use engine::screen::{Screen, SIZE};

fn window_conf() -> Conf {
    Conf {
        window_title: "SUNVLICKER".to_owned(),
        fullscreen: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let screen = Screen::new(SIZE);

    #[cfg(debug_assertions)]
    dev::debug_window::install_crash_report();

    // Claude's scripted test run: `cargo run -- --probe <scene|all>` (docs/QA.md).
    #[cfg(debug_assertions)]
    if let Some(name) = dev::probe::requested() {
        std::process::exit(dev::probe::run(&name, &screen).await);
    }

    // Which scene runs: see scene::FOCUS and docs/QA.md.
    let scenes = scene::all();
    let mut current = scene::startup();
    let mut active = (scenes[current].build)();
    dlog!("scene: {} started", scenes[current].name);

    #[cfg(debug_assertions)]
    let mut debug = dev::debug_window::DebugWindow::new();

    loop {
        // While a feedback ticket is being written the game is paused and keys
        // (including Esc) belong to the ticket editor.
        #[cfg(debug_assertions)]
        let paused = debug.writing_ticket();
        #[cfg(not(debug_assertions))]
        let paused = false;

        // Esc does nothing here: close the window to quit.
        if !paused {
            active.update(get_frame_time(), &Input::from_keyboard());
        }

        screen.begin();
        clear_background(DARKBLUE);
        active.draw();
        #[cfg(debug_assertions)]
        if debug.guides() {
            active.draw_guides();
        }
        screen.present();

        #[cfg(debug_assertions)]
        if let Some(next) = debug.update(current, active.as_mut(), &screen) {
            current = next;
            active = (scenes[current].build)();
        }

        next_frame().await;
    }
}
