//! The course. Each topic is a text file in `content/`, built into the game.
//! `content/README.md` explains the format.

use crate::{goal, Bi};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Level {
    Easy,
    Medium,
    Hard,
}

impl Level {
    pub const ALL: [Level; 3] = [Level::Easy, Level::Medium, Level::Hard];

    pub fn key(self) -> &'static str {
        match self {
            Level::Easy => "easy",
            Level::Medium => "medium",
            Level::Hard => "hard",
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }
}

/// How a stage decides that the code is right.
#[derive(Clone, Debug, PartialEq)]
pub enum Goal {
    /// The program must print exactly this.
    Output(String),
    /// These `check!(expression, expected);` lines must all hold.
    Checks(String),
    /// The player writes unit tests: at least this many must run and pass.
    UnitTests(usize),
}

#[derive(Clone, Debug)]
pub struct Stage {
    /// Stable id such as `ownership-easy-3`. Saved progress uses it.
    pub id: String,
    pub topic: usize,
    pub level: Level,
    /// 1 to 5 inside its level.
    pub number: usize,
    /// Position in the whole course, from 0.
    pub index: usize,
    pub title: Bi,
    pub learn: Bi,
    pub task: Bi,
    pub hint: Bi,
    pub starter: String,
    pub solution: String,
    pub goal: Goal,
    pub need: Vec<String>,
    pub ban: Vec<String>,
    /// For a part of the final program: what `main` does when it is tried out.
    pub main: String,
}

#[derive(Clone, Debug)]
pub struct Topic {
    pub key: String,
    pub title: Bi,
    pub blurb: Bi,
    pub book: String,
    pub link: String,
    pub stages: Vec<Stage>,
}

pub const STAGES_PER_LEVEL: usize = 5;
pub const STAGES_PER_TOPIC: usize = STAGES_PER_LEVEL * 3;

const FILES: &[&str] = &[
    include_str!("../../../content/01_hello.txt"),
    include_str!("../../../content/02_variables.txt"),
    include_str!("../../../content/03_types.txt"),
    include_str!("../../../content/04_functions.txt"),
    include_str!("../../../content/05_flow.txt"),
    include_str!("../../../content/06_ownership.txt"),
    include_str!("../../../content/07_borrowing.txt"),
    include_str!("../../../content/08_structs.txt"),
    include_str!("../../../content/09_enums.txt"),
    include_str!("../../../content/10_collections.txt"),
    include_str!("../../../content/11_modules.txt"),
    include_str!("../../../content/12_errors.txt"),
    include_str!("../../../content/13_traits.txt"),
    include_str!("../../../content/14_lifetimes.txt"),
    include_str!("../../../content/15_iterators.txt"),
    include_str!("../../../content/16_pointers.txt"),
    include_str!("../../../content/17_threads.txt"),
];

/// Every topic, in playing order.
pub fn course() -> &'static [Topic] {
    static COURSE: OnceLock<Vec<Topic>> = OnceLock::new();
    COURSE.get_or_init(|| {
        FILES
            .iter()
            .enumerate()
            .map(|(i, text)| parse_topic(i, text).unwrap_or_else(|e| panic!("content file {}: {e}", i + 1)))
            .collect()
    })
}

pub fn all_stages() -> impl Iterator<Item = &'static Stage> {
    course().iter().flat_map(|t| &t.stages)
}

/// Also finds the parts of the final program.
pub fn stage_by_id(id: &str) -> Option<&'static Stage> {
    all_stages().chain(goal::parts()).find(|s| s.id == id)
}

/// The parts of the final program come after the last stage of the course.
pub fn stage_at(index: usize) -> Option<&'static Stage> {
    if let Some(part) = index.checked_sub(course().len() * STAGES_PER_TOPIC) {
        return goal::parts().get(part);
    }
    course().get(index / STAGES_PER_TOPIC)?.stages.get(index % STAGES_PER_TOPIC)
}

