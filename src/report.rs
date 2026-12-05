//! What `bp` tells on stderr besides the commands it runs, as cargo does: `warning:` and `error:` lines, the
//! rest of a warning indented below. On a terminal, warnings are told at the end of the command, where the
//! output of Docker Compose no longer scrolls them away.

use std::cell::RefCell;
use std::fmt::Write as _;
use std::io::IsTerminal;

const RED: &str = "\x1b[31m";
const YELLOW: &str = "\x1b[33m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const RESET: &str = "\x1b[0m";

thread_local! {
    static WARNINGS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn terminal() -> bool {
    std::io::stderr().is_terminal()
}

fn colored() -> bool {
    terminal() && std::env::var_os("NO_COLOR").is_none()
}

fn paint(text: &str, style: &str, colored: bool) -> String {
    if colored {
        format!("{style}{text}{RESET}")
    } else {
        text.to_owned()
    }
}

/// On a terminal, kept for the end of the command; piped, told at once.
pub fn warning(text: impl Into<String>) {
    let text = text.into();
    if terminal() {
        WARNINGS.with(|warnings| warnings.borrow_mut().push(text));
    } else {
        eprint!("{}", render("warning", YELLOW, &text, false));
    }
}

/// A line telling what `bp` decided by itself, as what it inferred.
pub fn note(text: &str) {
    eprintln!("{}", paint(text, DIM, colored()));
}

/// Tells the warnings kept for the end of the command, then its error, if it failed.
pub fn finish(error: Option<&anyhow::Error>) {
    let colored = colored();
    for warning in WARNINGS.with(RefCell::take) {
        eprint!("\n{}", render("warning", YELLOW, &warning, colored));
    }
    if let Some(error) = error {
        let text = format!("{error:#}");
        let gap = if terminal() { "\n" } else { "" };
        eprint!("{gap}{}", render("error", RED, &text, colored));
    }
}

/// `label: ` and the first paragraph of `text`; each next one indented below, a block to copy (whose lines
/// start with spaces) apart, after a blank line.
fn render(label: &str, color: &str, text: &str, colored: bool) -> String {
    let mut paragraphs = text.split("\n\n");
    let first = paragraphs.next().unwrap_or_default();
    let mut out = format!(
        "{}{} {}\n",
        paint(label, &format!("{BOLD}{color}"), colored),
        paint(":", BOLD, colored),
        paint(first, BOLD, colored)
    );
    for paragraph in paragraphs {
        if paragraph.starts_with(' ') {
            out.push('\n');
        }
        for line in paragraph.lines() {
            let _ = writeln!(out, "  {line}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_the_title_then_the_rest_indented_and_a_block_apart() {
        let text = "auth does not read .bayplan/auth.env\n\nLogging in fails.\nAdd to `services:`:\n\n    auth:\n      env_file: x";
        assert_eq!(
            render("warning", YELLOW, text, false),
            "warning: auth does not read .bayplan/auth.env\n  Logging in fails.\n  Add to `services:`:\n\n      auth:\n        env_file: x\n"
        );
        assert_eq!(render("error", RED, "boom", false), "error: boom\n");
        assert_eq!(
            render("error", RED, "boom", true),
            format!("{BOLD}{RED}error{RESET}{BOLD}:{RESET} {BOLD}boom{RESET}\n")
        );
    }
}
