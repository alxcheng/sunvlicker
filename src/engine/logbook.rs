//! An in-memory log of recent game events. Every line is also printed to
//! stderr. Feedback captures and crash reports include the most recent lines.
//!
//! Use the `dlog!` macro like `format!`: `dlog!("box {} shown", n)`.

use std::collections::VecDeque;
use std::io::Write as _;
use std::sync::Mutex;

/// Lines kept in memory; older ones are dropped.
const CAPACITY: usize = 500;

static LINES: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());

/// Adds a line (already formatted) to the log and prints it.
pub fn push(line: String) {
    // Not `eprintln!`: that panics if stderr is closed (e.g. piped into `head`),
    // and the log must never crash the game.
    let _ = writeln!(std::io::stderr(), "{line}");
    let mut lines = LINES.lock().unwrap_or_else(|e| e.into_inner());
    if lines.len() == CAPACITY {
        lines.pop_front();
    }
    lines.push_back(line);
}

/// The last `n` lines, oldest first.
pub fn recent(n: usize) -> Vec<String> {
    let lines = LINES.lock().unwrap_or_else(|e| e.into_inner());
    lines.iter().skip(lines.len().saturating_sub(n)).cloned().collect()
}

/// Logs a line prefixed with the game time in seconds, e.g. `[  12.345] box 2 shown`.
#[macro_export]
macro_rules! dlog {
    ($($arg:tt)*) => {
        $crate::engine::logbook::push(format!("[{:>8.3}] {}", macroquad::time::get_time(), format!($($arg)*)))
    };
}
