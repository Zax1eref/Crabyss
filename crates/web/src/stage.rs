//! One stage: the lesson on the left, the code and the compiler on the right.

use crate::art::{Crab, Mood};
use crate::compiler::Compiler;
use crate::editor::Editor;
use crate::map::{level_name, Pearls};
use crate::state::{self, depth_at, review_href, stage_href, thousands};
use crate::{sound, LangSwitch};
use crabyss_core::content::{self, Goal, Level, Stage, STAGES_PER_LEVEL};
use crabyss_core::judge::{Case, Outcome, Verdict};
use crabyss_core::lexer::highlight;
use crabyss_core::markup::{inline, to_html};
use crabyss_core::{details, errors, goal};
use leptos::prelude::*;
use leptos::task::spawn_local;

#[derive(Clone, PartialEq)]
enum Run {
    Idle,
    Busy,
    /// No compiler could be reached.
    Offline(String),
    /// `first`: this win cleared the stage, it was not cleared before.
    Judged { verdict: Verdict, pearls: u8, first: bool },
}

#[component]
pub fn StageScreen(index: usize, review: bool) -> impl IntoView {
    let game = state::game();
    // The address decides the index, and it only names stages that exist.
    let stage = content::stage_at(index).expect("a stage from the course");

    // Untracked: this screen is not rebuilt when the stage gets cleared.
    if !untrack(|| game.is_open(stage)) {
        return view! {
            <main class="closed">
                <Crab mood=Mood::Puzzled/>
                <p>{move || game.t("This stage is still locked. Clear the ones above it first.", "ด่านนี้ยังล็อกอยู่ ผ่านด่านข้างบนให้ได้ก่อน")}</p>
                <a class="btn btn-main" href="#/">{move || game.t("Back to the map", "กลับไปที่แผนที่")}</a>
            </main>
        }
        .into_any();
    }

    let review = review && !stage.is_part() && untrack(|| game.is_cleared(stage));
    // A review starts from nothing and leaves the first answer as it is.
    let saved = if review { None } else { state::saved_code(stage) };
    let code = RwSignal::new(saved.unwrap_or_else(|| stage.starter.clone()));
    let run = RwSignal::new(Run::Idle);
    let misses = RwSignal::new(0u32);
    // Help opened on this visit. After a win, looking is free and not stored.
    let peek = RwSignal::new(0u8);
    let compiler = StoredValue::new(Compiler::find());
    let alive = StoredValue::new(true);
    on_cleanup(move || alive.set_value(false));

    if !review {
        Effect::new(move |_| code.with(|c| state::save_code(stage, c)));
    }
    // On a phone the answer appears below the screen.
    Effect::new(move |_| {
        if run.with(|r| matches!(r, Run::Judged { .. } | Run::Offline(_))) {
            request_animation_frame(|| {
                if let Ok(Some(answer)) = document().query_selector(".console") {
                    let how = web_sys::ScrollIntoViewOptions::new();
                    how.set_block(web_sys::ScrollLogicalPosition::Start);
                    answer.scroll_into_view_with_scroll_into_view_options(&how);
                }
            });
        }
    });

    let start = Callback::new(move |()| {
        if run.with_untracked(|r| *r == Run::Busy) {
            return;
        }
        run.set(Run::Busy);
        let source = code.get_untracked();
        spawn_local(async move {
            let request = if stage.is_part() { goal::request(stage, &source, state::part_code) } else { stage.request(&source) };
            let answer = compiler.get_value().run(&request).await;
            // The player may have left for another stage in the meantime.
            if alive.try_get_value() != Some(true) {
                return;
            }
            let result = match answer {
                Ok(result) => result,
                Err(why) => return run.set(Run::Offline(why)),
            };
            let verdict = stage.judge(&source, &result);
            let passed = verdict.passed();
            let first = passed && !game.pearls.with_untracked(|p| p.contains_key(&stage.id));
            let pearls = match passed {
                true if review => {
                    game.finish_review(stage, peek.get_untracked() < 2);
                    0
                }
                true => game.clear(stage),
                false => 0,
            };
            if passed && stage.is_part() {
                state::keep_part(stage, &source);
            }
            if !passed {
                misses.update(|m| *m += 1);
            }
            if !game.quiet.get_untracked() {
                if passed {
                    sound::win();
                } else {
                    sound::miss();
                }
            }
            run.set(Run::Judged { verdict, pearls, first });
        });
    });

    let marked = Signal::derive(move || {
        run.with(|r| match r {
            Run::Judged { verdict, .. } => verdict.line,
            _ => None,
        })
    });

    view! {
        <div class="stage">
            <header class="bar">
                <a class="btn" href="#/">{move || game.t("Map", "แผนที่")}</a>
                <Where stage=stage/>
                <LangSwitch/>
            </header>
            <main class="desk">
                <Lesson stage=stage misses=misses peek=peek review=review/>
                <section class="work" aria-label=move || game.t("Your code", "โค้ดของคุณ")>
                    <Editor code=code marked=marked on_run=start/>
                    <div class="tools">
                        <button type="button" class="btn btn-main" aria-busy=move || run.with(|r| *r == Run::Busy).to_string() on:click=move |_| start.run(())>
                            {move || if run.with(|r| *r == Run::Busy) { game.t("Compiling…", "กำลังคอมไพล์…") } else { game.t("Run", "รัน") }}
                        </button>
                        <span class="keys">"Ctrl + Enter"</span>
                        <button type="button" class="btn btn-quiet" on:click=move |_| { code.set(stage.starter.clone()); run.set(Run::Idle); }>
                            {move || game.t("Reset code", "คืนโค้ดเริ่มต้น")}
                        </button>
                    </div>
                    <div class="console" aria-live="polite">
                        {move || match run.get() {
                            Run::Idle => view! { <Waiting compiler=compiler.get_value()/> }.into_any(),
                            Run::Busy => view! { <p class="dim">{game.t("rustc is reading your code.", "rustc กำลังอ่านโค้ดของคุณ")}</p> }.into_any(),
                            Run::Offline(why) => view! {
                                <h3 class="miss">{game.t("The compiler did not answer", "คอมไพเลอร์ไม่ตอบ")}</h3>
                                <p>{game.t("Check your internet connection and run it again. Your code is saved.", "เช็กอินเทอร์เน็ตแล้วลองรันใหม่ โค้ดของคุณถูกบันทึกไว้แล้ว")}</p>
                                <p class="dim">{why}</p>
                            }.into_any(),
                            Run::Judged { verdict, pearls, first } => view! { <Report stage=stage verdict=verdict pearls=pearls first=first review=review/> }.into_any(),
                        }}
                    </div>
                </section>
            </main>
        </div>
    }
    .into_any()
}

