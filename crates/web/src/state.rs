//! What the game remembers: progress, settings and where the player is.

use crabyss_core::content::{self, Level, Stage, STAGES_PER_LEVEL, STAGES_PER_TOPIC};
use crabyss_core::{goal, Lang};
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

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

    fn level_done(&self, topic: usize, level: Level) -> bool {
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
        self.pearls.update(|p| {
            let best = p.entry(stage.id.clone()).or_insert(won);
            *best = won.max(*best);
        });
        won
    }

    pub fn reset(&self) {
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

fn route_from_address() -> Route {
    let hash = window().location().hash().unwrap_or_default();
    let name = hash.trim_start_matches("#/");
    if name == "goal" {
        return Route::Goal;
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
