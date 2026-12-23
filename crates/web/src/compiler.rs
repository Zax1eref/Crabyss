//! Sends code to a real Rust compiler: the one on this computer when the game
//! was started with `cargo run`, otherwise the public Rust Playground.

use crabyss_core::judge::{RunRequest, RunResult};
use gloo_net::http::Request;
use leptos::prelude::document;
use serde::Serialize;

const PLAYGROUND: &str = "https://play.rust-lang.org/execute";

#[derive(Clone, PartialEq)]
pub enum Compiler {
    /// Holds the version, such as `rustc 1.99.1`.
    Local(String),
    Playground,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PlaygroundRequest<'a> {
    channel: &'a str,
    mode: &'a str,
    edition: &'a str,
    crate_type: &'a str,
    tests: bool,
    code: &'a str,
    backtrace: bool,
}

impl Compiler {
    /// The local server writes its compiler into the page.
    pub fn find() -> Self {
        document()
            .query_selector("meta[name=crabyss-compiler]")
            .ok()
            .flatten()
            .and_then(|m| m.get_attribute("content"))
            .map_or(Self::Playground, Self::Local)
    }

    /// `Err` means that no compiler could be reached.
    pub async fn run(&self, request: &RunRequest) -> Result<RunResult, String> {
        let sending = match self {
            Self::Local(_) => Request::post("api/run").header("x-crabyss", "1").json(request),
            Self::Playground => Request::post(PLAYGROUND).json(&PlaygroundRequest {
                channel: "stable",
                mode: if request.release { "release" } else { "debug" },
                edition: "2021",
                crate_type: "bin",
                tests: request.tests,
                code: &request.code,
                backtrace: false,
            }),
        };
        let response = sending.map_err(|e| e.to_string())?.send().await.map_err(|e| e.to_string())?;
        let status = response.status();
        response.json::<RunResult>().await.map_err(|_| format!("HTTP {status}"))
    }
}
