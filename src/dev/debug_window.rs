//! In-game debug window for QA (debug builds only).
//! F1 window, F2 layout guides, F11 write a feedback ticket, F12 screenshot.

use std::time::{SystemTime, UNIX_EPOCH};

use macroquad::prelude::*;
use macroquad::ui::{hash, root_ui, widgets::Editbox, widgets::Window, Ui};

use crate::dlog;
use crate::engine::logbook;
use crate::scene::{self, Scene, SceneEntry};
use crate::engine::screen::Screen;
use crate::dev::tickets::{self, Draft};

const SCREENSHOT_DIR: &str = "qa/screenshots";
const CRASH_DIR: &str = "qa/crashes";

/// How many broken rules to list in the window.
const MAX_RULES_SHOWN: usize = 5;
/// Log lines shown at the bottom of the window.
const LOG_LINES_SHOWN: usize = 6;
/// Log lines saved with screenshots, tickets and crash reports.
const LOG_LINES_SAVED: usize = 200;
/// Re-read ticket statuses this often, so tickets Claude closes disappear.
const TICKET_RESCAN_FRAMES: u32 = 120;
/// macroquad's default editbox font size (ui::Skin::editbox_style).
const EDITOR_FONT_SIZE: u16 = 16;
/// Editbox width not available to text: inner margins and the scrollbar.
const EDITOR_SIDE_SPACE: f32 = 24.0;

/// A ticket being written: what was captured, plus the text typed so far.
struct Writing {
    draft: Draft,
    text: String,
    /// Shown when saving fails or the text is empty.
    error: Option<String>,
}

pub struct DebugWindow {
    open: bool,
    /// Draw the scene's layout guides over it.
    guides: bool,
    /// Message about the last screenshot or ticket, shown in the window.
    status: Option<String>,
    /// Rules broken last frame, to log when a rule starts or stops breaking.
    last_broken: Vec<String>,
    writing: Option<Writing>,
    open_tickets: Vec<String>,
    frames_since_scan: u32,
}

impl DebugWindow {
    pub fn new() -> Self {
        Self {
            open: true,
            guides: false,
            status: None,
            last_broken: Vec::new(),
            writing: None,
            open_tickets: tickets::open_ids(),
            frames_since_scan: 0,
        }
    }

    pub fn guides(&self) -> bool {
        self.guides
    }

    /// True while the tester is writing a ticket: the game is paused and keys
    /// (including Esc) go to the text box, not the game.
    pub fn writing_ticket(&self) -> bool {
        self.writing.is_some()
    }

    /// Handles debug keys and draws the window. Returns a scene index to load
    /// when the tester switches or reloads the scene.
    pub fn update(&mut self, current: usize, scene: &mut dyn Scene, screen: &Screen) -> Option<usize> {
        let scenes = scene::all();
        let entry = scenes[current];
        self.frames_since_scan += 1;
        if self.frames_since_scan >= TICKET_RESCAN_FRAMES {
            self.open_tickets = tickets::open_ids();
            self.frames_since_scan = 0;
        }

        let broken = scene.check();
        self.log_rule_changes(&broken);

        if self.writing.is_some() {
            self.ticket_window();
            return None;
        }

        if is_key_pressed(KeyCode::F1) {
            self.open = !self.open;
        }
        if is_key_pressed(KeyCode::F2) {
            self.guides = !self.guides;
            dlog!("debug: guides {}", if self.guides { "on" } else { "off" });
        }
        let mut screenshot = is_key_pressed(KeyCode::F12);
        let mut new_ticket = is_key_pressed(KeyCode::F11);
        let mut load = None;

        if self.open {
            let names: Vec<&str> = scenes.iter().map(|s| s.name).collect();
            let status = self.status.as_deref();
            let open_tickets = &self.open_tickets;
            let guides = &mut self.guides;
            let log = logbook::recent(LOG_LINES_SHOWN);

            Window::new(hash!(), vec2(10.0, 10.0), vec2(380.0, (screen_height() - 20.0).max(300.0)))
                .label("Debug (F1)")
                .ui(&mut root_ui(), |ui| {
                    ui.label(None, &format!("{} ({:?})  {} fps", entry.name, entry.stage, get_fps()));
                    if broken.is_empty() {
                        ui.label(None, "rules: all ok");
                    } else {
                        ui.label(None, &format!("rules: {} BROKEN", broken.len()));
                        for rule in broken.iter().take(MAX_RULES_SHOWN) {
                            ui.label(None, &format!("- {rule}"));
                        }
                    }
                    ui.checkbox(hash!(), "layout guides (F2)", guides);

                    let mut selected = current;
                    ui.combo_box(hash!(), "scene", &names, &mut selected);
                    if selected != current {
                        load = Some(selected);
                    }
                    if ui.button(None, "Reload scene") {
                        load = Some(current);
                    }

                    ui.separator();
                    if ui.button(None, "Write feedback ticket (F11)") {
                        new_ticket = true;
                    }
                    if ui.button(None, "Capture screenshot (F12)") {
                        screenshot = true;
                    }
                    let tickets = if open_tickets.is_empty() { "none".to_owned() } else { open_tickets.join(" ") };
                    ui.label(None, &format!("open tickets: {tickets}"));
                    if let Some(status) = status {
                        ui.label(None, status);
                    }

                    ui.separator();
                    scene.debug_ui(ui);

                    ui.separator();
                    ui.label(None, "log (newest last):");
                    for line in &log {
                        ui.label(None, line);
                    }
                });
        }

        if screenshot {
            self.status = Some(save_screenshot(entry, scene, screen));
        }
        if new_ticket {
            self.start_ticket(entry, scene, screen);
        }
        if let Some(next) = load {
            dlog!("debug: load scene {}", scenes[next].name);
            self.last_broken.clear();
        }
        load
    }

