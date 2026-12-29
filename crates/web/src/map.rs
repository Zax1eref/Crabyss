//! The dive: every topic on the way from the surface to the deepest trench.

use crate::art::{creature, Crab, Mood};
use crate::state::{self, depth_at, review_href, stage_href, thousands, BOTTOM, ZONES};
use crate::LangSwitch;
use crabyss_core::goal;
use crabyss_core::content::{self, Level, Stage, Topic, STAGES_PER_LEVEL, STAGES_PER_TOPIC};
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;

#[component]
pub fn Map() -> impl IntoView {
    let game = state::game();

    // Come back to the crab, not to the top of the sea.
    Effect::new(move |_| {
        if game.pearls.with_untracked(|p| p.is_empty()) {
            return;
        }
        request_animation_frame(|| {
            if let Ok(Some(spot)) = document().query_selector(".node.here") {
                let how = web_sys::ScrollIntoViewOptions::new();
                how.set_block(web_sys::ScrollLogicalPosition::Center);
                spot.scroll_into_view_with_scroll_into_view_options(&how);
            }
        });
    });

    let topics = content::course()
        .iter()
        .enumerate()
        .map(|(i, topic)| {
            let zone = ZONES.iter().position(|z| z.topic == i);
            view! {
                {zone.map(|z| view! { <ZoneLine zone=z/> })}
                <Band index=i topic=topic/>
            }
        })
        .collect_view();

    view! {
        <div class="map">
            <Surface/>
            <main class="sea">
                {topics}
                <div class="seabed">
                    <p class="seabed-depth">{thousands(BOTTOM)} " m"</p>
                    <p>
                        {move || game.t(
                            "The Challenger Deep, the lowest known point of the sea floor. A million fish live down here, once you have written them.",
                            "แชลเลนเจอร์ดีป จุดที่ลึกที่สุดของก้นทะเลเท่าที่รู้จัก ปลาหนึ่งล้านตัวจะอยู่ที่นี่ เมื่อคุณเขียนมันขึ้นมา",
                        )}
                    </p>
                    <p>
                        <a class="btn btn-main" href="#/goal">
                            {move || format!("{} {}/{}", game.t("The goal: parts written", "เป้าหมาย: เขียนแล้ว"), game.parts_done(), goal::parts().len())}
                        </a>
                    </p>
                </div>
            </main>
            <Status/>
        </div>
    }
}

#[component]
fn Surface() -> impl IntoView {
    let game = state::game();
    let total = content::course().len() * STAGES_PER_TOPIC;
    let start = move || {
        game.next_stage().map(|s| {
            let label = if game.pearls.with(|p| p.is_empty()) {
                game.t("Start diving", "เริ่มดำน้ำ").to_string()
            } else {
                format!("{}: {}", game.t("Continue", "เล่นต่อ"), s.title.get(game.lang.get()))
            };
            view! { <a class="btn btn-main" href=stage_href(s)>{label}</a> }
        })
    };
    view! {
        <header class="surface">
            <div class="surface-top">
                <LangSwitch/>
                <Settings/>
            </div>
            <div class="surface-body">
                <div>
                    <h1>"Crabyss"</h1>
                    <p class="lead">
                        {move || game.t(
                            "Learn to write Rust, one dive at a time.",
                            "เรียนเขียนภาษา Rust ดำลึกลงไปทีละด่าน",
                        )}
                    </p>
                    <p class="how">
                        {move || {
                            let topics = content::course().len();
                            match game.lang.get() {
                                crabyss_core::Lang::En => format!("{topics} topics, each with 15 stages from easy to hard. You write real code, and the real Rust compiler checks it."),
                                crabyss_core::Lang::Th => format!("{topics} หัวข้อ หัวข้อละ 15 ด่าน ไล่จากง่ายไปยาก คุณเขียนโค้ดจริง และคอมไพเลอร์ Rust ตัวจริงเป็นคนตรวจ"),
                            }
                        }}
                    </p>
                    <div class="row">
                        {start}
                        <a class="btn" href="#/goal">{move || game.t("See the goal: a million fish", "ดูเป้าหมาย: ปลาหนึ่งล้านตัว")}</a>
                    </div>
                </div>
                <div class="surface-crab"><Crab mood=Signal::derive(move || if game.cleared_count() == total { Mood::Happy } else { Mood::Calm })/></div>
            </div>
            <svg class="waves" viewBox="0 0 1200 60" preserveAspectRatio="none" aria-hidden="true">
                <path d="M0 26c100-22 200-22 300 0s200 22 300 0 200-22 300 0 200 22 300 0v34H0z" opacity=".45"/>
                <path d="M0 40c100 16 200 16 300 0s200-16 300 0 200 16 300 0 200-16 300 0v20H0z"/>
            </svg>
        </header>
    }
}

