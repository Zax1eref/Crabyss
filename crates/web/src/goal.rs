//! The goal of the whole course: a living sea to look at, the parts still to
//! write, and the launch of the player's own finished program.

use crate::compiler::Compiler;
use crate::state::{self, stage_href, thousands};
use crate::{sound, LangSwitch};
use crabyss_core::content::Stage;
use crabyss_core::goal::{self, Voyage, COLUMNS, ONE_FRAME, ROWS};
use crabyss_core::judge::RunRequest;
use crabyss_core::lexer::highlight;
use crabyss_core::Lang;
use crabyss_swarm::{colour, Sea, ACROSS, DOWN, HEIGHT, WIDTH};
use leptos::html::Canvas;
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::{prelude::Closure, Clamped, JsCast};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData, PointerEvent};

#[component]
pub fn GoalScreen() -> impl IntoView {
    let game = state::game();
    let total = goal::parts().len();
    view! {
        <div class="goal">
            <header class="bar">
                <a class="btn" href="#/">{move || game.t("Map", "แผนที่")}</a>
                <div class="bar-where"><span class="bar-topic">{move || game.t("The goal", "เป้าหมาย")}</span></div>
                <LangSwitch/>
            </header>
            <main>
                <section class="goal-head">
                    <h1>{move || game.t("A million fish", "ปลาหนึ่งล้านตัว")}</h1>
                    <p class="lead">
                        {move || game.t(
                            "This is what you are learning Rust for. By the end of the course you have written a program that moves a million fish, each with a will of its own, in less time than your screen needs for one picture.",
                            "นี่คือเหตุผลที่คุณเรียน Rust เมื่อจบเกม คุณจะเขียนโปรแกรมที่ขยับปลาหนึ่งล้านตัว แต่ละตัวตัดสินใจเอง ในเวลาที่สั้นกว่าที่จอใช้แสดงภาพหนึ่งภาพ",
                        )}
                    </p>
                </section>
                <Living/>
                <section class="goal-body">
                    <h2>{move || format!("{} {}/{total}", game.t("Your parts:", "ชิ้นส่วนของคุณ:"), game.parts_done())}</h2>
                    <p>
                        {move || game.t(
                            "Every topic adds one part. It opens when you finish the easy level of the topic, and it uses what you just learned.",
                            "ทุกหัวข้อเพิ่มหนึ่งชิ้น ชิ้นนั้นจะเปิดเมื่อคุณผ่านระดับง่ายของหัวข้อ และใช้สิ่งที่เพิ่งเรียนมา",
                        )}
                    </p>
                    <ol class="parts">
                        {goal::parts().iter().map(|p| view! { <Part part=p/> }).collect_view()}
                    </ol>
                    <Launch/>
                </section>
            </main>
        </div>
    }
}

#[component]
fn Part(part: &'static Stage) -> impl IntoView {
    let game = state::game();
    let topic = &crabyss_core::content::course()[part.topic];
    view! {
        <li class:done=move || game.is_cleared(part)>
            {move || {
                let title = part.title.get(game.lang.get()).to_string();
                if game.is_open(part) {
                    view! { <a href=stage_href(part)>{title}</a> }.into_any()
                } else {
                    view! { <span>{title}</span> }.into_any()
                }
            }}
            <small>
                {move || {
                    let topic = topic.title.get(game.lang.get());
                    if game.is_cleared(part) {
                        format!("{topic} · {}", game.t("written", "เขียนแล้ว"))
                    } else if game.is_open(part) {
                        format!("{topic} · {}", game.t("ready to write", "พร้อมให้เขียน"))
                    } else {
                        format!("{topic} · {}", game.t("easy level first", "ผ่านระดับง่ายก่อน"))
                    }
                }}
            </small>
        </li>
    }
}

// ---- the living sea ----

fn now() -> f64 {
    window().performance().map_or(0.0, |p| p.now())
}

fn brush(canvas: &HtmlCanvasElement) -> Option<CanvasRenderingContext2d> {
    canvas.get_context("2d").ok()??.dyn_into().ok()
}

fn show(brush: &CanvasRenderingContext2d, pixels: &[u8], across: usize) {
    if let Ok(image) = ImageData::new_with_u8_clamped_array(Clamped(pixels), across as u32) {
        // Only fails when the canvas is gone.
        let _ = brush.put_image_data(&image, 0.0, 0.0);
    }
}

