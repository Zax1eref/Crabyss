//! The detailed explanations. Every stage has a short lesson in its topic file
//! and a longer one here, which goes on where the short one stops.

use crate::content::Stage;
use crate::Bi;
use std::collections::BTreeMap;
use std::sync::OnceLock;

const FILES: &[&str] = &[
    include_str!("../../../content/more/01_hello.txt"),
    include_str!("../../../content/more/02_variables.txt"),
    include_str!("../../../content/more/03_types.txt"),
    include_str!("../../../content/more/04_functions.txt"),
    include_str!("../../../content/more/05_flow.txt"),
    include_str!("../../../content/more/06_ownership.txt"),
    include_str!("../../../content/more/07_borrowing.txt"),
    include_str!("../../../content/more/08_structs.txt"),
    include_str!("../../../content/more/09_enums.txt"),
    include_str!("../../../content/more/10_collections.txt"),
    include_str!("../../../content/more/11_modules.txt"),
    include_str!("../../../content/more/12_errors.txt"),
    include_str!("../../../content/more/13_traits.txt"),
    include_str!("../../../content/more/14_lifetimes.txt"),
    include_str!("../../../content/more/15_iterators.txt"),
    include_str!("../../../content/more/16_pointers.txt"),
    include_str!("../../../content/more/17_threads.txt"),
    include_str!("../../../content/more/goal.txt"),
];

/// The detailed part of a stage's lesson.
pub fn of(stage: &Stage) -> Option<&'static Bi> {
    static ALL: OnceLock<BTreeMap<String, Bi>> = OnceLock::new();
    ALL.get_or_init(|| FILES.iter().flat_map(|text| parse(text)).collect()).get(&stage.id)
}

fn parse(text: &str) -> Vec<(String, Bi)> {
    let text = format!("\n{}", text.replace("\r\n", "\n"));
    let read = |entry: &str| {
        let (id, body) = entry.split_once('\n')?;
        let (en, th) = body.split_once("\n@th\n")?;
        // Both languages show the same code, so the Thai text only names it:
        // a line `[1]` stands for the first code block of the English text.
        let code = blocks(en);
        let th = th.trim().lines().map(|line| {
            let number = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')?.parse::<usize>().ok());
            match number.and_then(|n| code.get(n.checked_sub(1)?)) {
                Some(block) => format!("{}\n{}\n```", block.fence, block.code),
                None => line.to_string(),
            }
        });
        Some((id.trim().to_string(), Bi { en: en.trim().to_string(), th: th.collect::<Vec<_>>().join("\n") }))
    };
    text.split("\n#more ").skip(1).filter_map(read).collect()
}

/// A code block of a lesson.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    /// The line that opens it, such as three backticks and `error E0382`.
    pub fence: String,
    pub code: String,
}

pub fn blocks(text: &str) -> Vec<Block> {
    let mut found = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        if line.starts_with("```") {
            let code: Vec<&str> = lines.by_ref().take_while(|l| !l.starts_with("```")).collect();
            found.push(Block {
                fence: line.to_string(),
                code: code.join("\n"),
            });
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thai_text_reuses_the_code() {
        let all = parse("#more a-1\nLook:\n\n```\nlet a = 1;\n```\n@th\nดู:\n\n[1]\n\n#more a-2\nx\n@th\nก\n");
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].1.th, "ดู:\n\n```\nlet a = 1;\n```");
        assert_eq!(all[1].0, "a-2");
    }
}
