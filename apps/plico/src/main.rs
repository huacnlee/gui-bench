mod app;
#[path = "../../shared/cli.rs"]
mod cli;
#[path = "../../shared/dashboard.rs"]
mod d;
mod orders;
use Color::Literal as rgb;
use d::*;
use plico_desktop::WindowResizeEdges;
use plico_tree::prelude::*;

#[component]
fn avatar(ui: &mut Ui<'_>, name: &str, color: u32, size: f32) {
    row()
        .size(size, size)
        .radius(size / 2.)
        .background(rgb(color))
        .align(Align::Center)
        .justify(Justify::Center)
        .show(ui, |ui| {
            text(name)
                .font_size(if size == AVATAR { 11. } else { 13. })
                .weight(600)
                .color(rgb(CARD_BG))
                .show(ui);
        });
}

fn main() -> Result<(), plico_desktop::DesktopError> {
    let scenario = cli::from_env("plico-bench");
    let options = plico_desktop::WindowOptions::new()
        .title(scenario.title())
        .initial_inner_size(1280, 800)
        .decorations(false)
        // Plico 0.9.1 reserves 12 px for resizing, covering the entire scrollbar track.
        .resize_edges(WindowResizeEdges::all() - WindowResizeEdges::RIGHT);
    match scenario {
        cli::Scenario::List { count } => plico_desktop::run_source(
            TreeSource::with_clock(orders::List::new(count), plico::SystemClock::default()),
            options,
        ),
        cli::Scenario::App { count } => plico_desktop::run_source(
            TreeSource::with_clock(app::App::new(count), plico::SystemClock::default()),
            options,
        ),
    }
}
