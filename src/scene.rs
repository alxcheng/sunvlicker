//! The scene contract and registry. A scene is one runnable unit: a real game
//! screen (`src/game/`) or, in debug builds only, a test scene (`src/dev/scenes/`).
//! See docs/QA.md for how scenes are used.

use macroquad::ui::Ui;

use crate::engine::input::Input;

/// The scene `cargo run` opens in debug builds.
/// Claude changes this line to whatever is being QA'd right now.
pub const FOCUS: &str = "mapgen";

/// The scene release builds start with.
const GAME: &str = "game";

pub trait Scene {
    fn update(&mut self, dt: f32, input: &Input);
    /// Draws in game coordinates (0..800 x 0..600).
    fn draw(&self);
    /// Developer overlay (layout guides), drawn over `draw` when enabled (F2).
    fn draw_guides(&self) {}
    /// Scene-specific controls in the debug window.
    fn debug_ui(&mut self, _ui: &mut Ui) {}
    /// Saved with screenshots, tickets and probe captures.
    fn debug_state(&self) -> String {
        String::new()
    }
    /// Rules that must always hold; each broken rule is one message.
    /// The probe checks these every frame.
    fn check(&self) -> Vec<String> {
        Vec::new()
    }
    /// A named action the probe can trigger (`ProbeStep::Command`), e.g. to
    /// switch a dev scene into a mode worth capturing. Default: ignored.
    fn probe_command(&mut self, _command: &str) {}
    /// Scripted input the probe plays (`cargo run -- --probe <scene>`).
    fn probe_script(&self) -> Vec<ProbeStep> {
        vec![ProbeStep::Wait(1), ProbeStep::capture("start"), ProbeStep::Wait(60), ProbeStep::capture("after-1s")]
    }
}

/// One step of a probe script. Frames are fixed at 1/60 s.
#[derive(Debug, Clone)]
pub enum ProbeStep {
    /// Run this many frames with no input.
    Wait(u32),
    /// Run one frame with the "next" button pressed.
    Advance,
    /// Save a screenshot (with guides) and the scene state under this label.
    Capture(String),
    /// Call `Scene::probe_command` with this text (no frame runs).
    Command(String),
}

impl ProbeStep {
    pub fn capture(label: impl Into<String>) -> Self {
        Self::Capture(label.into())
    }

    pub fn command(text: impl Into<String>) -> Self {
        Self::Command(text.into())
    }
}

/// QA stage a scene belongs to (docs/QA.md).
#[derive(Debug, Clone, Copy)]
pub enum Stage {
    /// A feature on its own, with test content (dev scenes).
    Feature,
    /// The real screen a feature lives on.
    Screen,
    /// The full game start.
    Game,
}

pub struct SceneEntry {
    pub name: &'static str,
    pub stage: Stage,
    pub build: fn() -> Box<dyn Scene>,
}

/// Every runnable scene: dev scenes first (debug builds only), then game scenes.
pub fn all() -> Vec<&'static SceneEntry> {
    let mut scenes: Vec<&'static SceneEntry> = Vec::new();
    #[cfg(debug_assertions)]
    scenes.extend(crate::dev::scenes::SCENES);
    scenes.extend(crate::game::SCENES);
    scenes
}

pub fn find(name: &str) -> Option<usize> {
    all().iter().position(|s| s.name == name)
}

/// Index (into `all()`) of the scene to start with: in debug builds
/// `cargo run -- <name>` if given, else `FOCUS`; release builds start the game.
pub fn startup() -> usize {
    if !cfg!(debug_assertions) {
        return find(GAME).expect("game scene is registered");
    }
    let focus = find(FOCUS).expect("FOCUS names a registered scene");
    match std::env::args().nth(1) {
        None => focus,
        Some(arg) => find(&arg).unwrap_or_else(|| {
            let names: Vec<_> = all().iter().map(|s| s.name).collect();
            eprintln!("unknown scene {arg:?}; available: {}. Starting {FOCUS:?}.", names.join(", "));
            focus
        }),
    }
}
