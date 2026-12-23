//! Turns the course's tiny markdown (paragraphs, `code`, **bold**, fenced code,
//! "- " lists) into HTML. The input is our own content, but is escaped anyway.

use crate::lexer::{escape_html, highlight};

pub fn to_html(src: &str) -> String {
    let mut html = String::new();
    let mut para: Vec<&str> = Vec::new();
    let mut lines = src.lines();
    while let Some(line) = lines.next() {
        if line.starts_with("```") {
            flush(&mut para, &mut html);
            let code: Vec<&str> = lines.by_ref().take_while(|l| !l.starts_with("```")).collect();
            html.push_str(&format!("<pre class=\"sample\"><code>{}</code></pre>", highlight(&code.join("\n"))));
        } else if line.trim().is_empty() {
            flush(&mut para, &mut html);
        } else {
            para.push(line);
        }
    }
    flush(&mut para, &mut html);
    html
}

fn flush(para: &mut Vec<&str>, html: &mut String) {
    if para.is_empty() {
        return;
    }
    if para.iter().all(|l| l.starts_with("- ")) {
        html.push_str("<ul>");
        for l in para.iter() {
            html.push_str(&format!("<li>{}</li>", inline(&l[2..])));
        }
        html.push_str("</ul>");
    } else {
        html.push_str(&format!("<p>{}</p>", inline(&para.join(" "))));
    }
    para.clear();
}

/// `code`, **bold** and *stressed* text inside a line.
pub fn inline(s: &str) -> String {
    let mut html = String::new();
    for (i, part) in s.split('`').enumerate() {
        if i % 2 == 1 {
            html.push_str(&format!("<code>{}</code>", escape_html(part)));
        } else {
            for (j, piece) in part.split("**").enumerate() {
                let words: Vec<String> = piece.split('*').map(escape_html).collect();
                // An odd number of parts means that every `*` has a partner.
                let paired = words.len() % 2 == 1;
                let text: String = words.iter().enumerate().map(|(k, w)| match (k % 2 == 1, paired) {
                    (true, true) => format!("<em>{w}</em>"),
                    (true, false) => format!("*{w}"),
                    (false, true) => w.clone(),
                    (false, false) if k > 0 => format!("*{w}"),
                    (false, false) => w.clone(),
                }).collect();
                if j % 2 == 1 {
                    html.push_str(&format!("<strong>{text}</strong>"));
                } else {
                    html.push_str(&text);
                }
            }
        }
    }
    html
}
