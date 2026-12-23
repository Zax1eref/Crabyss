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
            _ => {}
        }
        if !matches!(e.key().as_str(), "Shift" | "Tab") {
            leaving.set_value(e.key() == "Escape");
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
    }
}
