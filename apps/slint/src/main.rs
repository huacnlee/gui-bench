//! Slint under gui-bench: one window per run that shows the scenario the command line names.
//! The UI is written in the `.slint` language (`ui/`), compiled by `build.rs`; the Rust side
//! feeds its models from the spec's data functions.

#[path = "../../shared/cli.rs"]
mod cli;
#[path = "../../shared/dashboard.rs"]
mod dashboard;

mod app;
mod list;
#[cfg(test)]
mod tests;

slint::include_modules!();

use crate::cli::Scenario;

const NAME: &str = "slint-bench";
/// The application id, set once the first window exists (Slint needs its platform for it) and
/// before the window shows.
const APP_ID: &str = "gui-bench.slint";

fn main() -> Result<(), slint::PlatformError> {
    let scenario = cli::from_env(NAME);
    match scenario {
        Scenario::App { count } => app::run(count),
        Scenario::List { count } => list::run(count),
    }
}

/// Returns a Slint color of a `0xrrggbb` color of the spec.
fn color(rgb: u32) -> slint::Color {
    slint::Color::from_rgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

/// Returns the row that an order shows.
fn order_row(order: &dashboard::Order) -> OrderRow {
    let (bg, fg) = order.status.colors();
    OrderRow {
        number: order.number_text().into(),
        customer: order.customer.as_str().into(),
        initials: order.initials.as_str().into(),
        avatar: color(order.avatar),
        status: order.status.label().into(),
        pill_bg: color(bg),
        pill_fg: color(fg),
        progress: order.progress as f32 / 100.0,
        amount: order.amount().into(),
    }
}
