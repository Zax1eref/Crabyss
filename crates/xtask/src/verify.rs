//! Proves the course: every solution clears its stage, and no starter does.

use crabyss_core::content::{all_stages, Stage};
use crabyss_core::{details, goal};
use crabyss_core::judge::{Outcome, RunRequest, Verdict};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;

fn judge(stage: &Stage, code: &str) -> Verdict {
    let request = if stage.is_part() { goal::request(stage, code, |p| p.solution.clone()) } else { stage.request(code) };
    let result = crabyss_runner::run(&request).expect("could not start rustc");
    stage.judge(code, &result)
}

fn check(stage: &Stage) -> Vec<String> {
    let mut problems = Vec::new();
    let solved = judge(stage, &stage.solution);
    if !solved.passed() {
        problems.push(format!("solution fails: {:?}\n{:#?}\n{}", solved.outcome, solved.cases, solved.messages.join("\n")));
    }
    let start = judge(stage, &stage.starter);
    if start.passed() {
        problems.push("starter already passes".into());
    }
    if matches!(start.outcome, Outcome::Rules { .. }) {
        // Fine for "do the same thing another way" stages, so only worth a look.
        println!("note: {}: the starter fails only on a rule", stage.id);
    }
    match details::of(stage) {
        None => problems.push("no detailed explanation in content/more".into()),
        Some(more) => {
            if details::blocks(&more.en) != details::blocks(&more.th) {
                problems.push("the Thai text does not show the same code blocks as the English one".into());
            }
            problems.extend(details::blocks(&more.en).iter().filter_map(try_example));
        }
    }
    problems
}

/// Compiles an example. The fence says what should happen: nothing means that
/// it runs, `error E0382` and `panic` mean that it fails in that way, and `text`
/// is not code. Comments such as `// prints 5` are compared with the output.
fn try_example(block: &details::Block) -> Option<String> {
    let kind = block.fence.trim_start_matches('`').trim();
    if kind == "text" {
        return None;
    }
    let code = if block.code.contains("fn main()") || block.code.contains("#[test]") { block.code.clone() } else { format!("fn main() {{\n{}\n}}\n", block.code) };
    let tests = block.code.contains("#[test]");
    let run = crabyss_runner::run(&RunRequest { code, tests, release: false }).expect("could not start rustc");
    let promised: Vec<&str> = block.code.lines().filter_map(|l| l.split_once("// prints ")).map(|(_, p)| p.trim()).collect();
    let printed: Vec<&str> = run.stdout.lines().map(str::trim).collect();
    let fine = match kind.split_once(' ') {
        Some(("error", code)) => !run.success && run.stderr.contains(&format!("error[{code}]")),
        _ if kind == "error" => !run.success && !run.stderr.contains("panicked"),
        _ if kind == "panic" => run.stderr.contains("panicked"),
        _ => run.success && kind.is_empty() && (promised.is_empty() || promised == printed),
    };
    (!fine).then(|| format!("example ({kind}) does not do what it says:\n{}\nstdout: {}\nstderr: {}", block.code, run.stdout, run.stderr))
}

/// Runs the whole final program, made of our own parts.
fn voyage() -> Result<String, String> {
    let request = RunRequest {
        code: goal::program(|p| p.solution.clone()),
        tests: false,
        release: true,
    };
    let result = crabyss_runner::run(&request).expect("could not start rustc");
    let v = goal::read_voyage(&result).ok_or_else(|| format!("{:?}\n{}", result.error, result.stderr))?;
    if v.counted != v.fish || v.film.len() < 30 {
        return Err(format!("{} fish, {} counted, {} pictures", v.fish, v.counted, v.film.len()));
    }
    Ok(format!("{}: {} fish, {} ms a step on one thread, {} ms on {}", v.title, v.fish, v.one_thread, v.all_threads, v.threads))
}

pub fn run(filter: Option<&str>) -> bool {
    let stages: Vec<&Stage> = all_stages().chain(goal::parts()).filter(|s| filter.is_none_or(|f| s.id.starts_with(f))).collect();
    let next = AtomicUsize::new(0);
    let failed = Mutex::new(Vec::new());
    let workers = thread::available_parallelism().map_or(4, |n| n.get());
    thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| {
                while let Some(stage) = stages.get(next.fetch_add(1, Ordering::Relaxed)) {
                    for p in check(stage) {
                        failed.lock().unwrap().push((stage.index, format!("{}: {p}", stage.id)));
                    }
                }
            });
        }
    });
    let mut failed = failed.into_inner().unwrap();
    if filter.is_none_or(|f| "goal".starts_with(f)) {
        match voyage() {
            Ok(text) => println!("{text}"),
            Err(why) => failed.push((usize::MAX, format!("the final program: {why}"))),
        }
    }
    failed.sort();
    for (_, text) in &failed {
        println!("✗ {text}\n");
    }
    println!("{} stages checked, {} problems", stages.len(), failed.len());
    failed.is_empty()
}