/// Which topic and level this is, or which part of the goal.
#[component]
fn Where(stage: &'static Stage) -> impl IntoView {
    let game = state::game();
    let topic = &content::course()[stage.topic];
    if stage.is_part() {
        let total = goal::parts().len();
        return view! {
            <div class="bar-where">
                <a class="bar-topic" href="#/goal">{move || game.t("A million fish", "ปลาหนึ่งล้านตัว")}</a>
                <span>{move || format!("{} {}/{total}", game.t("part", "ชิ้นที่"), stage.number)}</span>
            </div>
        }
        .into_any();
    }
    view! {
        <div class="bar-where">
            <span class="bar-topic">{move || topic.title.get(game.lang.get())}</span>
            <span>{move || level_name(stage.level)}</span>
        </div>
        <Steps stage=stage/>
    }
    .into_any()
}

/// The five stages of this level.
#[component]
fn Steps(stage: &'static Stage) -> impl IntoView {
    let game = state::game();
    let first = stage.index + 1 - stage.number;
    view! {
        <nav class="steps" aria-label=move || game.t("Stages of this level", "ด่านในระดับนี้")>
            {(first..first + STAGES_PER_LEVEL).filter_map(content::stage_at).map(|s| {
                let current = s.index == stage.index;
                move || if game.is_open(s) {
                    view! {
                        <a href=stage_href(s) class:done=game.is_cleared(s) class:current=current aria-current=current.then_some("step") title=s.title.get(game.lang.get())>{s.number}</a>
                    }.into_any()
                } else {
                    view! { <span>{s.number}</span> }.into_any()
                }
            }).collect_view()}
        </nav>
    }
}

