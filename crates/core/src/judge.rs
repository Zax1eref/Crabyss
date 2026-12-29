//! Builds the program that gets compiled, and decides from what it printed
//! whether the stage is cleared.

use crate::content::{Goal, Stage};
use crate::lexer::contains_code;
use serde::{Deserialize, Serialize};

/// What a compiler backend needs. Both the local server and the Rust
/// Playground can serve this.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RunRequest {
    pub code: String,
    #[serde(default)]
    pub tests: bool,
    /// Optimised, and allowed to run longer and print more. Only the final
    /// program asks for this.
    #[serde(default)]
    pub release: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RunResult {
    #[serde(default)]
    pub success: bool,
    #[serde(default)]
    pub stdout: String,
    #[serde(default)]
    pub stderr: String,
    /// Set when the program never finished: it ran too long or printed too much.
    #[serde(default)]
    pub error: Option<String>,
}

/// One line of the check list a player sees after a run.
#[derive(Clone, Debug, PartialEq)]
pub struct Case {
    pub expr: String,
    pub want: String,
    pub got: String,
    pub ok: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    Passed,
    /// rustc refused the code.
    CompileError,
    /// The program started but panicked.
    Panicked,
    /// Ran too long or printed too much.
    Runaway,
    WrongOutput { want: String, got: String },
    ChecksFailed,
    /// Too few unit tests, or some failed.
    UnitTests { ran: usize, wanted: usize },
    /// Right answer, but not with the tool this stage teaches.
    Rules { missing: Vec<String>, banned: Vec<String> },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Verdict {
    pub outcome: Outcome,
    pub cases: Vec<Case>,
    /// What the player's program printed, without our own markers.
    pub printed: String,
    /// Compiler errors or the panic message.
    pub messages: Vec<String>,
    /// Codes such as `E0382` found in the messages.
    pub codes: Vec<String>,
    /// Line in the player's code of the first message, if it points there.
    pub line: Option<usize>,
    /// The compiler stumbled in the checks added by the game, which usually
    /// means that they use something the player has not written yet.
    pub in_checks: bool,
}

impl Verdict {
    pub fn passed(&self) -> bool {
        self.outcome == Outcome::Passed
    }
}

// Unprintable, so a player's own output cannot be mistaken for it.
const MARK: char = '\u{1}';

pub(crate) const HARNESS_HEAD: &str = r##"

// ---- added by the game: it checks your code ----
macro_rules! check {
    ($e:expr, $want:expr $(,)?) => { check!($e, $want, stringify!($e)) };
    ($e:expr, $want:expr, $label:expr $(,)?) => {{
        match (&$e, &$want) {
            (got, want) => {
                let ok = *got == *want;
                println!("\u{1}{}\u{2}{}\u{2}{:?}\u{2}{:?}", ok, $label.replace('\n', " "), want, got);
            }
        }
    }};
}
#[allow(unused)]
fn main() {
"##;

impl Stage {
    /// The whole program for this player's code. The player's part comes
    /// first, so line numbers in compiler messages match the editor.
    pub fn request(&self, code: &str) -> RunRequest {
        match &self.goal {
            Goal::Output(_) => RunRequest {
                code: code.to_string(),
                tests: false,
                release: false,
            },
            Goal::UnitTests(_) => RunRequest {
                code: format!("{code}\n#[allow(unused)]\nfn main() {{}}\n"),
                tests: true,
                release: false,
            },
            Goal::Checks(checks) => RunRequest {
                code: format!("{code}{HARNESS_HEAD}{checks}\nprintln!(\"\\u{{1}}end\");\n}}\n"),
                tests: false,
                release: false,
            },
        }
    }

    pub fn judge(&self, code: &str, run: &RunResult) -> Verdict {
        let (cases, printed, finished) = split_output(&run.stdout);
        let mut verdict = Verdict {
            outcome: Outcome::Passed,
            cases,
            printed,
            messages: Vec::new(),
            codes: Vec::new(),
            line: None,
            in_checks: false,
        };
        if run.error.is_some() {
            verdict.outcome = Outcome::Runaway;
            return verdict;
        }
        let ran_tests = run.stdout.contains("test result:");
        let panicked = run.stderr.contains("panicked at");
        if !run.success && !ran_tests {
            verdict.messages = if panicked { panic_message(&run.stderr) } else { compile_errors(&run.stderr) };
            let player_lines = code.lines().count();
            keep_one_of_each(&mut verdict.messages, player_lines);
            if self.is_part() && !panicked {
                blame_the_player(&mut verdict.messages, player_lines);
            }
            verdict.codes = error_codes(&verdict.messages);
            // Without a code it is a syntax error, such as a missing brace, that
            // rustc only noticed at the end of the file.
            verdict.in_checks = !panicked
                && verdict.messages.iter().all(|m| m.starts_with("error[") && first_line(m) > Some(player_lines));
            verdict.line = verdict.messages.iter().find_map(|m| first_line(m)).filter(|l| *l <= player_lines);
            verdict.outcome = if panicked { Outcome::Panicked } else { Outcome::CompileError };
            return verdict;
        }
        let correct = match &self.goal {
            Goal::Output(want) => {
                let got = normalise(&verdict.printed);
                let want = normalise(want);
                (got != want).then_some(Outcome::WrongOutput { want, got })
            }
            Goal::Checks(_) => {
                let all_ok = finished && !verdict.cases.is_empty() && verdict.cases.iter().all(|c| c.ok);
                (!all_ok).then_some(Outcome::ChecksFailed)
            }
            Goal::UnitTests(wanted) => {
                let ran = run.stdout.lines().filter(|l| l.starts_with("test ") && l.contains(" ... ok")).count();
                let ok = run.success && ran >= *wanted;
                (!ok).then_some(Outcome::UnitTests { ran, wanted: *wanted })
            }
        };
        if let Some(wrong) = correct {
            verdict.outcome = wrong;
            return verdict;
        }
        let missing: Vec<String> = self.need.iter().filter(|p| !contains_code(code, p)).cloned().collect();
        let banned: Vec<String> = self.ban.iter().filter(|p| contains_code(code, p)).cloned().collect();
        if !missing.is_empty() || !banned.is_empty() {
            verdict.outcome = Outcome::Rules { missing, banned };
        }
        verdict
    }
}

/// Trailing spaces and blank lines at the end never matter.
fn normalise(s: &str) -> String {
    let lines: Vec<&str> = s.lines().map(str::trim_end).collect();
    lines.join("\n").trim_end().to_string()
}

fn split_output(stdout: &str) -> (Vec<Case>, String, bool) {
    let mut cases = Vec::new();
    let mut printed = String::new();
    let mut finished = false;
    let stdout = stdout.replace("\r\n", "\n");
    for line in stdout.split_inclusive('\n') {
        let Some((before, mark)) = line.split_once(MARK) else {
            printed.push_str(line);
            continue;
        };
        printed.push_str(before);
        let mark = mark.trim_end_matches('\n');
        if mark == "end" {
            finished = true;
            continue;
        }
        let mut f = mark.split('\u{2}');
        if let (Some(ok), Some(expr), Some(want), Some(got)) = (f.next(), f.next(), f.next(), f.next()) {
            cases.push(Case {
                expr: expr.to_string(),
                want: want.to_string(),
                got: got.to_string(),
                ok: ok == "true",
            });
        }
    }
    (cases, printed, finished)
}

fn panic_message(stderr: &str) -> Vec<String> {
    let lines: Vec<&str> = stderr
        .lines()
        .skip_while(|l| !l.contains("panicked at"))
        .filter(|l| !l.starts_with("note: run with `RUST_BACKTRACE"))
        .take_while(|l| !l.starts_with("error:"))
        .collect();
    vec![lines.join("\n").trim_end().to_string()]
}

/// Only the errors, without warnings and cargo's own chatter.
fn compile_errors(stderr: &str) -> Vec<String> {
    let mut blocks: Vec<String> = Vec::new();
    for line in stderr.lines() {
        let trimmed = line.trim_start();
        let noise = ["Compiling ", "Finished ", "Running "].iter().any(|p| trimmed.starts_with(p));
        if noise {
            continue;
        }
        let starts = ["error", "warning"].iter().any(|p| line.starts_with(p))
            || ["For more information", "Some errors have"].iter().any(|p| line.starts_with(p));
        if starts || blocks.is_empty() {
            blocks.push(String::new());
        }
        if let Some(block) = blocks.last_mut() {
            block.push_str(line);
            block.push('\n');
        }
    }
    let errors: Vec<String> = blocks
        .into_iter()
        .filter(|b| b.starts_with("error"))
        .filter(|b| !b.starts_with("error: aborting due to") && !b.starts_with("error: could not compile"))
        .map(|b| without_library_notes(&b))
        .collect();
    if errors.is_empty() {
        vec![stderr.trim().to_string()]
    } else {
        errors
    }
}

/// Leaves out the places in Rust's own library that a message points to. A
/// beginner cannot do anything with that code.
fn without_library_notes(error: &str) -> String {
    let mut kept: Vec<&str> = Vec::new();
    // Where the current note starts, and whether we are in library code.
    let (mut note, mut foreign) = (None, false);
    for line in error.lines() {
        let place = line.trim_start();
        if line.starts_with("note:") || line.starts_with("help:") {
            note = line.starts_with("note:").then_some(kept.len());
            foreign = false;
        } else if place.starts_with("-->") || place.starts_with(":::") {
            foreign = !line.contains("main.rs:");
            if let Some(start) = note.filter(|_| foreign && place.starts_with("-->")) {
                kept.truncate(start);
            }
        }
        if !foreign {
            kept.push(line);
        }
    }
    kept.join("\n").trim_end().to_string()
}

/// Every check that calls a missing function repeats the same error.
fn keep_one_of_each(messages: &mut Vec<String>, player_lines: usize) {
    let mut seen: Vec<String> = Vec::new();
    messages.retain(|m| {
        if first_line(m) <= Some(player_lines) {
            return true;
        }
        let headline = m.lines().next().unwrap_or_default().to_string();
        let new = !seen.contains(&headline);
        seen.push(headline);
        new
    });
}

/// One mistake in a part can break many places in the rest of the program. Show
/// what is wrong in the player's own lines, or else only the first knock-on.
fn blame_the_player(messages: &mut Vec<String>, player_lines: usize) {
    if messages.iter().any(|m| first_line(m).is_some_and(|l| l <= player_lines)) {
        messages.retain(|m| first_line(m).is_some_and(|l| l <= player_lines));
    } else {
        messages.truncate(1);
    }
}

fn error_codes(messages: &[String]) -> Vec<String> {
    let mut codes = Vec::new();
    for m in messages {
        if let Some(code) = m.strip_prefix("error[").and_then(|r| r.split(']').next()) {
            if !codes.iter().any(|c| c == code) {
                codes.push(code.to_string());
            }
        }
    }
    codes
}

/// `--> src/main.rs:12:5` or `panicked at src/main.rs:12:5:` gives 12.
fn first_line(message: &str) -> Option<usize> {
    message.split("main.rs:").nth(1)?.split(':').next()?.trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_errors() {
        let stderr = "   Compiling playground v0.0.1 (/playground)\nwarning: unused\n --> src/main.rs:9:1\n\nerror[E0384]: cannot assign twice\n --> src/main.rs:3:5\n  |\nhelp: make it mutable\n\nFor more information about this error\nerror: could not compile `playground`\n";
        let errors = compile_errors(stderr);
        assert_eq!(errors.len(), 1);
        assert_eq!(error_codes(&errors), ["E0384"]);
        assert_eq!(first_line(&errors[0]), Some(3));
    }

    #[test]
    fn notes_about_the_library_are_left_out() {
        let error = "error: cannot find macro `printn`\n --> src/main.rs:3:5\n  |\nnote: similar macro defined here\n --> /lib/rustlib/src/macros.rs:86:1\n  |\nhelp: did you mean\n  |\n3 + print!";
        assert_eq!(without_library_notes(error), "error: cannot find macro `printn`\n --> src/main.rs:3:5\n  |\nhelp: did you mean\n  |\n3 + print!");
        let own = "error[E0382]: moved\n --> src/main.rs:3:5\nnote: moved here\n --> src/main.rs:9:1";
        assert_eq!(without_library_notes(own), own);
        let inline = "error: x\n --> main.rs:2:5\n  |\n ::: C:\\lib\\macros.rs:86:1\n86 | macro\nhelp: y";
        assert_eq!(without_library_notes(inline), "error: x\n --> main.rs:2:5\n  |\nhelp: y");
    }

    #[test]
    fn repeated_errors_in_the_checks_show_once() {
        let error = |line| format!("error[E0425]: cannot find function `f`\n --> src/main.rs:{line}:5");
        let mut messages = vec![error(2), error(3), error(18), error(19)];
        keep_one_of_each(&mut messages, 5);
        assert_eq!(messages, [error(2), error(3), error(18)]);
    }

    #[test]
    fn separates_our_markers_from_player_output() {
        let (cases, printed, end) = split_output("hi\nno newline\u{1}true\u{2}f(1)\u{2}2\u{2}2\n\u{1}end\n");
        assert_eq!(printed, "hi\nno newline");
        assert_eq!(cases.len(), 1);
        assert!(cases[0].ok && end);
    }
}