/// Hands the player a file with all progress and code.
fn save_file() {
    let parts = web_sys::js_sys::Array::of1(&state::backup().into());
    let Ok(blob) = web_sys::Blob::new_with_str_sequence(&parts) else { return };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else { return };
    if let Ok(link) = document().create_element("a") {
        let link: web_sys::HtmlAnchorElement = link.unchecked_into();
        link.set_href(&url);
        link.set_download("crabyss-backup.json");
        // The address stays valid until the page closes: some browsers read it late.
        link.click();
    }
}

#[component]
fn Settings() -> impl IntoView {
    let game = state::game();
    let asking = RwSignal::new(false);
    let bad_file = RwSignal::new(false);
    let load_file = move |e: web_sys::Event| {
        let input: web_sys::HtmlInputElement = event_target(&e);
        let Some(file) = input.files().and_then(|f| f.get(0)) else { return };
        // So that choosing the same file again counts as a change.
        input.set_value("");
        spawn_local(async move {
            let text = wasm_bindgen_futures::JsFuture::from(file.text()).await.ok().and_then(|t| t.as_string());
            bad_file.set(!text.is_some_and(|t| state::restore(&t)));
        });
    };
    view! {
        <details class="settings">
            <summary>{move || game.t("Settings", "ตั้งค่า")}</summary>
            <div class="settings-body">
                <label>
                    <input type="checkbox" prop:checked=move || !game.quiet.get() on:change=move |e| game.quiet.set(!event_target_checked(&e))/>
                    {move || game.t("Sound", "เสียง")}
                </label>
                <label>
                    <input type="checkbox" prop:checked=move || game.unlock_all.get() on:change=move |e| game.unlock_all.set(event_target_checked(&e))/>
                    {move || game.t("Open all stages", "เปิดทุกด่าน")}
                </label>
                <button type="button" class="btn" on:click=move |_| save_file()>{move || game.t("Save a backup", "บันทึกไฟล์สำรอง")}</button>
                <label class="btn file">
                    {move || game.t("Load a backup (replaces this progress)", "เปิดไฟล์สำรอง (แทนที่ความคืบหน้านี้)")}
                    <input type="file" accept=".json,application/json" on:change=load_file/>
                </label>
                {move || bad_file.get().then(|| view! { <p role="alert">{game.t("This file is not a Crabyss backup. Nothing was changed.", "ไฟล์นี้ไม่ใช่ไฟล์สำรองของ Crabyss จึงไม่มีอะไรเปลี่ยน")}</p> })}
                {move || {
                    if asking.get() {
                        view! {
                            <p>{game.t("This deletes your pearls and all your code.", "การทำแบบนี้จะลบไข่มุกและโค้ดทั้งหมดของคุณ")}</p>
                            <div class="row">
                                <button type="button" class="btn btn-danger" on:click=move |_| { game.reset(); asking.set(false); }>{game.t("Delete progress", "ลบความคืบหน้า")}</button>
                                <button type="button" class="btn" on:click=move |_| asking.set(false)>{game.t("Keep it", "เก็บไว้")}</button>
                            </div>
                        }.into_any()
                    } else {
                        view! {
                            <button type="button" class="btn" on:click=move |_| asking.set(true)>{game.t("Start over…", "เริ่มใหม่ทั้งหมด…")}</button>
                        }.into_any()
                    }
                }}
            </div>
        </details>
    }
}

/// The bar that stays in view: how deep, how many stages, how many pearls.
#[component]
fn Status() -> impl IntoView {
    let game = state::game();
    let total = content::course().len() * STAGES_PER_TOPIC;
    let review = move || {
        let due = game.reviews();
        due.first().map(|s| view! { <a class="btn" href=review_href(s)>{format!("{} ({})", game.t("Review", "ทบทวน"), due.len())}</a> })
    };
    view! {
        <aside class="status" aria-label=move || game.t("Your progress", "ความคืบหน้าของคุณ")>
            <span><b>{move || thousands(depth_at(game.cleared_count()))} " m"</b><span class="word">{move || game.t("deep", "ความลึก")}</span></span>
            <span><b>{move || format!("{}/{total}", game.cleared_count())}</b>{move || game.t("stages", "ด่าน")}</span>
            <span><b>{move || game.pearl_count()}</b>{move || game.t("pearls", "ไข่มุก")}</span>
            {move || (game.streak() > 0).then(|| view! { <span><b>{game.streak()}</b>{game.t("days in a row", "วันติดกัน")}</span> })}
            {review}
        </aside>
    }
}

