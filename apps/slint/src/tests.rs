//! Drives both windows headless on a test platform of Slint's public API: a
//! `MinimalSoftwareWindow` with mock time. Clicks land at the window points the runner probes
//! (runner/src/dashboard.rs), the checks read the state and the pixels of the software renderer,
//! and with `SLINT_BENCH_SHOTS=<dir>` the frames are written there as PPM files.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType, Rgb565Pixel};
use slint::platform::{Platform, PointerEventButton, WindowAdapter, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, Model, PhysicalSize};

use crate::{AppState, app, dashboard, list};

thread_local! {
    static WINDOW: RefCell<Option<Rc<MinimalSoftwareWindow>>> = const { RefCell::new(None) };
    static NOW: Cell<Duration> = const { Cell::new(Duration::ZERO) };
}

struct TestPlatform;

impl Platform for TestPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        window.set_size(PhysicalSize::new(1280, 800));
        WINDOW.with(|w| *w.borrow_mut() = Some(window.clone()));
        Ok(window)
    }

    fn duration_since_start(&self) -> Duration {
        NOW.with(Cell::get)
    }
}

fn advance(ms: u64) {
    NOW.with(|now| now.set(now.get() + Duration::from_millis(ms)));
    slint::platform::update_timers_and_animations();
}

struct Frame(Vec<Rgb565Pixel>);

impl Frame {
    fn at(&self, x: usize, y: usize) -> u32 {
        let p = self.0[y * 1280 + x];
        let (r, g, b) = ((p.0 >> 11) & 31, (p.0 >> 5) & 63, p.0 & 31);
        ((r << 3 | r >> 2) as u32) << 16 | ((g << 2 | g >> 4) as u32) << 8 | (b << 3 | b >> 2) as u32
    }

    /// True when the pixel is within the tolerance of the runner's layout check.
    fn is(&self, x: usize, y: usize, want: u32) -> bool {
        let got = self.at(x, y);
        (0..3).all(|i| ((got >> (8 * i)) as i32 & 255).abs_diff((want >> (8 * i)) as i32 & 255) <= 8)
    }
}

fn frame(name: &str) -> Frame {
    advance(16);
    let window = WINDOW.with(|w| w.borrow().clone().unwrap());
    let mut buffer = vec![Rgb565Pixel(0); 1280 * 800];
    window.draw_if_needed(|renderer| {
        renderer.render(&mut buffer, 1280);
    });
    let frame = Frame(buffer);
    if let Ok(dir) = std::env::var("SLINT_BENCH_SHOTS") {
        let mut ppm = format!("P6\n1280 800\n255\n").into_bytes();
        for y in 0..800 {
            for x in 0..1280 {
                let c = frame.at(x, y);
                ppm.extend([(c >> 16) as u8, (c >> 8) as u8, c as u8]);
            }
        }
        std::fs::write(format!("{dir}/{name}.ppm"), ppm).unwrap();
    }
    frame
}

