//! Player input for one frame, as game actions rather than keys, so the same
//! scene code runs from the keyboard or from a scripted probe (src/dev/probe.rs).
//! Esc is not an action (it only cancels a feedback ticket in debug builds).

use macroquad::prelude::*;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Input {
    /// "Next" / confirm button: Space, Enter or Z.
    pub advance: bool,
    /// Back / cancel: Backspace or X.
    pub back: bool,
    /// Arrow keys (one press each, no auto-repeat).
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    /// Arrow keys held down this frame (for walking).
    pub held_up: bool,
    pub held_down: bool,
    pub held_left: bool,
    pub held_right: bool,
}

impl Input {
    pub fn from_keyboard() -> Self {
        let any = |keys: &[KeyCode]| keys.iter().any(|&k| is_key_pressed(k));
        Self {
            advance: any(&[KeyCode::Space, KeyCode::Enter, KeyCode::Z]),
            back: any(&[KeyCode::Backspace, KeyCode::X]),
            up: is_key_pressed(KeyCode::Up),
            down: is_key_pressed(KeyCode::Down),
            left: is_key_pressed(KeyCode::Left),
            right: is_key_pressed(KeyCode::Right),
            held_up: is_key_down(KeyCode::Up),
            held_down: is_key_down(KeyCode::Down),
            held_left: is_key_down(KeyCode::Left),
            held_right: is_key_down(KeyCode::Right),
        }
    }

    /// One action by name, for probe scripts: "confirm", "back", "up", "down", "left", "right".
    pub fn named(name: &str) -> Option<Self> {
        let mut i = Self::default();
        match name {
            "confirm" => i.advance = true,
            "back" => i.back = true,
            "up" => i.up = true,
            "down" => i.down = true,
            "left" => i.left = true,
            "right" => i.right = true,
            _ => return None,
        }
        Some(i)
    }
}
