//! The `app` scenario: the dashboard window, its models and its callbacks.

use std::cell::Cell;
use std::rc::Rc;

use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::dashboard::{self, Status};
use crate::{AppState, AppWindow, Bar, Kpi, Message, OrderRow, color, order_row};

fn strings(items: &[&str]) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        items.iter().map(|item| SharedString::from(*item)).collect::<Vec<_>>(),
    ))
}

fn floats(values: impl IntoIterator<Item = f32>) -> ModelRc<f32> {
    ModelRc::new(VecModel::from(values.into_iter().collect::<Vec<_>>()))
}

fn kpi(k: usize, tick: u64) -> Kpi {
    let spec = &dashboard::KPIS[k];
    Kpi {
        label: spec.label.into(),
        value: dashboard::kpi_value(k, tick).into(),
        delta: spec.delta.into(),
        up: spec.up,
        spark: floats(spec.spark),
    }
}

fn bars() -> Vec<Bar> {
    let series = 0..dashboard::SEGMENTS.len();
    (0..dashboard::CHART_BARS)
        .map(|i| Bar {
            current: floats(series.clone().map(|s| dashboard::bar_height(s, i))),
            previous: floats(series.clone().map(|s| dashboard::previous_height(s, i))),
        })
        .collect()
}

fn message(message: dashboard::Message) -> Message {
    Message {
        author: message.author.into(),
        initials: message.initials.into(),
        avatar: color(message.avatar),
        time: message.time.into(),
        body: message.body.into(),
    }
}

/// Fills the order rows with the orders that pass the filters and the search, in the order the
/// table shows them.
fn arrange(state: &AppState, orders: &[dashboard::Order], rows: &VecModel<OrderRow>) {
    let shown = Status::ALL.map(|status| match status {
        Status::Paid => state.get_show_paid(),
        Status::Pending => state.get_show_pending(),
        Status::Shipped => state.get_show_shipped(),
        Status::Refunded => state.get_show_refunded(),
    });
    let search = state.get_query();
    let passing = orders
        .iter()
        .filter(|order| dashboard::visible(order, &shown, &search))
        .cloned()
        .collect();
    let arranged = dashboard::arranged(passing, state.get_sorted());
    rows.set_vec(arranged.iter().map(order_row).collect::<Vec<_>>());
}

pub fn run(count: usize) -> Result<(), slint::PlatformError> {
    let ui = build(count)?;
    slint::set_xdg_app_id(crate::APP_ID)?;
    ui.run()
}

/// Builds the window with its models and callbacks.
pub fn build(count: usize) -> Result<AppWindow, slint::PlatformError> {
    let ui = AppWindow::new()?;
    ui.set_nav_items(strings(&dashboard::NAV_ITEMS));
    ui.set_messages_item(dashboard::MESSAGES_ITEM as i32);
    ui.set_badge_count(dashboard::BADGE_COUNT as i32);
    ui.set_segments(strings(&dashboard::SEGMENTS));
    ui.set_menu_items(strings(&dashboard::MENU_ITEMS));

    let state = ui.global::<AppState>();
    let kpis = Rc::new(VecModel::from(
        (0..dashboard::KPI_COUNT).map(|k| kpi(k, 0)).collect::<Vec<_>>(),
    ));
    state.set_kpis(ModelRc::from(kpis.clone()));
    state.set_bars(ModelRc::new(VecModel::from(bars())));
    state.set_messages(ModelRc::new(VecModel::from(
        dashboard::messages(count).into_iter().map(message).collect::<Vec<_>>(),
    )));

    let orders = Rc::new(dashboard::orders(count));
    let rows = Rc::new(VecModel::default());
    arrange(&state, &orders, &rows);
    state.set_orders(ModelRc::from(rows.clone()));
    state.on_arrange({
        let ui = ui.as_weak();
        move || {
            let ui = ui.unwrap();
            arrange(&ui.global::<AppState>(), &orders, &rows);
        }
    });

    // The live values: every tick shows the next values, and turning live off the startup ones.
    let tick = Rc::new(Cell::new(0_u64));
    let show = {
        let kpis = kpis.clone();
        move |tick: u64| {
            for k in 0..kpis.row_count() {
                kpis.set_row_data(k, kpi(k, tick));
            }
        }
    };
    state.on_tick({
        let tick = tick.clone();
        let show = show.clone();
        move || {
            tick.set(tick.get() + 1);
            show(tick.get());
        }
    });
    state.on_live_toggled({
        let ui = ui.as_weak();
        move || {
            if !ui.unwrap().global::<AppState>().get_live() {
                tick.set(0);
                show(0);
            }
        }
    });

    Ok(ui)
}