/// Calls `draw` for every picture of the screen, until this part of the page
/// goes away.
fn every_picture(mut draw: impl FnMut() + 'static) {
    type Again = Rc<RefCell<Option<Closure<dyn FnMut()>>>>;
    let alive = Rc::new(std::cell::Cell::new(true));
    let again: Again = Rc::default();
    let ask = |again: &Again| {
        if let Some(f) = again.borrow().as_ref() {
            let _ = window().request_animation_frame(f.as_ref().unchecked_ref());
        }
    };
    let (next, still) = (again.clone(), alive.clone());
    *again.borrow_mut() = Some(Closure::new(move || {
        // Dropping a closure while it runs is not allowed, so it only stops asking.
        if still.get() {
            draw();
            ask(&next);
        }
    }));
    ask(&again);
    let stop = StoredValue::new_local(alive);
    on_cleanup(move || stop.with_value(|a| a.set(false)));
}

fn wants_no_motion() -> bool {
    window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches())
}

const SIZES: [usize; 3] = [10_000, 100_000, 1_000_000];

#[component]
fn Living() -> impl IntoView {
    let game = state::game();
    let canvas = NodeRef::<Canvas>::new();
    let size = RwSignal::new(SIZES[1]);
    let playing = RwSignal::new(!wants_no_motion());
    let took = RwSignal::new(0.0f64);
    // Where the pointer is, in the sea. The shark follows it.
    let lead = RwSignal::new(None::<(f32, f32)>);

    let mut sea = Sea::new(size.get_untracked());
    let mut recent = Vec::new();
    let mut painted = false;
    let (mut before, mut side) = (0.0, 1.0);
    every_picture(move || {
        let Some(canvas) = canvas.get_untracked() else { return };
        if sea.count() != size.get_untracked() {
            sea = Sea::new(size.get_untracked());
            recent.clear();
            painted = false;
        }
        let place = canvas.get_bounding_client_rect();
        let in_view = place.bottom() > 0.0;
        if (!playing.get_untracked() || !in_view) && painted {
            return;
        }
        let shark = lead.get_untracked().unwrap_or_else(|| sea.shark());
        if (shark.0 - before).abs() > 0.5 {
            side = if shark.0 > before { -1.0 } else { 1.0 };
        }
        before = shark.0;
        let start = now();
        sea.step(shark);
        recent.push(now() - start);
        sea.paint();
        if let Some(brush) = brush(&canvas) {
            show(&brush, &sea.pixels, ACROSS);
            draw_shark(&brush, shark, side);
            painted = true;
        }
        if recent.len() >= 20 {
            took.set(recent.iter().sum::<f64>() / recent.len() as f64);
            recent.clear();
        }
    });

    let follow = move |e: PointerEvent| {
        let Some(canvas) = canvas.get_untracked() else { return };
        let place = canvas.get_bounding_client_rect();
        let x = (f64::from(e.client_x()) - place.left()) / place.width().max(1.0);
        let y = (f64::from(e.client_y()) - place.top()) / place.height().max(1.0);
        lead.set(Some((x as f32 * WIDTH, y as f32 * HEIGHT)));
    };

    view! {
        <section class="living" aria-label=move || game.t("The living sea", "ทะเลมีชีวิต")>
            <canvas
                node_ref=canvas width=ACROSS height=DOWN role="img"
                aria-label=move || game.t("A shoal of fish that flees from a shark", "ฝูงปลาที่ว่ายหนีฉลาม")
                on:pointermove=follow
                on:pointerdown=follow
                on:pointerleave=move |_| lead.set(None)
            ></canvas>
            <div class="living-bar">
                <div class="langs" role="group" aria-label=move || game.t("Number of fish", "จำนวนปลา")>
                    {SIZES.map(|n| view! {
                        <button type="button" aria-pressed=move || (size.get() == n).to_string() on:click=move |_| { took.set(0.0); size.set(n); }>
                            {thousands(n as u32)}
                        </button>
                    }).collect_view()}
                </div>
                <button type="button" class="btn" on:click=move |_| playing.update(|p| *p = !*p)>
                    {move || if playing.get() { game.t("Pause", "หยุด") } else { game.t("Play", "เล่น") }}
                </button>
                <p class="living-time">
                    {move || {
                        let ms = took.get();
                        if ms == 0.0 {
                            return game.t("Measuring…", "กำลังวัด…").to_string();
                        }
                        match game.lang.get() {
                            Lang::En => format!("{ms:.1} ms to move them all"),
                            Lang::Th => format!("ขยับทุกตัวใช้ {ms:.1} ms"),
                        }
                    }}
                </p>
            </div>
            <p class="dim">
                {move || game.t(
                    "Move over the water to lead the shark. This sea is Rust too, but a web page gets only one processor core, so a million fish are hard work here. Your finished program uses every core.",
                    "เลื่อนบนน้ำเพื่อนำฉลาม ทะเลนี้ก็เขียนด้วย Rust แต่หน้าเว็บได้ใช้แค่คอร์เดียว ปลาล้านตัวจึงหนักสำหรับที่นี่ โปรแกรมที่คุณเขียนเสร็จจะใช้ทุกคอร์",
                )}
            </p>
        </section>
    }
}

