//! A small code editor: a transparent text box on top of coloured text.

use crate::state;
use crabyss_core::lexer::highlight;
use leptos::html::Textarea;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlDocument, HtmlTextAreaElement, KeyboardEvent};

const INDENT: &str = "    ";

/// Types `text` over the selection. The browser's own command keeps undo working.
fn insert(area: &HtmlTextAreaElement, text: &str) {
    let done = document()
        .dyn_ref::<HtmlDocument>()
        .and_then(|d| d.exec_command_with_show_ui_and_value("insertText", false, text).ok())
        .unwrap_or(false);
    if !done && area.set_range_text(text).is_ok() {
        // Tell the page about the change, and step behind the new text.
        let end = area.selection_start().ok().flatten().unwrap_or(0) + text.encode_utf16().count() as u32;
        select(area, end, end);
        if let Ok(event) = web_sys::Event::new("input") {
            let _ = area.dispatch_event(&event);
        }
    }
}

fn select(area: &HtmlTextAreaElement, from: u32, to: u32) {
    // Fails only for boxes without a selection, which a textarea is not.
    let _ = area.set_selection_range(from, to);
}

/// The text before and after the selection, and the selection, as UTF-16,
/// which is how the browser counts.
fn parts(area: &HtmlTextAreaElement) -> (Vec<u16>, u32, u32) {
    let text = area.value().encode_utf16().collect();
    let from = area.selection_start().ok().flatten().unwrap_or(0);
    let to = area.selection_end().ok().flatten().unwrap_or(from);
    (text, from, to)
}

fn line_start(text: &[u16], at: usize) -> usize {
    text[..at].iter().rposition(|c| *c == u16::from(b'\n')).map_or(0, |i| i + 1)
}

fn new_line(area: &HtmlTextAreaElement) {
    let (text, from, to) = parts(area);
    let (from, to) = (from as usize, to as usize);
    let start = line_start(&text, from);
    let indent: String = text[start..from].iter().take_while(|c| **c == 32).map(|_| ' ').collect();
    let before = from.checked_sub(1).and_then(|i| text.get(i)).copied();
    let after = text.get(to).copied();
    let pair = |open: u8, close: u8| (before == Some(open.into()), after == Some(close.into()));
    let pairs = [pair(b'{', b'}'), pair(b'(', b')'), pair(b'[', b']')];
    let opened = pairs.iter().any(|(o, _)| *o);
    let closed = pairs.iter().any(|(o, c)| *o && *c);
    let mut new = format!("\n{indent}");
    if opened {
        new.push_str(INDENT);
    }
    let cursor = (from + new.len()) as u32;
    if closed {
        new.push_str(&format!("\n{indent}"));
    }
    insert(area, &new);
    select(area, cursor, cursor);
}

/// Tab and Shift+Tab over one or more lines.
fn shift_lines(area: &HtmlTextAreaElement, back: bool) {
    let (text, from, to) = parts(area);
    let start = line_start(&text, from as usize);
    let block = String::from_utf16_lossy(&text[start..to as usize]);
    let shifted: Vec<String> = block
        .split('\n')
        .map(|line| {
            if back {
                let spaces = line.chars().take(INDENT.len()).take_while(|c| *c == ' ').count();
                line[spaces..].to_string()
            } else {
                format!("{INDENT}{line}")
            }
        })
        .collect();
    let new = shifted.join("\n");
    if new == block {
        return;
    }
    select(area, start as u32, to);
    insert(area, &new);
    let end = start as u32 + new.encode_utf16().count() as u32;
    if from == to {
        select(area, end, end);
    } else {
        select(area, start as u32, end);
    }
}

/// A `}` typed on an empty line moves one step to the left.
fn close_brace(area: &HtmlTextAreaElement) -> bool {
    let (text, from, to) = parts(area);
    let start = line_start(&text, from as usize);
    let before = &text[start..from as usize];
    if from != to || before.len() < INDENT.len() || before.iter().any(|c| *c != 32) {
        return false;
    }
    select(area, from - INDENT.len() as u32, from);
    insert(area, "}");
    true
}

// Without `{`: whoever types the `}` of a block too would end up with one too many.
const PAIRS: [(&str, &str); 3] = [("(", ")"), ("[", "]"), ("\"", "\"")];