#[component]
fn Lesson(stage: &'static Stage, misses: RwSignal<u32>, peek: RwSignal<u8>, review: bool) -> impl IntoView {
    let game = state::game();
    let help = Memo::new(move |_| game.help_used(stage));
    let shown = move || help.get().max(peek.get());
    let cleared = Memo::new(move |_| game.is_cleared(stage));
    let reveal = move |amount: u8| {
        game.use_help(stage, amount);
        peek.set(amount);
    };
    let rules = move || {
        let line = |patterns: &[String], en: &'static str, th: &'static str| {
            (!patterns.is_empty()).then(|| {
                let items = patterns.iter().map(|p| view! { <code inner_html=highlight(p.trim_start_matches('~'))></code> }).collect_view();
                view! { <p class="rule"><span>{game.t(en, th)}</span>{items}</p> }
            })
        };
        view! {
            {line(&stage.need, "Use", "ต้องใช้")}
            {line(&stage.ban, "Do not use", "ห้ามใช้")}
        }
    };
    let explanation = move || view! {
        <Depth/>
        <div class="learn" inner_html=move || {
            let lang = game.lang.get();
            let mut html = to_html(stage.learn.get(lang));
            if let Some(more) = details::of(stage).filter(|_| game.detailed.get()) {
                html += &to_html(more.get(lang));
            }
            html
        }></div>
    };
    view! {
        <article class="lesson">
            <h1>{move || stage.title.get(game.lang.get())}</h1>
            {if review {
                view! {
                    <p class="note">{move || game.t("Review: try it from memory. Open the explanation only if you need it.", "ทบทวน: ลองเขียนจากความจำ เปิดคำอธิบายดูเฉพาะเมื่อจำเป็น")}</p>
                    <details class="again">
                        <summary>{move || game.t("Explanation", "คำอธิบาย")}</summary>
                        {explanation()}
                    </details>
                }.into_any()
            } else {
                explanation().into_any()
            }}
            <section class="task">
                <h2>{move || game.t("Your task", "ภารกิจ")}</h2>
                <div inner_html=move || to_html(stage.task.get(game.lang.get()))></div>
                {rules}
                {move || target(stage)}
            </section>
            {move || (shown() >= 1).then(|| view! {
                <section class="hint">
                    <h2>{game.t("Hint", "คำใบ้")}</h2>
                    <p inner_html=inline(stage.hint.get(game.lang.get()))></p>
                </section>
            })}
            {move || (shown() >= 2).then(|| view! {
                <section class="hint">
                    <h2>{game.t("One solution", "ตัวอย่างเฉลย")}</h2>
                    <pre class="sample"><code inner_html=highlight(stage.solution.trim_end())></code></pre>
                </section>
            })}
            <div class="row">
                {move || (shown() == 0).then(|| view! {
                    <button type="button" class="btn" on:click=move |_| reveal(1)>
                        {if cleared.get() { game.t("Hint", "คำใบ้") } else { game.t("Hint (costs 1 pearl)", "คำใบ้ (เสียไข่มุก 1 เม็ด)") }}
                    </button>
                })}
                {move || (shown() < 2 && (cleared.get() || (shown() == 1 && misses.get() >= 2))).then(|| view! {
                    <button type="button" class="btn" on:click=move |_| reveal(2)>
                        {if cleared.get() { game.t("Compare with our solution", "เทียบกับเฉลย") } else { game.t("Show the solution (leaves 1 pearl)", "ดูเฉลย (เหลือไข่มุก 1 เม็ด)") }}
                    </button>
                })}
            </div>
        </article>
    }
}

