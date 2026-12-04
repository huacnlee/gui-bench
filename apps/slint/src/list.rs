//! The `list` scenario: the orders in Slint's `ListView`, which instantiates only the rows in and
//! near the window. The model computes a row when the list asks for it, as Slint documents for
//! large data (`Model` implemented by the app).

use std::cell::RefCell;
use std::rc::Rc;

use slint::{ComponentHandle, Model, ModelNotify, ModelRc, ModelTracker};

use crate::dashboard;
use crate::{AppState, ListWindow, OrderRow, order_row};

/// The orders of the list: row `r` shows order `indices[r]`.
struct Orders {
    indices: RefCell<Vec<u32>>,
    notify: ModelNotify,
}

impl Model for Orders {
    type Data = OrderRow;

    fn row_count(&self) -> usize {
        self.indices.borrow().len()
    }

    fn row_data(&self, row: usize) -> Option<OrderRow> {
        let index = *self.indices.borrow().get(row)?;
        Some(order_row(&dashboard::order(index as usize)))
    }

    fn model_tracker(&self) -> &dyn ModelTracker {
        &self.notify
    }
}

pub fn run(count: usize) -> Result<(), slint::PlatformError> {
    let ui = build(count)?;
    slint::set_xdg_app_id(crate::APP_ID)?;
    ui.run()
}

/// Builds the window with its models and callbacks.
pub fn build(count: usize) -> Result<ListWindow, slint::PlatformError> {
    let ui = ListWindow::new()?;
    let state = ui.global::<AppState>();
    let orders = Rc::new(Orders {
        indices: RefCell::new(dashboard::list_order(count, false)),
        notify: ModelNotify::default(),
    });
    state.set_orders(ModelRc::from(orders.clone()));
    state.on_arrange({
        let ui = ui.as_weak();
        move || {
            let sorted = ui.unwrap().global::<AppState>().get_sorted();
            *orders.indices.borrow_mut() = dashboard::list_order(count, sorted);
            orders.notify.reset();
        }
    });
    Ok(ui)
}
