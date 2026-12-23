//! The goal of the course: a program that moves a million fish. Every topic
//! adds one part, and `content/goal_main.rs` joins the parts.

use crate::content::{course, parse_stage, Goal, Level, Stage, STAGES_PER_TOPIC};
use crate::judge::{RunRequest, RunResult, HARNESS_HEAD};
use std::sync::OnceLock;

const PARTS: &str = include_str!("../../../content/goal.txt");
const JOINT: &str = include_str!("../../../content/goal_main.rs");

/// One picture lasts this long at 60 pictures a second.
pub const ONE_FRAME: f64 = 1000.0 / 60.0;
/// Size of the pictures in the film.
pub const COLUMNS: usize = 160;
pub const ROWS: usize = 90;

/// One part for each topic, in the same order.
pub fn parts() -> &'static [Stage] {
    static PARTS_READ: OnceLock<Vec<Stage>> = OnceLock::new();
    PARTS_READ.get_or_init(|| {
        let text = PARTS.replace("\r\n", "\n");
        let first = course().len() * STAGES_PER_TOPIC;
        let parts: Vec<Stage> = text
            .split("\n#stage ")
            .skip(1)
            .enumerate()
            .map(|(i, text)| {
                let part = parse_stage(i, "", 0, text).unwrap_or_else(|e| panic!("goal part {}: {e}", i + 1));
                Stage {
                    id: format!("goal-{}", course()[i].key),
                    level: Level::Easy,
                    number: i + 1,
                    index: first + i,
                    ..part
                }
            })
            .collect();
        assert_eq!(parts.len(), course().len(), "every topic needs a part");
        parts
    })
}

impl Stage {
    /// Is this a part of the final program, and not a stage of a topic?
    pub fn is_part(&self) -> bool {
        self.index >= course().len() * STAGES_PER_TOPIC
    }
}

/// The joint without and with its `main`.
fn joint() -> (&'static str, &'static str) {
    let at = JOINT.find("// ---- main ----").expect("goal_main.rs marks its main");
    JOINT.split_at(at)
}

/// Tries out one part. The rest of the program is there too, so a part that
/// passes is sure to fit. `code_of` gives the code of the other parts.
pub fn request(part: &Stage, code: &str, code_of: impl Fn(&Stage) -> String) -> RunRequest {
    let mut all = format!("{code}\n");
    for other in parts().iter().filter(|p| p.id != part.id) {
        all.push_str(&code_of(other));
        all.push('\n');
    }
    all.push_str(joint().0);
    all.push_str(HARNESS_HEAD);
    match &part.goal {
        Goal::Checks(checks) => all.push_str(&format!("{checks}\nprintln!(\"\\u{{1}}end\");\n}}\n")),
        _ => all.push_str(&format!("{}\n}}\n", part.main)),
    }
    RunRequest {
        code: all,
        tests: false,
        release: false,
    }
}

/// The finished program, ready to take home.
pub fn program(code_of: impl Fn(&Stage) -> String) -> String {
    let mut all = String::new();
    for part in parts() {
        all.push_str(code_of(part).trim_end());
        all.push_str("\n\n");
    }
    let (joint, main) = joint();
    all + joint + main
}

/// What the finished program reported about itself.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Voyage {
    pub title: String,
    pub fish: usize,
    pub bytes: usize,
    pub threads: usize,
    /// Milliseconds for one step.
    pub one_thread: f64,
    pub all_threads: f64,
    /// Fish found in the last picture.
    pub counted: usize,
    /// Light of every cell, 0 to 63, picture after picture.
    pub film: Vec<Vec<u8>>,
}

/// Reads the report. `None` when the program did not get to its end.
pub fn read_voyage(run: &RunResult) -> Option<Voyage> {
    let text = run.stdout.replace("\r\n", "\n");
    let (head, film) = text.split_once("\nfilm:\n")?;
    let field = |name: &str| head.lines().find_map(|l| l.strip_prefix(name)?.strip_prefix(": "));
    let millis = |name: &str| field(name)?.strip_suffix(" ms")?.parse().ok();
    let film: Vec<Vec<u8>> = film
        .strip_suffix("end\n")?
        .lines()
        .filter(|l| l.len() == COLUMNS * ROWS)
        .map(|l| l.bytes().map(|b| b.saturating_sub(b'0').min(63)).collect())
        .collect();
    if !run.success || film.is_empty() {
        return None;
    }
    Some(Voyage {
        title: field("title")?.chars().take(80).collect(),
        fish: field("fish")?.parse().ok()?,
        bytes: field("bytes")?.parse().ok()?,
        threads: field("threads")?.parse().ok()?,
        one_thread: millis("one thread")?,
        all_threads: millis("all threads")?,
        counted: field("counted")?.parse().ok()?,
        film,
    })
}
