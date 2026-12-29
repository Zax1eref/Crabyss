//! What the game remembers: progress, settings and where the player is.

use crabyss_core::content::{self, Level, Stage, STAGES_PER_LEVEL, STAGES_PER_TOPIC};
use crabyss_core::review::{Diary, Memory};
use crabyss_core::{goal, Lang};
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Every key of the game starts with this. A backup holds them all.
const PREFIX: &str = "crabyss.";
const SAVE_KEY: &str = "crabyss.save";
const CODE_KEY: &str = "crabyss.code.";
/// Code of a goal part that passed. The player may go on editing the other copy.
const PART_KEY: &str = "crabyss.part.";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Route {
    Map,
    /// The final program and its parts.
    Goal,
    Stage(usize),
    /// A cleared stage, once more and from memory.
    Review(usize),
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Save {
    lang: Option<Lang>,
    quiet: bool,
    /// Read the long version of the lessons.
    detailed: bool,
    unlock_all: bool,
    /// Stage id to pearls won, 1 to 3.
    pearls: BTreeMap<String, u8>,
    /// Stage id to help used: 1 for the hint, 2 for the solution.
    help: BTreeMap<String, u8>,
    /// The final program ran to its end.
    arrived: bool,
    /// Stage id to when it comes back for review.
    memory: BTreeMap<String, Memory>,
    diary: Diary,
}

/// All shared state. It only holds signals, so it is cheap to copy around.
#[derive(Clone, Copy)]
pub struct Game {
    pub route: RwSignal<Route>,
    pub lang: RwSignal<Lang>,
    pub quiet: RwSignal<bool>,
    pub detailed: RwSignal<bool>,
    pub unlock_all: RwSignal<bool>,
    pub pearls: RwSignal<BTreeMap<String, u8>>,
    pub help: RwSignal<BTreeMap<String, u8>>,
    pub arrived: RwSignal<bool>,
    memory: RwSignal<BTreeMap<String, Memory>>,
    diary: RwSignal<Diary>,
}

pub fn game() -> Game {
    expect_context()
}

fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

impl Game {
    pub fn load() -> Self {
        let save: Save = storage()
            .and_then(|s| s.get_item(SAVE_KEY).ok().flatten())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        let game = Self {
            route: RwSignal::new(route_from_address()),
            lang: RwSignal::new(save.lang.unwrap_or(Lang::En)),
            quiet: RwSignal::new(save.quiet),
            detailed: RwSignal::new(save.detailed),
            unlock_all: RwSignal::new(save.unlock_all),
            pearls: RwSignal::new(save.pearls),
            help: RwSignal::new(save.help),
            arrived: RwSignal::new(save.arrived),
            memory: RwSignal::new(save.memory),
            diary: RwSignal::new(save.diary),
        };
        Effect::new(move |_| {
            let save = Save {
                lang: Some(game.lang.get()),
                quiet: game.quiet.get(),
                detailed: game.detailed.get(),
                unlock_all: game.unlock_all.get(),
                pearls: game.pearls.get(),
                help: game.help.get(),
                arrived: game.arrived.get(),
                memory: game.memory.get(),
                diary: game.diary.get(),
            };
            if let (Some(store), Ok(text)) = (storage(), serde_json::to_string(&save)) {
                // Without storage the game still plays, it only forgets.
                let _ = store.set_item(SAVE_KEY, &text);
            }
        });
        game
    }

    /// Picks the text for the current language.
    pub fn t(&self, en: &'static str, th: &'static str) -> &'static str {
        match self.lang.get() {
            Lang::En => en,
            Lang::Th => th,
        }
    }

    pub fn set_lang(&self, lang: Lang) {
        self.lang.set(lang);
    }

    pub fn is_cleared(&self, stage: &Stage) -> bool {
        self.pearls.with(|p| p.contains_key(&stage.id))
    }

    pub fn cleared_count(&self) -> usize {
        self.pearls.with(|p| content::all_stages().filter(|s| p.contains_key(&s.id)).count())
    }

    pub fn pearl_count(&self) -> u32 {
        self.pearls.with(|p| p.values().map(|n| u32::from(*n)).sum())
    }

    pub fn level_done(&self, topic: usize, level: Level) -> bool {
        let start = topic * STAGES_PER_TOPIC + level.index() * STAGES_PER_LEVEL;
        (start..start + STAGES_PER_LEVEL).filter_map(content::stage_at).all(|s| self.is_cleared(s))
    }

    /// Stages open one after the other. A level opens after the level before
    /// it, and a topic as soon as the easy level of the topic before is done.
    pub fn is_open(&self, stage: &Stage) -> bool {
        if self.unlock_all.get() || self.is_cleared(stage) {
            return true;
        }
        if stage.is_part() {
            return self.level_done(stage.topic, Level::Easy);
        }
        if stage.number > 1 {
            return content::stage_at(stage.index - 1).is_some_and(|s| self.is_cleared(s));
        }
        match stage.level {
            Level::Easy => stage.topic == 0 || self.level_done(stage.topic - 1, Level::Easy),
            Level::Medium => self.level_done(stage.topic, Level::Easy),
            Level::Hard => self.level_done(stage.topic, Level::Medium),
        }
    }

    /// Where the crab sits: the first stage that is open but not cleared.
    pub fn next_stage(&self) -> Option<&'static Stage> {
        content::all_stages().find(|s| !self.is_cleared(s) && self.is_open(s))
    }

    pub fn parts_done(&self) -> usize {
        goal::parts().iter().filter(|p| self.is_cleared(p)).count()
    }

    pub fn help_used(&self, stage: &Stage) -> u8 {
        self.help.with(|h| h.get(&stage.id).copied().unwrap_or(0))
    }

    pub fn use_help(&self, stage: &Stage, amount: u8) {
        // Looking things up after clearing a stage costs nothing.
        if !self.is_cleared(stage) && self.help_used(stage) < amount {
            self.help.update(|h| {
                h.insert(stage.id.clone(), amount);
            });
        }
    }

    /// Records a win and returns the pearls it was worth.
    pub fn clear(&self, stage: &Stage) -> u8 {
        let won = 3 - self.help_used(stage).min(2);
        let day = today();
        self.diary.update(|d| d.dive(day));
        // The parts of the goal build on each other, so they do not come back.
        if !stage.is_part() && !self.pearls.with_untracked(|p| p.contains_key(&stage.id)) {
            self.memory.update(|m| {
                m.insert(stage.id.clone(), Memory::new(day));
            });
        }
        self.pearls.update(|p| {
            let best = p.entry(stage.id.clone()).or_insert(won);
            *best = won.max(*best);
        });
        won
    }

    pub fn streak(&self) -> u32 {
        self.diary.with(|d| d.streak(today()))
    }

    /// Cleared stages to try again today, the longest overdue first.
    pub fn reviews(&self) -> Vec<&'static Stage> {
        let day = today();
        let mut due: Vec<_> = self.memory.with(|memory| {
            let when = |s: &Stage| memory.get(&s.id).copied().unwrap_or_default().due;
            content::all_stages().filter(|s| self.is_cleared(s)).map(|s| (when(s), s)).filter(|(d, _)| *d <= day).collect()
        });
        due.sort_by_key(|(d, s)| (*d, s.index));
        due.truncate(self.diary.with(|d| d.reviews_left(day)));
        due.into_iter().map(|(_, s)| s).collect()
    }

    pub fn finish_review(&self, stage: &Stage, from_memory: bool) {
        let day = today();
        let memory = self.memory.with_untracked(|m| m.get(&stage.id).copied().unwrap_or_default());
        // Running the same answer twice does not count twice.
        if memory.due <= day {
            self.diary.update(|d| d.review(day));
            self.memory.update(|m| {
                m.insert(stage.id.clone(), memory.reviewed(day, from_memory));
            });
        }
    }

    pub fn reset(&self) {
        self.memory.set(BTreeMap::new());
        self.diary.set(Diary::default());
        self.pearls.set(BTreeMap::new());
        self.help.set(BTreeMap::new());
        self.arrived.set(false);
        if let Some(store) = storage() {
            for s in content::all_stages().chain(goal::parts()) {
                let _ = store.remove_item(&format!("{CODE_KEY}{}", s.id));
                let _ = store.remove_item(&format!("{PART_KEY}{}", s.id));
            }
        }
    }
}

