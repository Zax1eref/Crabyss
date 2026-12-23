//! Developer tasks.
//!
//! `cargo xtask build`           build the web version into `dist/`
//! `cargo xtask verify [topic]`  compile and judge every stage of the course

mod build;
mod verify;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let ok = match args.as_slice() {
        ["build"] => build::run().map_err(|e| eprintln!("build failed: {e}")).is_ok(),
        ["verify", filter @ ..] => verify::run(filter.first().copied()),
        _ => {
            eprintln!("usage: cargo xtask build | cargo xtask verify [topic]");
            false
        }
    };
    if !ok {
        std::process::exit(1);
    }
}
