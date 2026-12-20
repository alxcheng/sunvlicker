//! Claude's test window (debug builds only): plays a scene's scripted input at a
//! fixed 1/60 s step, checks its rules every frame, and saves annotated
//! screenshots + a report to `target/probe/<scene>/`.
//!
//! `cargo run -- --probe <scene>` (default: FOCUS) or `cargo run -- --probe all`.
//! Exit code: 0 = no broken rules, 1 = some rule broke, 2 = unknown scene.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;

use macroquad::prelude::*;

use crate::engine::input::Input;
use crate::scene::{all, find, ProbeStep, Scene, FOCUS};
use crate::engine::screen::Screen;

const DT: f32 = 1.0 / 60.0;
const OUT_DIR: &str = "target/probe";

/// The scene name if the program was started with `--probe [scene]`.
pub fn requested() -> Option<String> {
    let mut args = std::env::args().skip(1);
    (args.next()? == "--probe").then(|| args.next().unwrap_or_else(|| FOCUS.to_owned()))
}

/// Probes one scene, or every scene for "all". Returns the process exit code.
pub async fn run(name: &str, screen: &Screen) -> i32 {
    // The probe watches, it doesn't listen: keep it silent.
    crate::engine::audio::set_muted(true);
    let names: Vec<&str> = if name == "all" {
        all().iter().map(|s| s.name).collect()
    } else if find(name).is_some() {
        vec![name]
    } else {
        let names: Vec<_> = all().iter().map(|s| s.name).collect();
        eprintln!("unknown scene {name:?}; available: {}, all", names.join(", "));
        return 2;
    };

    let mut failed = false;
    for name in names {
        failed |= !probe_scene(name, screen).await;
    }
    i32::from(failed)
}

/// Plays one scene's probe script. Returns true if no rule broke.
async fn probe_scene(name: &str, screen: &Screen) -> bool {
    let entry = all()[find(name).expect("caller checked the name")];
    let dir = format!("{OUT_DIR}/{name}");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("can create the probe output directory");

    let mut scene = (entry.build)();
    let mut frame = 0u32;
    let mut captures = 0u32;
    let mut log = String::new();
    // Broken rule -> first frame it was seen.
    let mut broken: BTreeMap<String, u32> = BTreeMap::new();

    for step in scene.probe_script() {
        match step {
            ProbeStep::Wait(n) => {
                for _ in 0..n {
                    run_frame(scene.as_mut(), Input::default(), screen, &mut frame, &mut broken).await;
                }
            }
            ProbeStep::Advance => {
                let input = Input { advance: true, ..Input::default() };
                run_frame(scene.as_mut(), input, screen, &mut frame, &mut broken).await;
            }
            ProbeStep::Command(text) => {
                scene.probe_command(&text);
                let _ = writeln!(log, "command: {text}");
            }
            ProbeStep::Capture(label) => {
                captures += 1;
                let file = format!("{captures:02}_{label}.png");
                screen.capture().export_png(&format!("{dir}/{file}"));
                let state = scene.debug_state().replace('\n', "\n    ");
                let _ = writeln!(log, "{file} | frame {frame}\n    {state}");
            }
        }
    }

    let mut report = format!("scene: {name} ({:?})\nframes: {frame}\ncaptures: {captures}\n", entry.stage);
    if broken.is_empty() {
        report.push_str("broken rules: none\n");
    } else {
        let _ = writeln!(report, "broken rules: {}", broken.len());
        for (rule, first) in &broken {
            let _ = writeln!(report, "  [frame {first}] {rule}");
        }
    }
    let _ = fs::write(format!("{dir}/log.txt"), log);
    let _ = fs::write(format!("{dir}/report.txt"), &report);
    println!("--- probe {dir}\n{report}");
    broken.is_empty()
}

async fn run_frame(
    scene: &mut dyn Scene,
    input: Input,
    screen: &Screen,
    frame: &mut u32,
    broken: &mut BTreeMap<String, u32>,
) {
    scene.update(DT, &input);
    for rule in scene.check() {
        broken.entry(rule).or_insert(*frame);
    }

    screen.begin();
    clear_background(DARKBLUE);
    scene.draw();
    scene.draw_guides();
    screen.present();
    next_frame().await;
    *frame += 1;
}