/// Switches between the short and the detailed explanation, for all stages.
#[component]
fn Depth() -> impl IntoView {
    let game = state::game();
    let button = move |detailed: bool, en: &'static str, th: &'static str| {
        view! {
            <button type="button" aria-pressed=move || (game.detailed.get() == detailed).to_string() on:click=move |_| game.detailed.set(detailed)>
                {move || game.t(en, th)}
            </button>
        }
    };
    view! {
        <div class="langs depth" role="group" aria-label=move || game.t("Explanation", "คำอธิบาย")>
            {button(false, "Short", "แบบย่อ")}
            {button(true, "Detailed", "แบบละเอียด")}
        </div>
    }
}

/// What the program has to do, spelled out.
fn target(stage: &'static Stage) -> impl IntoView {
    let game = state::game();
    let how = if stage.is_part() {
        game.t(
            "The rest of the program is already there, so this part must fit. check!(a, b) means that a must equal b.",
            "ส่วนอื่นของโปรแกรมมีอยู่แล้ว ชิ้นนี้จึงต้องเข้ากันพอดี check!(a, b) หมายถึง a ต้องเท่ากับ b",
        )
    } else {
        game.t("There is no main here: the game calls your code itself. check!(a, b) means that a must equal b.", "ด่านนี้ไม่มี main เกมจะเรียกโค้ดของคุณเอง check!(a, b) หมายถึง a ต้องเท่ากับ b")
    };
    match &stage.goal {
        Goal::Output(text) => view! {
            <h3>{game.t("Output", "ผลลัพธ์ที่ต้องได้")}</h3>
            <pre class="output">{text.clone()}</pre>
        }
        .into_any(),
        Goal::Checks(checks) => view! {
            <h3>{game.t("Checks", "สิ่งที่เกมจะตรวจ")}</h3>
            <pre class="sample"><code inner_html=highlight(checks)></code></pre>
            <p class="dim">{how}</p>
        }
        .into_any(),
        Goal::UnitTests(n) => view! {
            <p class="dim">{game.t("Tests that must pass:", "จำนวน test ที่ต้องผ่าน:")} " " {*n}</p>
        }
        .into_any(),
    }
}

#[component]
fn Waiting(compiler: Compiler) -> impl IntoView {
    let game = state::game();
    view! {
        <p class="dim">
            {move || match &compiler {
                Compiler::Local(version) => format!("{} {version}", game.t("Checked on this computer by", "ตรวจบนเครื่องนี้ด้วย")),
                Compiler::Playground => game.t(
                    "Run sends your code to play.rust-lang.org, the public Rust Playground, which compiles it.",
                    "เมื่อกดรัน โค้ดจะถูกส่งไปคอมไพล์ที่ play.rust-lang.org ซึ่งเป็น Rust Playground สาธารณะ",
                ).to_string(),
            }}
        </p>
    }
}

