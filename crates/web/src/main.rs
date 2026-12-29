//! Crabyss, the game screen. It runs in the browser as WebAssembly.

mod art;
mod compiler;
mod editor;
mod goal;
mod map;
mod sound;
mod stage;
mod state;

use crabyss_core::Lang;
use leptos::prelude::*;
use state::{Game, Route};

fn main() {
    mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    let game = Game::load();
    provide_context(game);
    state::follow_address(game.route);

    Effect::new(move |_| {
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("lang", if game.lang.get() == Lang::En { "en" } else { "th" });
        }
    });

    move || match game.route.get() {
        Route::Map => view! { <map::Map/> }.into_any(),
        Route::Goal => view! { <goal::GoalScreen/> }.into_any(),
        Route::Stage(index) => view! { <stage::StageScreen index=index review=false/> }.into_any(),
        Route::Review(index) => view! { <stage::StageScreen index=index review=true/> }.into_any(),
    }
}

/// Switches between the two languages. Each name is written in its own language.
#[component]
pub fn LangSwitch() -> impl IntoView {
    let game = state::game();
    let button = move |lang: Lang, code: &'static str, name: &'static str| {
        view! {
            <button
                type="button"
                lang=code
                aria-pressed=move || (game.lang.get() == lang).to_string()
                on:click=move |_| game.set_lang(lang)
            >
                {name}
            </button>
        }
    };
    view! {
        <div class="langs" role="group" aria-label="Language / ภาษา">
            {button(Lang::En, "en", "English")}
            {button(Lang::Th, "th", "ไทย")}
        </div>
    }
}
