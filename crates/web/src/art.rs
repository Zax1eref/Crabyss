//! Drawings, as inline SVG.

use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Mood {
    Calm,
    Happy,
    Puzzled,
}

/// Ferro, the diving crab. Decorative, so hidden from screen readers.
#[component]
pub fn Crab(#[prop(into)] mood: Signal<Mood>) -> impl IntoView {
    let class = move || match mood.get() {
        Mood::Calm => "crab",
        Mood::Happy => "crab crab-happy",
        Mood::Puzzled => "crab crab-puzzled",
    };
    let mouth = move || match mood.get() {
        Mood::Calm => "M52 60q8 5 16 0",
        Mood::Happy => "M49 57q11 14 22 0z",
        Mood::Puzzled => "M53 63q7 -5 14 0",
    };
    view! {
        <svg class=class viewBox="0 0 120 92" aria-hidden="true">
            <g class="crab-legs" fill="none" stroke="#c94f28" stroke-width="5" stroke-linecap="round">
                <path d="M30 66 14 74M33 73 20 84M90 66l16 8M87 73l13 11"/>
            </g>
            <g class="crab-claw crab-claw-l">
                <path d="M30 54Q12 50 16 32" fill="none" stroke="#c94f28" stroke-width="6" stroke-linecap="round"/>
                <path d="M17 34C2 30 2 10 16 6c-3 8 0 12 5 14 3-4 5-8 4-13 12 7 8 26-8 27z" fill="#f2693c"/>
            </g>
            <g class="crab-claw crab-claw-r">
                <path d="M90 54q18-4 14-22" fill="none" stroke="#c94f28" stroke-width="6" stroke-linecap="round"/>
                <path d="M103 34c15-4 15-24 1-28 3 8 0 12-5 14-3-4-5-8-4-13-12 7-8 26 8 27z" fill="#f2693c"/>
            </g>
            <path d="M48 38V26M72 38V26" stroke="#c94f28" stroke-width="5"/>
            <path d="M22 58c0-16 17-25 38-25s38 9 38 25-17 24-38 24-38-8-38-24z" fill="#f2693c"/>
            <path d="M32 50c6-8 16-11 28-11" fill="none" stroke="#ff9a72" stroke-width="4" stroke-linecap="round"/>
            <circle cx="48" cy="23" r="8.5" fill="#fff"/>
            <circle cx="72" cy="23" r="8.5" fill="#fff"/>
            <g class="crab-pupils" fill="#10202b">
                <circle cx="49.5" cy="24" r="4"/>
                <circle cx="70.5" cy="24" r="4"/>
            </g>
            <path d=mouth fill="#7d2a10" stroke="#7d2a10" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>
        </svg>
    }
}

/// One silhouette for each ocean zone.
pub fn creature(zone: usize) -> &'static str {
    match zone {
        // a small shoal
        0 => r##"<svg viewBox="0 0 160 60" aria-hidden="true"><g fill="currentColor"><path d="M4 18c8-10 24-10 32-1l9-7-2 9 2 9-9-7c-8 9-24 9-32-3z"/><path d="M54 40c8-10 24-10 32-1l9-7-2 9 2 9-9-7c-8 9-24 9-32-3z"/><path d="M100 16c8-10 24-10 32-1l9-7-2 9 2 9-9-7c-8 9-24 9-32-3z"/></g></svg>"##,
        // a jellyfish
        1 => r##"<svg viewBox="0 0 80 110" aria-hidden="true"><path fill="currentColor" d="M8 44C8 20 22 6 40 6s32 14 32 38c-6 5-10 5-16 0-6 5-10 5-16 0-6 5-10 5-16 0-6 5-10 5-16 0z"/><path fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" d="M20 50c6 14-6 22 0 40M34 50c6 16-6 28 0 50M48 50c6 16-6 28 0 48M62 50c6 14-6 22 0 38"/></svg>"##,
        // a squid
        2 => r##"<svg viewBox="0 0 150 60" aria-hidden="true"><path fill="currentColor" d="M4 30 28 8l6 10c20-6 38-4 50 4 6 4 6 12 0 16-12 8-30 10-50 4l-6 10z"/><path fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" d="M86 24c18-10 26 2 44-8M88 28c18-4 30 4 54-2M88 33c18 4 30-4 54 4M86 37c18 10 26-2 42 10"/></svg>"##,
        // an anglerfish
        3 => r##"<svg viewBox="0 0 130 90" aria-hidden="true"><path fill="currentColor" d="M20 58c4-22 26-34 50-30 16 3 26 12 32 22l20-14-4 22 6 20-22-12c-10 14-28 20-46 17-14-2-26-9-33-17l24-2-6-6 10 1-6-7z"/><path fill="none" stroke="currentColor" stroke-width="3" d="M54 29C48 8 30 4 18 16"/><circle class="lure" cx="16" cy="19" r="6"/></svg>"##,
        // smoking vents
        _ => r##"<svg viewBox="0 0 130 90" aria-hidden="true"><path fill="currentColor" d="M4 90 22 48l10-2 6 14 10-34 14-2 12 40 12-16 10 2 24 40z"/><path fill="none" stroke="currentColor" stroke-width="5" stroke-linecap="round" opacity=".5" d="M54 18c-6-6 6-8 0-16M27 40c-5-5 5-8 0-14M92 42c-5-5 5-8 0-14"/></svg>"##,
    }
}