    /// Captures the moment and opens the ticket editor (the game pauses).
    fn start_ticket(&mut self, entry: &SceneEntry, scene: &dyn Scene, screen: &Screen) {
        dlog!("debug: writing a feedback ticket");
        let draft = Draft {
            scene: entry.name,
            stage: format!("{:?}", entry.stage),
            unix_time: unix_seconds(),
            state: scene.debug_state(),
            log: logbook::recent(LOG_LINES_SAVED),
            screenshot: screen.capture(),
        };
        self.writing = Some(Writing { draft, text: String::new(), error: None });
    }

    /// The ticket editor window, centered on the screen.
    fn ticket_window(&mut self) {
        let Some(writing) = self.writing.as_mut() else { return };
        let size = vec2(520.0, 330.0);
        let pos = (vec2(screen_width(), screen_height()) - size) / 2.0;
        let editor_id = hash!();
        let mut save = false;
        let mut cancel = is_key_pressed(KeyCode::Escape);

        // The editbox can't wrap, so wrap the text ourselves to the box width.
        let editor_size = vec2(500.0, 200.0);
        let advance = measure_text("m", None, EDITOR_FONT_SIZE, 1.0).width.max(1.0);
        let max_chars = ((editor_size.x - EDITOR_SIDE_SPACE) / advance).max(10.0) as usize;
        let wrapped = tickets::soft_wrap(&writing.text, max_chars);
        if wrapped != writing.text {
            writing.text = wrapped;
        }

        Window::new(hash!(), pos, size).label("Feedback ticket (game paused)").ui(&mut root_ui(), |ui: &mut Ui| {
            ui.label(None, &format!("scene: {} ({})", writing.draft.scene, writing.draft.stage));
            ui.label(None, "What's wrong, or what should change? Screenshot, state and log are attached.");
            Editbox::new(editor_id, editor_size).ui(ui, &mut writing.text);
            if let Some(error) = &writing.error {
                ui.label(None, error);
            }
            if ui.button(None, "Save ticket") {
                save = true;
            }
            ui.same_line(0.0);
            if ui.button(None, "Cancel (Esc)") {
                cancel = true;
            }
        });
        // Keep typing going to the text box without needing a click.
        root_ui().set_input_focus(editor_id);

        if cancel {
            dlog!("debug: ticket cancelled");
            self.writing = None;
        } else if save {
            if writing.text.trim().is_empty() {
                writing.error = Some("Write something first (or Cancel).".to_owned());
                return;
            }
            match tickets::save(&writing.draft, &writing.text) {
                Ok(id) => {
                    dlog!("debug: ticket {id} saved to {}/{id}.md", tickets::DIR);
                    self.status = Some(format!("saved ticket {id}"));
                    self.writing = None;
                    self.open_tickets = tickets::open_ids();
                }
                Err(e) => writing.error = Some(format!("couldn't save: {e}")),
            }
        }
    }

    /// Logs each rule when it starts breaking and when it holds again.
    fn log_rule_changes(&mut self, broken: &[String]) {
        for rule in broken.iter().filter(|r| !self.last_broken.contains(r)) {
            dlog!("RULE BROKEN: {rule}");
        }
        for rule in self.last_broken.iter().filter(|r| !broken.contains(r)) {
            dlog!("rule ok again: {rule}");
        }
        self.last_broken = broken.to_vec();
    }
}

fn unix_seconds() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// The last `LOG_LINES_SAVED` log lines as a text section.
fn log_section() -> String {
    let lines = logbook::recent(LOG_LINES_SAVED);
    format!("recent log ({} lines, oldest first):\n{}\n", lines.len(), lines.join("\n"))
}

/// Saves the current game frame as a png plus a txt with the scene's state and
/// the recent log. Returns a status message.
fn save_screenshot(entry: &SceneEntry, scene: &dyn Scene, screen: &Screen) -> String {
    let time = unix_seconds();
    let base = format!("{SCREENSHOT_DIR}/{time}_{}", entry.name);

    if let Err(e) = std::fs::create_dir_all(SCREENSHOT_DIR) {
        return format!("couldn't create {SCREENSHOT_DIR}: {e}");
    }
    screen.capture().export_png(&format!("{base}.png"));
    let info = format!(
        "scene: {}\nstage: {:?}\nunix_time: {time}\n\nstate:\n{}\n\n{}",
        entry.name,
        entry.stage,
        scene.debug_state(),
        log_section(),
    );
    if let Err(e) = std::fs::write(format!("{base}.txt"), info) {
        return format!("couldn't write {base}.txt: {e}");
    }
    dlog!("debug: screenshot saved {base}.png / .txt");
    format!("saved {base}.png")
}

/// On a panic, also write `qa/crashes/<time>_crash.txt` with the panic message
/// and the recent log, then crash as usual.
pub fn install_crash_report() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let path = format!("{CRASH_DIR}/{}_crash.txt", unix_seconds());
        let report = format!("panic: {info}\n\n{}", log_section());
        if std::fs::create_dir_all(CRASH_DIR).and_then(|()| std::fs::write(&path, report)).is_ok() {
            let _ = std::io::Write::write_all(&mut std::io::stderr(), format!("crash report saved: {path}\n").as_bytes());
        }
        default_hook(info);
    }));
}
