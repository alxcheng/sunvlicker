//! Feedback tickets (debug builds only): the tester's written feedback plus a
//! screenshot, the scene state and the recent log, saved as
//! `qa/tickets/T001.md` + `T001.png`. A ticket stays `status: open` until
//! Claude closes it (docs/QA.md).

use std::fs;
use std::io;

use macroquad::prelude::Image;

pub const DIR: &str = "qa/tickets";

/// Everything captured when the tester starts writing a ticket. The game is
/// paused while they write, so this is what they were looking at.
pub struct Draft {
    pub scene: &'static str,
    pub stage: String,
    pub unix_time: u64,
    pub state: String,
    pub log: Vec<String>,
    pub screenshot: Image,
}

/// Word-wraps `text` for the ticket editor, which has no wrapping of its own:
/// in any line longer than `max_chars`, the last space that keeps it within the
/// limit becomes a line break. Only spaces are replaced (one character for one),
/// so the editor's cursor position stays valid. Words longer than a line are
/// left alone.
pub fn soft_wrap(text: &str, max_chars: usize) -> String {
    let mut out = String::with_capacity(text.len());
    for (i, line) in text.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let mut rest = line;
        while rest.chars().count() > max_chars {
            // Look at the first max_chars + 1 characters: a space right at the
            // limit can still become the break.
            let window = rest.char_indices().nth(max_chars + 1).map_or(rest.len(), |(b, _)| b);
            match rest[..window].rfind(' ') {
                Some(b) if b > 0 => {
                    out.push_str(&rest[..b]);
                    out.push('\n');
                    rest = &rest[b + 1..];
                }
                _ => break,
            }
        }
        out.push_str(rest);
    }
    out
}

/// Writes the ticket and its screenshot. Returns the new ticket id, e.g. "T004".
pub fn save(draft: &Draft, feedback: &str) -> io::Result<String> {
    fs::create_dir_all(DIR)?;
    let id = format!("T{:03}", next_number(&file_names()?));
    draft.screenshot.export_png(&format!("{DIR}/{id}.png"));
    fs::write(format!("{DIR}/{id}.md"), render(&id, draft, feedback))?;
    Ok(id)
}

/// Ids of tickets whose status is `open`, sorted.
pub fn open_ids() -> Vec<String> {
    let mut ids: Vec<String> = file_names()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|name| {
            let id = name.strip_suffix(".md")?;
            ticket_number(id)?;
            let text = fs::read_to_string(format!("{DIR}/{name}")).ok()?;
            (status(&text) == Some("open")).then(|| id.to_owned())
        })
        .collect();
    ids.sort();
    ids
}

fn file_names() -> io::Result<Vec<String>> {
    match fs::read_dir(DIR) {
        Ok(entries) => Ok(entries.filter_map(|e| e.ok()?.file_name().into_string().ok()).collect()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

/// "T012" -> 12.
fn ticket_number(id: &str) -> Option<u32> {
    let digits = id.strip_prefix('T')?;
    (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())).then(|| digits.parse().ok())?
}

/// One more than the highest ticket number among `names` (files like "T003.md").
fn next_number(names: &[String]) -> u32 {
    names
        .iter()
        .filter_map(|n| ticket_number(n.split('.').next()?))
        .max()
        .map_or(1, |n| n + 1)
}

/// The value of the first `status:` line.
fn status(ticket: &str) -> Option<&str> {
    ticket.lines().find_map(|l| l.strip_prefix("status:")).map(str::trim)
}

/// Ticket title: the feedback's first non-empty line, at most 60 characters.
fn title(feedback: &str) -> String {
    let line = feedback.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("(no text)");
    if line.chars().count() > 60 {
        format!("{}…", line.chars().take(59).collect::<String>())
    } else {
        line.to_owned()
    }
}

fn render(id: &str, draft: &Draft, feedback: &str) -> String {
    format!(
        "# {id}: {title}\n\n\
         status: open\n\
         opened: {opened} UTC (unix {unix})\n\
         scene: {scene} ({stage})\n\
         screenshot: {id}.png\n\n\
         ## Feedback\n\n{feedback}\n\n\
         ## State\n\n```text\n{state}\n```\n\n\
         ## Recent log ({log_len} lines, oldest first)\n\n```text\n{log}\n```\n\n\
         ## Resolution\n\n\
         (Claude: describe the fix and the date here, then set `status: closed`.)\n",
        title = title(feedback),
        opened = utc(draft.unix_time),
        unix = draft.unix_time,
        scene = draft.scene,
        stage = draft.stage,
        feedback = feedback.trim(),
        state = draft.state,
        log_len = draft.log.len(),
        log = draft.log.join("\n"),
    )
}

/// Unix seconds -> "YYYY-MM-DD HH:MM" in UTC (days-to-civil algorithm by Howard Hinnant).
fn utc(unix: u64) -> String {
    let days = (unix / 86_400) as i64;
    let secs = unix % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02} {:02}:{:02}", secs / 3600, secs % 3600 / 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_continue_after_the_highest() {
        let names = |n: &[&str]| n.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(next_number(&names(&[])), 1);
        assert_eq!(next_number(&names(&["T001.md", "T001.png", "T007.md", "README.md", "Tx.md"])), 8);
    }

    #[test]
    fn reads_status() {
        assert_eq!(status("# T1: x\n\nstatus: open\n"), Some("open"));
        assert_eq!(status("status:   closed  \nstatus: open"), Some("closed"));
        assert_eq!(status("no status"), None);
    }

    #[test]
    fn title_is_first_line_capped() {
        assert_eq!(title("\n  text too small \nmore"), "text too small");
        assert_eq!(title("   "), "(no text)");
        assert_eq!(title(&"a".repeat(70)).chars().count(), 60);
    }

    #[test]
    fn soft_wrap_breaks_at_the_last_fitting_space() {
        assert_eq!(soft_wrap("aaa bbb ccc", 7), "aaa bbb\nccc");
        assert_eq!(soft_wrap("aaa bbb ccc ddd", 7), "aaa bbb\nccc ddd");
        // A space exactly at the limit becomes the break.
        assert_eq!(soft_wrap("aaaaaaa bbb", 7), "aaaaaaa\nbbb");
        // Existing breaks, short lines and over-long words are kept.
        assert_eq!(soft_wrap("ab\ncd", 7), "ab\ncd");
        assert_eq!(soft_wrap("abcdefghij", 7), "abcdefghij");
        // Same length in characters, so the editor cursor stays valid.
        let text = "the quick brown fox jumps over the lazy dog";
        assert_eq!(soft_wrap(text, 10).chars().count(), text.chars().count());
        // Wrapping again changes nothing.
        let once = soft_wrap(text, 10);
        assert_eq!(soft_wrap(&once, 10), once);
    }

    #[test]
    fn formats_utc() {
        assert_eq!(utc(0), "1970-01-01 00:00");
        assert_eq!(utc(951_782_400), "2000-02-29 00:00");
        assert_eq!(utc(1_794_973_672), "2026-11-18 03:47"); // 19:47 on 11-17 in UTC−8
    }
}