/// Opening brackets and quotes bring their partner along, and typing the
/// partner steps over it. Says whether it took care of the key.
fn type_pair(area: &HtmlTextAreaElement, key: &str) -> bool {
    let (text, from, to) = parts(area);
    if from != to {
        return false;
    }
    let at = from as usize;
    let letter = |i: usize| text.get(i).and_then(|c| char::from_u32(u32::from(*c)));
    let before = at.checked_sub(1).and_then(letter);
    let after = letter(at);
    if PAIRS.iter().any(|(_, close)| *close == key) && after.is_some_and(|c| key.starts_with(c)) {
        select(area, from + 1, from + 1);
        return true;
    }
    let Some((open, close)) = PAIRS.iter().find(|(open, _)| *open == key) else { return false };
    let room = after.is_none_or(|c| c.is_whitespace() || ")]},;".contains(c));
    // A quote after a letter or another quote ends a text, it does not start one.
    let ends_text = key == "\"" && before.is_some_and(|c| c.is_alphanumeric() || c == '"' || c == '\\');
    // `'('` is one letter, not the start of a pair.
    if !room || ends_text || before == Some('\'') {
        return false;
    }
    insert(area, &format!("{open}{close}"));
    select(area, from + 1, from + 1);
    true
}

/// Backspace inside an empty pair removes both halves.
fn delete_pair(area: &HtmlTextAreaElement) -> bool {
    let (text, from, to) = parts(area);
    let at = from as usize;
    let inside = from == to && at > 0 && at < text.len();
    let empty = inside && PAIRS.iter().any(|(o, c)| text[at - 1] == u16::from(o.as_bytes()[0]) && text[at] == u16::from(c.as_bytes()[0]));
    if empty {
        select(area, from - 1, from + 1);
        insert(area, "");
    }
    empty
}

/// Signs that hide two layers deep on a phone keyboard.
const KEYS: [&str; 20] = ["{", "}", "(", ")", ";", "\"", "&", "!", "=", "<", ">", ":", "[", "]", "|", "*", "_", "'", "#", "+"];

#[component]
pub fn Editor(
    code: RwSignal<String>,
    /// Line to mark, counting from 1.
    #[prop(into)]
    marked: Signal<Option<usize>>,
    #[prop(into)] on_run: Callback<()>,
) -> impl IntoView {
    let game = state::game();
    let area = NodeRef::<Textarea>::new();
    // After Escape, Tab leaves the editor. Keyboard users need a way out.
    let leaving = StoredValue::new(false);

    let on_key = move |e: KeyboardEvent| {
        let Some(area) = area.get_untracked() else { return };
        if e.is_composing() {
            return;
        }
        let command = e.ctrl_key() || e.meta_key();
        match e.key().as_str() {
            "Enter" if command => {
                e.prevent_default();
                on_run.run(());
            }
            "Enter" if !e.shift_key() => {
                e.prevent_default();
                new_line(&area);
            }
            "Tab" if !leaving.get_value() && !command => {
                e.prevent_default();
                let (_, from, to) = parts(&area);
                if from == to && !e.shift_key() {
                    insert(&area, INDENT);
                } else {
                    shift_lines(&area, e.shift_key());
                }
            }
            "}" if close_brace(&area) => e.prevent_default(),
            "Backspace" if !command && delete_pair(&area) => e.prevent_default(),
            key if !command && type_pair(&area, key) => e.prevent_default(),
            _ => {}
        }
        if !matches!(e.key().as_str(), "Shift" | "Tab") {
            leaving.set_value(e.key() == "Escape");
        }
    };

    // The keyboard of the phone stays open while signs are tapped.
    let keep_focus = |e: web_sys::PointerEvent| e.prevent_default();
    let press = move |key: &'static str| {
        let Some(area) = area.get_untracked() else { return };
        let _ = area.focus();
        if !(key == "}" && close_brace(&area)) && !type_pair(&area, key) {
            insert(&area, key);
        }
    };

    let lines = move || code.with(|c| c.split('\n').count());
    let gutter = move || {
        (1..=lines())
            .map(|n| {
                let class = if marked.get() == Some(n) { "bad" } else { "" };
                view! { <span class=class>{n}</span> }
            })
            .collect_view()
    };

    view! {
        <div class="editor">
            <div class="gutter" aria-hidden="true">{gutter}</div>
            <div class="sheet">
                // The extra line break gives an empty last line its height.
                <pre aria-hidden="true" inner_html=move || code.with(|c| highlight(c)) + "\n"></pre>
                <textarea
                    node_ref=area
                    aria-label=move || game.t("Your Rust code. Press Escape, then Tab, to leave the editor.", "โค้ด Rust ของคุณ กด Escape แล้วกด Tab เพื่อออกจากช่องเขียนโค้ด")
                    spellcheck="false"
                    autocomplete="off"
                    autocapitalize="off"
                    wrap="off"
                    prop:value=move || code.get()
                    on:input=move |e| code.set(event_target_value(&e))
                    on:keydown=on_key
                ></textarea>
            </div>
        </div>
        <div class="signs" role="group" aria-label=move || game.t("Signs", "สัญลักษณ์")>
            <button type="button" aria-label=move || game.t("Indent", "ย่อหน้า") on:pointerdown=keep_focus on:click=move |_| press(INDENT)>"⇥"</button>
            {KEYS.map(|key| view! { <button type="button" on:pointerdown=keep_focus on:click=move |_| press(key)>{key}</button> })}
        </div>
    }
}