/// It is drawn swimming to the left. `side` is -1 when it swims to the right.
fn draw_shark(brush: &CanvasRenderingContext2d, (x, y): (f32, f32), side: f64) {
    let (x, y) = (f64::from(x / WIDTH) * ACROSS as f64, f64::from(y / HEIGHT) * DOWN as f64);
    brush.set_fill_style_str("#ff8455");
    let at = |across: f64| x + across * side;
    brush.begin_path();
    brush.move_to(at(-16.0), y);
    brush.quadratic_curve_to(at(-4.0), y - 9.0, at(9.0), y - 2.0);
    brush.line_to(at(17.0), y - 8.0);
    brush.line_to(at(14.0), y);
    brush.line_to(at(17.0), y + 7.0);
    brush.line_to(at(9.0), y + 2.0);
    brush.quadratic_curve_to(at(-4.0), y + 7.0, at(-16.0), y);
    brush.move_to(at(-4.0), y - 5.0);
    brush.line_to(at(3.0), y - 13.0);
    brush.line_to(at(4.0), y - 4.0);
    brush.fill();
}

// ---- the launch ----

#[derive(Clone, PartialEq)]
enum Trip {
    Ready,
    Busy,
    Offline(String),
    Failed(String),
    Arrived(Voyage),
}

fn full_program() -> String {
    goal::program(state::part_code)
}

