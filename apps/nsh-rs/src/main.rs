//! gui-bench's `app` scenario in NSH's Rust API: the same layout, colors and data as the TSX app
//! (`apps/nsh`), run straight on the platform backend (Linux, or macOS for the macOS run). `--rows N` sets the order and message count;
//! `--scenario list` shows the orders in NSH's virtual list instead (the `list` scenario).

mod app;
mod data;

#[cfg(target_os = "linux")]
use nsh_platform_linux as platform;
#[cfg(target_os = "macos")]
use nsh_platform_macos as platform;

fn main() -> impl std::process::Termination {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--rows" => {
                let rows = args.next().and_then(|v| v.parse().ok()).unwrap_or(100);
                data::ROWS.store(rows, std::sync::atomic::Ordering::Relaxed);
            }
            "--scenario" => {
                let list = args.next().as_deref() == Some("list");
                data::LIST.store(list, std::sync::atomic::Ordering::Relaxed);
            }
            _ => {}
        }
    }
    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<app::App>()),
        platform::AppOptions {
            title: "gui-bench app".to_owned(),
            app_id: "dev.guibench.nshrs".to_owned(),
            size: (1280, 800),
            ..Default::default()
        },
    )
}