fn click(x: f32, y: f32) {
    let window = WINDOW.with(|w| w.borrow().clone().unwrap());
    let position = LogicalPosition::new(x, y);
    window.dispatch_event(WindowEvent::PointerMoved { position });
    window.dispatch_event(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
    window.dispatch_event(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
    advance(16);
}

fn hover(x: f32, y: f32) {
    let window = WINDOW.with(|w| w.borrow().clone().unwrap());
    window.dispatch_event(WindowEvent::PointerMoved { position: LogicalPosition::new(x, y) });
}

/// One test, since the platform is set once per process.
#[test]
fn both_scenarios_follow_the_spec() {
    slint::platform::set_platform(Box::new(TestPlatform)).unwrap();
    the_app();
    the_list();
}

fn the_app() {
    let ui = app::build(100).unwrap();
    ui.show().unwrap();
    let state = ui.global::<AppState>();

    // The layout check of the runner, and a few edges of the spec.
    hover(500.0, 32.0);
    let f = frame("app");
    for (x, y, c) in [
        (120, 600, 0x111827),
        (600, 10, 0xffffff),
        (252, 400, 0xf3f4f6),
        (700, 104, 0xffffff),
        (500, 250, 0xffffff),
        (1100, 574, 0xf9fafb),
        (1060, 674, 0xffffff),
        (200, 232, 0x111827),
        (200, 100, 0x1f2937),
    ] {
        assert!(f.is(x, y, c), "({x}, {y}) is {:06x}, not {c:06x}", f.at(x, y));
    }
    assert!(f.is(1060, 647, 0xf3f4f6), "the rule under row 0");
    assert!(f.is(1060, 595, 0xe5e7eb), "the rule under the header");
    assert!(f.is(1100 + 48, 32, 0xffffff) == false, "the export button");

    // Hover of a nav item and an order row.
    hover(120.0, 80.0 + 3.0 * 44.0 + 20.0);
    assert!(frame("hover-nav").is(200, 232, 0x374151));
    hover(760.0, 596.0 + 52.0 + 26.0);
    assert!(frame("hover-row").is(1060, 674, 0xeef2ff));

    // The compare switch, the refunded checkbox and the sorting.
    click(1216.0, 426.0);
    assert!(state.get_compare());
    frame("compare");
    click(949.0, 384.0);
    assert!(!state.get_show_refunded());
    assert_eq!(state.get_orders().row_count(), 75);
    assert_eq!(state.get_orders().row_data(1).unwrap().number, "#10202");
    click(264.0 + 848.0 + 90.0, 574.0);
    assert!(state.get_sorted());
    let largest = dashboard::arranged(dashboard::orders(100), true)
        .into_iter()
        .find(|o| o.status != dashboard::Status::Refunded)
        .unwrap();
    assert_eq!(state.get_orders().row_data(0).unwrap().amount, largest.amount().as_str());
    frame("sorted");

    // Reset.
    click(1074.0, 498.0);
    assert!(state.get_show_refunded() && !state.get_compare() && state.get_sorted());
    assert_eq!(state.get_orders().row_count(), 100);
    click(264.0 + 848.0 + 90.0, 574.0);
    assert!(!state.get_sorted());

    // The search filters by customer name.
    state.set_query("OLIVIA".into());
    state.invoke_arrange();
    let found = state.get_orders();
    assert!(found.row_count() > 0);
    assert!(found.iter().all(|o| o.customer.to_lowercase().contains("olivia")));
    state.set_query("".into());
    state.invoke_arrange();

    // The export menu opens over the content under the button; a click on the button closes it.
    let closed = frame("menu-closed");
    click(1148.0, 32.0);
    hover(1180.0, 58.0 + 36.0 + 18.0);
    let open = frame("menu-open");
    assert!(closed.is(1180, 160, 0xc7d2fe) && open.is(1180, 160, 0xffffff), "the menu covers the card");
    assert!(open.is(1240, 112, 0xf3f4f6), "the hovered item");
    assert!(open.is(1240, 76, 0xffffff), "a plain item");
    click(1148.0, 32.0);
    assert!(frame("menu-closed-again").is(1180, 160, 0xc7d2fe));
    // A click on an item closes the menu too.
    click(1148.0, 32.0);
    click(1180.0, 76.0);
    assert!(frame("menu-item-click").is(1180, 160, 0xc7d2fe));

    // Live updates tick every 100 ms, the spinner turns, and turning live off restores the values.
    click(996.0, 32.0);
    assert!(state.get_live());
    advance(100);
    assert_eq!(state.get_kpis().row_data(0).unwrap().value, dashboard::kpi_value(0, 1).as_str());
    // The software renderer of this test draws rotated rectangles unrotated, so only the presence
    // of the spinner is checked here; the turn shows on the GPU renderers.
    assert!(frame("live").is(1052, 32, 0x4f46e5), "the spinner");
    click(996.0, 32.0);
    assert!(!state.get_live());
    assert_eq!(state.get_kpis().row_data(0).unwrap().value, "$84,254");

    // The pages.
    click(120.0, 80.0 + 44.0 * 6.0 + 20.0);
    assert_eq!(state.get_active(), 6);
    let f = frame("messages");
    assert!(f.is(500, 100, 0xffffff), "the first message card");
    click(120.0, 80.0 + 44.0 * 3.0 + 20.0);
    let f = frame("empty");
    assert!(f.is(500, 400, 0xf3f4f6), "the empty page");
    click(120.0, 100.0);
    assert!(frame("overview").is(1060, 674, 0xffffff));
    ui.hide().unwrap();
}

fn the_list() {
    let ui = list::build(1_000_000).unwrap();
    ui.show().unwrap();
    let state = ui.global::<AppState>();
    hover(500.0, 32.0);
    let f = frame("list");
    for (x, y, c) in [(1100, 22, 0xf9fafb), (560, 70, 0xffffff), (560, 122, 0xffffff), (560, 95, 0xf3f4f6)] {
        assert!(f.is(x, y, c), "({x}, {y}) is {:06x}, not {c:06x}", f.at(x, y));
    }
    hover(760.0, 44.0 + 52.0 + 26.0);
    assert!(frame("list-hover").is(560, 122, 0xeef2ff));
    click(1280.0 - 24.0 - 30.0, 22.0);
    assert!(state.get_sorted());
    let first = state.get_orders().row_data(0).unwrap();
    let largest = dashboard::order(dashboard::list_order(1_000_000, true)[0] as usize);
    assert_eq!(first.number, largest.number_text().as_str());
    frame("list-sorted");
}