#[component]
fn Launch() -> impl IntoView {
    let game = state::game();
    let total = goal::parts().len();
    let trip = RwSignal::new(Trip::Ready);
    let alive = StoredValue::new(true);
    on_cleanup(move || alive.set_value(false));
    let compiler = StoredValue::new(Compiler::find());
    let ready = Memo::new(move |_| game.unlock_all.get() || game.parts_done() == total);

    let launch = move |_| {
        if trip.with_untracked(|t| *t == Trip::Busy) {
            return;
        }
        trip.set(Trip::Busy);
        let request = RunRequest {
            code: full_program(),
            tests: false,
            release: true,
        };
        spawn_local(async move {
            let answer = compiler.get_value().run(&request).await;
            if alive.try_get_value() != Some(true) {
                return;
            }
            trip.set(match answer {
                Err(why) => Trip::Offline(why),
                Ok(result) => match goal::read_voyage(&result) {
                    Some(voyage) => {
                        if game.parts_done() == total {
                            game.arrived.set(true);
                        }
                        if !game.quiet.get_untracked() {
                            sound::win();
                        }
                        Trip::Arrived(voyage)
                    }
                    None => Trip::Failed(result.error.unwrap_or(result.stderr)),
                },
            });
        });
    };

    move || {
        if !ready.get() {
            return view! {
                <div class="launch">
                    <h2>{game.t("The launch", "ปล่อยลงทะเล")}</h2>
                    <p>{game.t(
                        "With all parts written, you launch your program here. The real compiler builds it, and it races against the clock.",
                        "เมื่อเขียนครบทุกชิ้น คุณจะปล่อยโปรแกรมของคุณจากตรงนี้ คอมไพเลอร์ตัวจริงจะสร้างมัน แล้วมันจะวิ่งแข่งกับเวลา",
                    )}</p>
                </div>
            }
            .into_any();
        }
        let ours = total - game.parts_done();
        view! {
            <div class="launch">
                <h2>{game.t("Launch your million fish", "ปล่อยปลาหนึ่งล้านตัวของคุณ")}</h2>
                <p>{game.t(
                    "The compiler builds your parts into one fast program and runs it.",
                    "คอมไพเลอร์จะรวมชิ้นส่วนของคุณเป็นโปรแกรมเดียวที่เร็ว แล้วรันมัน",
                )}</p>
                {(ours > 0).then(|| view! {
                    <p class="dim">{match game.lang.get() {
                        Lang::En => format!("{ours} parts are not written yet. The game puts in its own for now."),
                        Lang::Th => format!("ยังไม่ได้เขียนอีก {ours} ชิ้น ตอนนี้เกมใส่ชิ้นของตัวเองแทนไปก่อน"),
                    }}</p>
                })}
                <div class="row">
                    <button type="button" class="btn btn-main" aria-busy=move || trip.with(|t| *t == Trip::Busy).to_string() on:click=launch>
                        {move || if trip.with(|t| *t == Trip::Busy) { game.t("Building and swimming…", "กำลังสร้างและว่าย…") } else { game.t("Launch", "ปล่อยลงทะเล") }}
                    </button>
                </div>
                <div class="trip" aria-live="polite">
                    {move || match trip.get() {
                        Trip::Ready | Trip::Busy => ().into_any(),
                        Trip::Offline(why) => view! {
                            <h3 class="miss">{game.t("The compiler did not answer", "คอมไพเลอร์ไม่ตอบ")}</h3>
                            <p>{game.t("Check your internet connection and launch again.", "เช็กอินเทอร์เน็ตแล้วลองปล่อยใหม่")}</p>
                            <p class="dim">{why}</p>
                        }.into_any(),
                        Trip::Failed(why) => view! {
                            <h3 class="miss">{game.t("It did not reach the end", "ไปไม่ถึงปลายทาง")}</h3>
                            <p>{game.t("This is what the computer said. Run the parts it names once more.", "นี่คือสิ่งที่คอมพิวเตอร์บอก ลองเปิดชิ้นที่มันพูดถึงแล้วรันอีกครั้ง")}</p>
                            <pre class="rustc">{why.chars().take(4000).collect::<String>()}</pre>
                        }.into_any(),
                        Trip::Arrived(voyage) => view! { <Arrival voyage=voyage/> }.into_any(),
                    }}
                </div>
                <TakeHome/>
            </div>
        }
        .into_any()
    }
}

/// What the player's own program did, in its own numbers.
#[component]
fn Arrival(voyage: Voyage) -> impl IntoView {
    let game = state::game();
    let en = game.lang.get() == Lang::En;
    let in_time = voyage.all_threads < ONE_FRAME;
    let faster = voyage.one_thread / voyage.all_threads.max(0.01);
    let longest = voyage.one_thread.max(voyage.all_threads).max(ONE_FRAME) * 1.05;
    let part = |ms: f64| format!("{:.2}%", ms / longest * 100.0);
    let fish = thousands(voyage.fish as u32);
    let headline = match (in_time, en) {
        (true, true) => format!("{fish} fish moved in {:.1} ms. One picture on your screen lasts {ONE_FRAME:.1} ms.", voyage.all_threads),
        (true, false) => format!("ปลา {fish} ตัวขยับเสร็จใน {:.1} ms ภาพหนึ่งภาพบนจออยู่นาน {ONE_FRAME:.1} ms", voyage.all_threads),
        (false, true) => format!("{fish} fish moved in {:.1} ms. A picture lasts {ONE_FRAME:.1} ms, so this computer was a little too slow just now. A laptop that saves its battery often is. Plug it in and launch again.", voyage.all_threads),
        (false, false) => format!("ปลา {fish} ตัวขยับเสร็จใน {:.1} ms แต่ภาพหนึ่งภาพอยู่นาน {ONE_FRAME:.1} ms คอมพิวเตอร์เครื่องนี้จึงช้าไปนิดในรอบนี้ โน้ตบุ๊กที่กำลังประหยัดแบตเตอรี่มักเป็นแบบนี้ ลองเสียบปลั๊กแล้วปล่อยใหม่", voyage.all_threads),
    };
    let facts = if en {
        format!(
            "{} of {fish} fish counted at the end. They took {} bytes of memory, 16 for each, and all cores together were {faster:.1} times as fast as one.",
            thousands(voyage.counted as u32),
            thousands(voyage.bytes as u32),
        )
    } else {
        format!(
            "ตอนจบนับปลาได้ {} จาก {fish} ตัว ใช้หน่วยความจำ {} ไบต์ ตัวละ 16 ไบต์ และทุกคอร์ช่วยกันเร็วเป็น {faster:.1} เท่าของคอร์เดียว",
            thousands(voyage.counted as u32),
            thousands(voyage.bytes as u32),
        )
    };
    let one = format!("{:.1} ms", voyage.one_thread);
    let all = format!("{:.1} ms", voyage.all_threads);
    let threads = voyage.threads;
    view! {
        <h3 class="arrived">{voyage.title.clone()}</h3>
        <p class="lead">{headline}</p>
        <div class="race">
            <div class="race-row"><span>{game.t("1 thread", "1 เธรด")}</span><div class="race-track"><i style:width=part(voyage.one_thread)></i></div><b>{one}</b></div>
            <div class="race-row"><span>{format!("{threads} {}", game.t("threads", "เธรด"))}</span><div class="race-track"><i class="fast" style:width=part(voyage.all_threads)></i></div><b>{all}</b></div>
            <div class="race-row"><span>{game.t("One picture", "หนึ่งภาพบนจอ")}</span><div class="race-track"><i class="frame" style:width=part(ONE_FRAME)></i></div><b>{format!("{ONE_FRAME:.1} ms")}</b></div>
        </div>
        <p>{facts}</p>
        <Film film=voyage.film/>
        <p class="dim">{game.t("These pictures come from your program.", "ภาพเหล่านี้มาจากโปรแกรมของคุณ")}</p>
    }
}

