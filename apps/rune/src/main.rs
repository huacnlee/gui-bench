//! Rune under gui-bench: one window per run that shows the scenario the command line names.
//!
//! The command line is `rune-bench [--scenario app|list] [--rows N] [-- RUNE_FLAGS]`. What comes
//! after `--` goes to Rune unchanged, so a debug build renders headless with
//! `-- --snap out.png --settle`; with no `--`, Rune reads no flags and opens the window.

#![forbid(unsafe_code)]

#[path = "../../shared/cli.rs"]
mod cli;
#[path = "../../shared/dashboard.rs"]
mod spec;
mod app;
mod list;
mod orders;
mod theme;

use crate::cli::Scenario;

const NAME: &str = "rune-bench";
const APP_ID: &str = "gui-bench.rune";

fn main() {
    let mut ours: Vec<String> = std::env::args().skip(1).collect();
    let rune_args = match ours.iter().position(|a| a == "--") {
        Some(at) => ours.split_off(at).into_iter().skip(1).collect(),
        None => Vec::new(),
    };
    let scenario = match cli::parse(ours.into_iter()) {
        Ok(scenario) => {
            eprintln!("{NAME}: {scenario:?}");
            scenario
        }
        Err(error) => {
            eprintln!("{NAME}: {error}");
            eprintln!("usage: {NAME} {} [-- RUNE_FLAGS]", cli::USAGE);
            std::process::exit(2);
        }
    };
    let title = scenario.title();
    match scenario {
        Scenario::App { count } => app::run(count, title, APP_ID, rune_args),
        Scenario::List { count } => list::run(count, title, APP_ID, rune_args),
    }
}
