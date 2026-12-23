//! Builds the web version. Needs only `rustup target add wasm32-unknown-unknown`.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::Command;
use wasm_bindgen_cli_support::Bindgen;

/// Panic messages hold the path of the source file, and with it the name of
/// whoever built the game. These flags give the folders neutral names.
fn hide_folders(root: &Path) -> String {
    let root = root.to_string_lossy();
    let root = root.trim_start_matches(r"\\?\");
    let mut flags = vec![format!("--remap-path-prefix={root}=crabyss")];
    for home in homes() {
        flags.push(format!("--remap-path-prefix={home}=home"));
    }
    flags.join("\u{1f}")
}

fn homes() -> Vec<String> {
    ["CARGO_HOME", "RUSTUP_HOME", "USERPROFILE", "HOME"].iter().filter_map(|name| std::env::var(name).ok()).filter(|p| p.len() > 3).collect()
}

fn check_no_folders(file: &Path) -> Result<(), Box<dyn Error>> {
    let bytes = fs::read(file)?;
    for home in homes() {
        if bytes.windows(home.len()).any(|w| w == home.as_bytes()) {
            return Err(format!("{} still names the folder {home}", file.display()).into());
        }
    }
    Ok(())
}

pub fn run() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize()?;
    let status = Command::new("cargo")
        .current_dir(&root)
        .env("CARGO_ENCODED_RUSTFLAGS", hide_folders(&root))
        .args(["build", "--package", "crabyss-web", "--profile", "wasm", "--target", "wasm32-unknown-unknown"])
        .status()?;
    if !status.success() {
        return Err("cargo could not build the web app".into());
    }

    let dist = root.join("dist");
    fs::create_dir_all(&dist)?;
    Bindgen::new()
        .input_path(root.join("target/wasm32-unknown-unknown/wasm/crabyss-web.wasm"))
        .out_name("crabyss")
        .web(true)?
        .typescript(false)
        .remove_name_section(true)
        .generate(&dist)?;
    check_no_folders(&dist.join("crabyss_bg.wasm"))?;
    for file in ["index.html", "start.js", "style.css", "icon.svg"] {
        fs::copy(root.join("web").join(file), dist.join(file))?;
    }
    for entry in fs::read_dir(&dist)? {
        let entry = entry?;
        println!("dist/{:<18} {:>6} KB", entry.file_name().to_string_lossy(), entry.metadata()?.len() / 1024);
    }
    Ok(())
}