/// Days since 1970 where the player is.
fn today() -> u32 {
    use web_sys::js_sys::Date;
    let minutes = Date::now() / 60_000.0 - Date::new_0().get_timezone_offset();
    (minutes / 1440.0) as u32
}

/// Everything the game remembers, as the text of a backup file.
pub fn backup() -> String {
    let all: BTreeMap<String, String> = storage()
        .map(|store| {
            let count = store.length().unwrap_or(0);
            let keys = (0..count).filter_map(|i| store.key(i).ok().flatten()).filter(|k| k.starts_with(PREFIX));
            keys.filter_map(|k| store.get_item(&k).ok().flatten().map(|v| (k, v))).collect()
        })
        .unwrap_or_default();
    serde_json::to_string(&all).unwrap_or_default()
}

/// Replaces the progress with a backup and starts the game again. A file that
/// is not a backup changes nothing.
pub fn restore(text: &str) -> bool {
    let Ok(all) = serde_json::from_str::<BTreeMap<String, String>>(text) else { return false };
    let valid = all.get(SAVE_KEY).is_some_and(|save| serde_json::from_str::<Save>(save).is_ok());
    let Some(store) = storage().filter(|_| valid && all.keys().all(|k| k.starts_with(PREFIX))) else { return false };
    let old: BTreeMap<String, String> = serde_json::from_str(&backup()).unwrap_or_default();
    let put = |items: &BTreeMap<String, String>| items.iter().all(|(k, v)| store.set_item(k, v).is_ok());
    old.keys().for_each(|k| drop(store.remove_item(k)));
    if !put(&all) {
        // The storage is full. Go back to what was there.
        all.keys().for_each(|k| drop(store.remove_item(k)));
        put(&old);
        return false;
    }
    window().location().reload().is_ok()
}