#[component]
fn Report(stage: &'static Stage, verdict: Verdict, pearls: u8, first: bool, review: bool) -> impl IntoView {
    let game = state::game();
    let passed = verdict.passed();
    let next = content::stage_at(stage.index + 1);
    // The next stage in line can still be locked, for example after a hard level.
    let next = next.filter(|s| !s.is_part() && untrack(|| game.is_open(s))).or_else(|| untrack(|| game.next_stage()));
    // Winning the easy level opens this topic's part of the final program.
    let part = goal::parts().get(stage.topic).filter(|p| {
        passed && !stage.is_part() && stage.level == Level::Easy && untrack(|| game.is_open(p) && !game.is_cleared(p))
    });
    let level_done = first && !stage.is_part() && untrack(|| game.level_done(stage.topic, stage.level));
    let topic_done = level_done && untrack(|| Level::ALL.iter().all(|l| game.level_done(stage.topic, *l)));
    let depth = (first && !stage.is_part()).then(|| {
        let metres = thousands(untrack(|| depth_at(game.cleared_count())));
        let mut text = match game.lang.get() {
            crabyss_core::Lang::En => format!("You are {metres} m deep."),
            crabyss_core::Lang::Th => format!("คุณดำลงมาลึก {metres} เมตรแล้ว"),
        };
        let days = untrack(|| game.streak());
        if days > 1 {
            text += &match game.lang.get() {
                crabyss_core::Lang::En => format!(" {days} days in a row."),
                crabyss_core::Lang::Th => format!(" ดำติดต่อกัน {days} วัน"),
            };
        }
        view! { <p class="dim">{text}</p> }
    });
    let title = match &verdict.outcome {
        Outcome::Passed if review => game.t("You still know it", "คุณยังจำได้"),
        Outcome::Passed if topic_done => game.t("Topic complete", "จบหัวข้อนี้แล้ว"),
        Outcome::Passed if level_done => game.t("Level complete", "จบระดับนี้แล้ว"),
        Outcome::Passed => game.t("Stage cleared", "ผ่านด่านแล้ว"),
        Outcome::CompileError => game.t("It does not compile yet", "ยังคอมไพล์ไม่ผ่าน"),
        Outcome::Panicked => game.t("It compiled, but stopped with a panic", "คอมไพล์ผ่าน แต่หยุดเพราะ panic"),
        Outcome::Runaway => game.t("It never came to an end", "โปรแกรมทำงานไม่จบ"),
        Outcome::WrongOutput { .. } => game.t("It runs, but prints something else", "รันได้ แต่พิมพ์ไม่ตรง"),
        Outcome::ChecksFailed => game.t("It runs, but some checks fail", "รันได้ แต่ยังตรวจไม่ผ่านบางข้อ"),
        Outcome::UnitTests { .. } => game.t("The tests are not there yet", "test ยังไม่ครบหรือยังไม่ผ่าน"),
        Outcome::Rules { .. } => game.t("Right answer, wrong tool", "คำตอบถูก แต่ยังไม่ได้ใช้วิธีของด่านนี้"),
    };
    let code_list = |items: &[String]| {
        items.iter().map(|p| view! { <code inner_html=highlight(p.trim_start_matches('~'))></code> " " }).collect_view()
    };
    let detail = match &verdict.outcome {
        Outcome::Runaway => view! { <p>{game.t("It ran too long or printed too much, so it was stopped. Look for a loop without a way out.", "โปรแกรมรันนานหรือพิมพ์มากเกินไปจึงถูกหยุด ลองหาลูปที่ไม่มีทางออก")}</p> }.into_any(),
        Outcome::WrongOutput { want, got } => view! {
            <div class="compare">
                <div><h4>{game.t("Expected", "ที่ต้องได้")}</h4><pre class="output">{want.clone()}</pre></div>
                <div><h4>{game.t("Yours", "ของคุณ")}</h4>{marked_lines(want, got)}</div>
            </div>
        }.into_any(),
        Outcome::UnitTests { ran, wanted } => view! { <p>{game.t("Tests that passed:", "test ที่ผ่าน:")} {format!(" {ran}/{wanted}")}</p> }.into_any(),
        Outcome::Rules { missing, banned } => view! {
            {(!missing.is_empty()).then(|| view! { <p>{game.t("This stage wants you to use", "ด่านนี้ต้องใช้")} " " {code_list(missing)}</p> })}
            {(!banned.is_empty()).then(|| view! { <p>{game.t("and to leave out", "และห้ามใช้")} " " {code_list(banned)}</p> })}
        }.into_any(),
        _ => ().into_any(),
    };
    let notes = errors::notes(&verdict.codes, &verdict.messages)
        .into_iter()
        .map(|(code, en, th)| {
            let text = move || inline(match game.lang.get() {
                crabyss_core::Lang::En => en,
                crabyss_core::Lang::Th => th,
            });
            view! { <p class="note">{(!code.is_empty()).then(|| view! { <b>{code}</b> })}<span inner_html=text></span></p> }
        })
        .collect_view();
    let messages = verdict.messages.iter().map(|m| view! { <pre class="rustc">{m.clone()}</pre> }).collect_view();
    let show_printed = !matches!(verdict.outcome, Outcome::WrongOutput { .. }) && !verdict.printed.trim().is_empty();
    let printed = verdict.printed.trim_end().trim_start_matches('\n').to_string();
    let mood = if passed { Mood::Happy } else { Mood::Puzzled };

    view! {
        <div class="verdict" class:won=passed class:big=level_done>
            // Bubbles that rise once. Only decoration.
            {passed.then(|| view! { <span class="bubbles" aria-hidden="true">{(0..9).map(|_| view! { <i></i> }).collect_view()}</span> })}
            <Crab mood=mood/>
            <div>
                <h3>{title}</h3>
                {(pearls > 0).then(|| view! { <Pearls count=pearls/> })}
                {depth}
            </div>
            {passed.then(|| match next {
                _ if review => match untrack(|| game.reviews()).first() {
                    Some(s) => view! { <a class="btn btn-main" href=review_href(s)>{game.t("Next review", "ทบทวนด่านต่อไป")}</a> }.into_any(),
                    None => view! { <a class="btn btn-main" href="#/">{game.t("Done for today", "ครบแล้วสำหรับวันนี้")}</a> }.into_any(),
                },
                _ if stage.is_part() => view! { <a class="btn btn-main" href="#/goal">{game.t("Back to the goal", "กลับไปหน้าเป้าหมาย")}</a> }.into_any(),
                Some(s) => view! { <a class="btn btn-main" href=stage_href(s)>{game.t("Next stage", "ด่านต่อไป")}</a> }.into_any(),
                None => view! { <a class="btn btn-main" href="#/goal">{game.t("To the goal", "ไปที่เป้าหมาย")}</a> }.into_any(),
            })}
        </div>
        {part.map(|p| view! {
            <p class="note">
                {game.t("You know enough for a new part of the goal.", "คุณรู้มากพอสำหรับชิ้นใหม่ของเป้าหมายแล้ว")} " "
                <a href=stage_href(p)>{game.t("Write it:", "ไปเขียนกัน:")} " " {p.title.get(game.lang.get()).to_string()}</a>
            </p>
        })}
        {detail}
        {verdict.in_checks.then(|| view! {
            <p>{game.t("The checks of this stage use something your code does not have yet, or use it in another way. Compare the names and types with the task.", "ส่วนที่เกมใช้ตรวจเรียกสิ่งที่โค้ดของคุณยังไม่มี หรือเรียกคนละแบบ ลองเทียบชื่อและชนิดข้อมูลกับภารกิจ")}</p>
        })}
        {notes}
        {(!verdict.cases.is_empty()).then(|| view! { <Cases cases=verdict.cases.clone()/> })}
        {messages}
        {show_printed.then(|| view! {
            <h4>{game.t("Your program printed", "โปรแกรมของคุณพิมพ์")}</h4>
            <pre class="output">{printed}</pre>
        })}
    }
}