/// Plays the pictures the program printed, fading from one to the next.
#[component]
fn Film(film: Vec<Vec<u8>>) -> impl IntoView {
    let game = state::game();
    let canvas = NodeRef::<Canvas>::new();
    let table: Vec<[u8; 3]> = (0..64).map(colour).collect();
    let mut pixels = vec![255u8; COLUMNS * ROWS * 4];
    let start = now();
    let still = wants_no_motion();
    every_picture(move || {
        let Some(brush) = canvas.get_untracked().as_ref().and_then(|c| brush(c)) else { return };
        // The program prints every fourth step, so 15 pictures are one second.
        let at = if still { 0.0 } else { (now() - start) / 1000.0 * 15.0 };
        let (now, fade) = (at as usize % film.len(), at.fract() as f32);
        // The last picture stays until the film starts again.
        let next = (now + 1).min(film.len() - 1);
        for (pixel, (a, b)) in pixels.chunks_exact_mut(4).zip(film[now].iter().zip(&film[next])) {
            let light = f32::from(*a) * (1.0 - fade) + f32::from(*b) * fade;
            pixel[..3].copy_from_slice(&table[(light as usize).min(63)]);
        }
        show(&brush, &pixels, COLUMNS);
    });
    view! {
        <canvas class="film" node_ref=canvas width=COLUMNS height=ROWS role="img" aria-label=game.t("The film your program made", "ภาพยนตร์ที่โปรแกรมของคุณสร้าง")></canvas>
    }
}

#[component]
fn TakeHome() -> impl IntoView {
    let game = state::game();
    let copied = RwSignal::new(false);
    let copy = move |_| {
        let promise = window().navigator().clipboard().write_text(&full_program());
        spawn_local(async move {
            if wasm_bindgen_futures::JsFuture::from(promise).await.is_ok() {
                copied.set(true);
            }
        });
    };
    view! {
        <details class="home">
            <summary>{game.t("Take the program home", "เอาโปรแกรมกลับบ้าน")}</summary>
            <p>{game.t(
                "On a computer with Rust, make a project, put this into src/main.rs and run it. In a terminal your fish swim live and in colour.",
                "บนคอมพิวเตอร์ที่มี Rust ให้สร้างโปรเจกต์ วางโค้ดนี้ใน src/main.rs แล้วรัน ในเทอร์มินัล ปลาของคุณจะว่ายสด ๆ เป็นภาพสี",
            )}</p>
            <pre class="sample">"cargo new million-fish\ncd million-fish\ncargo run --release"</pre>
            <div class="row">
                <button type="button" class="btn" on:click=copy>
                    {move || if copied.get() { game.t("Copied", "คัดลอกแล้ว") } else { game.t("Copy the program", "คัดลอกโปรแกรม") }}
                </button>
            </div>
            <pre class="sample whole"><code inner_html=highlight(&full_program())></code></pre>
        </details>
    }
}