pub fn saved_code(stage: &Stage) -> Option<String> {
    storage()?.get_item(&format!("{CODE_KEY}{}", stage.id)).ok()?
}

pub fn save_code(stage: &Stage, code: &str) {
    let Some(store) = storage() else { return };
    let key = format!("{CODE_KEY}{}", stage.id);
    let _ = if code == stage.starter { store.remove_item(&key) } else { store.set_item(&key, code) };
}

/// The player's version of a goal part, or ours while there is none.
pub fn part_code(part: &Stage) -> String {
    let own = || storage()?.get_item(&format!("{PART_KEY}{}", part.id)).ok()?;
    own().unwrap_or_else(|| part.solution.clone())
}

pub fn keep_part(part: &Stage, code: &str) {
    if let Some(store) = storage() {
        let _ = store.set_item(&format!("{PART_KEY}{}", part.id), code);
    }
}

// ---- addresses: `#/` is the map, `#/ownership-easy-3` a stage ----

pub fn stage_href(stage: &Stage) -> String {
    format!("#/{}", stage.id)
}

pub fn review_href(stage: &Stage) -> String {
    format!("#/review/{}", stage.id)
}

fn route_from_address() -> Route {
    let hash = window().location().hash().unwrap_or_default();
    let name = hash.trim_start_matches("#/");
    if name == "goal" {
        return Route::Goal;
    }
    if let Some(stage) = name.strip_prefix("review/").and_then(content::stage_by_id) {
        return Route::Review(stage.index);
    }
    match content::stage_by_id(name) {
        Some(stage) => Route::Stage(stage.index),
        None => Route::Map,
    }
}

pub fn follow_address(route: RwSignal<Route>) {
    let handle = window_event_listener(leptos::ev::hashchange, move |_| {
        let next = route_from_address();
        if next != route.get_untracked() {
            route.set(next);
            if next != Route::Map {
                window().scroll_to_with_x_and_y(0.0, 0.0);
            }
        }
    });
    on_cleanup(move || handle.remove());
}

// ---- depth: the course is laid out over the real zones of the ocean ----

pub struct Zone {
    pub en: &'static str,
    pub th: &'static str,
    /// First topic of the zone, counting from 0.
    pub topic: usize,
    /// Metres below the surface where the zone begins.
    pub top: u32,
}

pub const ZONES: [Zone; 5] = [
    Zone { en: "Sunlight zone", th: "เขตแสงแดด", topic: 0, top: 0 },
    Zone { en: "Twilight zone", th: "เขตสนธยา", topic: 3, top: 200 },
    Zone { en: "Midnight zone", th: "เขตเที่ยงคืน", topic: 6, top: 1000 },
    Zone { en: "The abyss", th: "เขตก้นบึ้ง", topic: 10, top: 4000 },
    Zone { en: "The trenches", th: "เขตร่องลึก", topic: 14, top: 6000 },
];

/// The Challenger Deep, the lowest known point of the sea floor.
pub const BOTTOM: u32 = 10_935;

/// Metres after `stages` cleared stages.
pub fn depth_at(stages: usize) -> u32 {
    let total = content::course().len() * STAGES_PER_TOPIC;
    let i = ZONES.iter().rposition(|z| z.topic * STAGES_PER_TOPIC <= stages).unwrap_or(0);
    let (from, top) = (ZONES[i].topic * STAGES_PER_TOPIC, ZONES[i].top);
    let (to, bottom) = ZONES.get(i + 1).map_or((total, BOTTOM), |z| (z.topic * STAGES_PER_TOPIC, z.top));
    let part = (stages.min(total) - from) as f64 / (to - from) as f64;
    top + (part * f64::from(bottom - top)).round() as u32
}

/// `1000000` as `1,000,000`.
pub fn thousands(n: u32) -> String {
    if n >= 1000 {
        format!("{},{:03}", thousands(n / 1000), n % 1000)
    } else {
        n.to_string()
    }
}