/// The player's output, with the lines that differ marked.
fn marked_lines(want: &str, got: &str) -> impl IntoView {
    let game = state::game();
    if got.is_empty() {
        return view! { <pre class="output dim">{game.t("(nothing)", "(ไม่มีอะไร)")}</pre> }.into_any();
    }
    let want: Vec<&str> = want.lines().collect();
    let lines = got
        .lines()
        .enumerate()
        .map(|(i, line)| {
            let wrong = want.get(i) != Some(&line);
            view! { <span class="line" class:wrong=wrong>{format!("{line}\n")}</span> }
        })
        .collect_view();
    view! { <pre class="output">{lines}</pre> }.into_any()
}

#[component]
fn Cases(cases: Vec<Case>) -> impl IntoView {
    let game = state::game();
    view! {
        <ul class="cases">
            {cases.into_iter().map(|c| view! {
                <li class:ok=c.ok>
                    <span class="mark" role="img" aria-label=if c.ok { game.t("passed", "ผ่าน") } else { game.t("failed", "ไม่ผ่าน") }>{if c.ok { "✓" } else { "✗" }}</span>
                    <code>{c.expr}</code>
                    {if c.ok {
                        view! { <span class="case-got"><code>{c.got}</code></span> }.into_any()
                    } else {
                        view! {
                            <span class="case-got">
                                {game.t("expected", "ต้องได้")} " " <code>{c.want}</code> ", "
                                {game.t("got", "แต่ได้")} " " <code>{c.got}</code>
                            </span>
                        }.into_any()
                    }}
                </li>
            }).collect_view()}
        </ul>
    }
}