fn bi(s: &str) -> Bi {
    let (en, th) = s.split_once(" | ").unwrap_or((s, s));
    Bi {
        en: en.trim().into(),
        th: th.trim().into(),
    }
}

/// Reads one topic file.
pub fn parse_topic(topic_index: usize, text: &str) -> Result<Topic, String> {
    let text = text.replace("\r\n", "\n");
    let mut parts = text.split("\n#stage ");
    let head = parts.next().unwrap_or_default();
    let field = |name: &str| {
        head.lines()
            .find_map(|l| l.strip_prefix(name)?.strip_prefix(": "))
            .map(str::to_string)
            .ok_or(format!("missing `{name}:`"))
    };
    let key = field("key")?;
    let mut stages = Vec::new();
    for part in parts {
        let index_in_topic = stages.len();
        let stage = parse_stage(topic_index, &key, index_in_topic, part)
            .map_err(|e| format!("stage {}: {e}", index_in_topic + 1))?;
        stages.push(stage);
    }
    if stages.len() != STAGES_PER_TOPIC {
        return Err(format!("{key} has {} stages, not {STAGES_PER_TOPIC}", stages.len()));
    }
    Ok(Topic {
        title: bi(&field("title")?),
        blurb: bi(&field("blurb")?),
        book: field("book")?,
        link: field("link")?,
        key,
        stages,
    })
}

pub(crate) fn parse_stage(topic: usize, topic_key: &str, i: usize, text: &str) -> Result<Stage, String> {
    let (title, body) = text.split_once('\n').ok_or("empty stage")?;
    let mut sections: Vec<(&str, String)> = Vec::new();
    for line in body.lines() {
        if let Some(name) = line.strip_prefix('@') {
            sections.push((name.trim(), String::new()));
        } else if let Some((_, text)) = sections.last_mut() {
            text.push_str(line);
            text.push('\n');
        } else if !line.trim().is_empty() {
            return Err(format!("text before the first section: {line}"));
        }
    }
    let known = ["learn", "learn.th", "task", "task.th", "code", "solution", "hint", "hint.th", "output", "checks", "main"];
    for (name, _) in &sections {
        let inline = ["need ", "ban ", "unit "].iter().any(|p| name.starts_with(p));
        if !inline && !known.contains(name) {
            return Err(format!("unknown section @{name}"));
        }
    }
    let opt = |name: &str| sections.iter().find(|(n, _)| *n == name).map(|(_, t)| t.trim_end().to_string());
    let get = |name: &str| opt(name).filter(|t| !t.is_empty()).ok_or(format!("missing @{name}"));
    let both = |name: &str| -> Result<Bi, String> {
        Ok(Bi {
            en: get(name)?,
            th: get(&format!("{name}.th"))?,
        })
    };
    let list = |name: &str| -> Vec<String> {
        sections
            .iter()
            .filter_map(|(n, _)| n.strip_prefix(name)?.strip_prefix(' '))
            .flat_map(|v| v.split(" ;; "))
            .map(|v| v.trim().to_string())
            .collect()
    };
    let goal = if let Some(out) = opt("output") {
        Goal::Output(out)
    } else if let Some(checks) = opt("checks") {
        Goal::Checks(checks)
    } else if let Some(n) = list("unit").first() {
        Goal::UnitTests(n.parse().map_err(|_| "bad @unit count")?)
    } else {
        return Err("needs @output, @checks or @unit".into());
    };
    let level = Level::ALL[(i / STAGES_PER_LEVEL).min(2)];
    let number = i % STAGES_PER_LEVEL + 1;
    Ok(Stage {
        id: format!("{topic_key}-{}-{number}", level.key()),
        topic,
        level,
        number,
        index: topic * STAGES_PER_TOPIC + i,
        title: bi(title),
        learn: both("learn")?,
        task: both("task")?,
        hint: both("hint")?,
        starter: get("code")? + "\n",
        solution: get("solution")? + "\n",
        goal,
        need: list("need"),
        ban: list("ban"),
        main: opt("main").unwrap_or_default(),
    })
}