#[component]
fn ZoneLine(zone: usize) -> impl IntoView {
    let game = state::game();
    let z = &ZONES[zone];
    view! {
        <div class="zone">
            <span class="zone-depth">{thousands(z.top)} " m"</span>
            <span class="zone-name">{move || game.t(z.en, z.th)}</span>
            <span class="zone-art" inner_html=creature(zone)></span>
        </div>
    }
}

#[component]
fn Band(index: usize, topic: &'static Topic) -> impl IntoView {
    let game = state::game();
    let cleared = move || topic.stages.iter().filter(|s| game.is_cleared(s)).count();
    let open = move || game.is_open(&topic.stages[0]);
    view! {
        <section class="band" class:shut=move || !open() aria-labelledby=topic.key.clone()>
            <div class="band-depth" aria-hidden="true">{thousands(depth_at(index * STAGES_PER_TOPIC))} " m"</div>
            <div class="band-text">
                <h2 id=topic.key.clone()>{move || topic.title.get(game.lang.get())}</h2>
                <p>{move || topic.blurb.get(game.lang.get())}</p>
                <p class="band-meta">
                    {move || format!("{}/{STAGES_PER_TOPIC}", cleared())}
                    " · "
                    <a href=topic.link.clone() target="_blank" rel="noopener">
                        {move || format!("{}, {}", game.t("The Rust Book", "หนังสือ Rust"), topic.book)}
                    </a>
                </p>
                <PartLink part=&goal::parts()[index]/>
            </div>
            <div class="levels">
                {Level::ALL.map(|level| {
                    let from = level.index() * STAGES_PER_LEVEL;
                    view! {
                        <div class="level">
                            <span class="level-name">{move || level_name(level)}</span>
                            <div class="nodes">
                                {topic.stages[from..from + STAGES_PER_LEVEL].iter().map(|s| view! { <Node stage=s/> }).collect_view()}
                            </div>
                        </div>
                    }
                }).collect_view()}
            </div>
        </section>
    }
}

/// The part of the final program that belongs to a topic.
#[component]
fn PartLink(part: &'static Stage) -> impl IntoView {
    let game = state::game();
    let name = move || part.title.get(game.lang.get()).to_string();
    move || {
        if game.is_cleared(part) {
            view! { <p class="part"><a class="done" href=stage_href(part)>{game.t("Part of the goal, written:", "ชิ้นส่วนของเป้าหมาย เขียนแล้ว:")} " " {name}</a></p> }.into_any()
        } else if game.is_open(part) {
            view! { <p class="part"><a href=stage_href(part)>{game.t("Write a part of the goal:", "เขียนชิ้นส่วนของเป้าหมาย:")} " " {name}</a></p> }.into_any()
        } else {
            view! { <p class="part">{game.t("The easy level opens a part of the goal:", "ผ่านระดับง่ายเพื่อเปิดชิ้นส่วนของเป้าหมาย:")} " " {name}</p> }.into_any()
        }
    }
}

pub fn level_name(level: Level) -> &'static str {
    let game = state::game();
    match level {
        Level::Easy => game.t("Easy", "ง่าย"),
        Level::Medium => game.t("Medium", "กลาง"),
        Level::Hard => game.t("Hard", "ยาก"),
    }
}

#[component]
fn Node(stage: &'static Stage) -> impl IntoView {
    let game = state::game();
    let pearls = Memo::new(move |_| game.pearls.with(|p| p.get(&stage.id).copied().unwrap_or(0)));
    let open = Memo::new(move |_| game.is_open(stage));
    let here = Memo::new(move |_| game.next_stage().is_some_and(|s| s.index == stage.index));
    let label = move || {
        let state = if pearls.get() > 0 {
            game.t("cleared", "ผ่านแล้ว")
        } else if open.get() {
            game.t("open", "เล่นได้")
        } else {
            game.t("locked", "ยังล็อก")
        };
        format!("{} {}: {}, {state}", level_name(stage.level), stage.number, stage.title.get(game.lang.get()))
    };
    move || {
        if open.get() {
            view! {
                <a class="node" class:done=move || { pearls.get() > 0 } class:here=here href=stage_href(stage) aria-label=label title=move || stage.title.get(game.lang.get())>
                    {move || here.get().then(|| view! { <Crab mood=Mood::Calm/> })}
                    <span>{stage.number}</span>
                    <Pearls count=pearls/>
                </a>
            }.into_any()
        } else {
            view! { <span class="node locked" role="img" aria-label=label title=move || stage.title.get(game.lang.get())><span>{stage.number}</span></span> }.into_any()
        }
    }
}

/// Up to three small pearls.
#[component]
pub fn Pearls(#[prop(into)] count: Signal<u8>) -> impl IntoView {
    view! {
        <span class="pearls" aria-hidden="true">
            {move || (0..count.get()).map(|_| view! { <i></i> }).collect_view()}
        </span>
    }
}
