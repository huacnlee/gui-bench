//! The `list` scenario: the header of the orders over Rune's virtual list of every order.

use rune::{AppSpec, Cx, El, GrowthSpec, ScrollSpec, col};
use rune_kit::Kit;

use crate::orders;
use crate::spec;
use crate::theme::{c, kit};

pub struct State {
    k: Kit,
    count: usize,
    /// The order of each row (`list_order`): by amount when sorted, by index otherwise.
    rows: Vec<u32>,
    sorted: bool,
}

impl State {
    fn new(count: usize) -> State {
        State { k: kit(), count, rows: spec::list_order(count, false), sorted: false }
    }

    fn toggle_sort(&mut self) {
        self.sorted = !self.sorted;
        self.rows = spec::list_order(self.count, self.sorted);
    }
}

pub fn run(count: usize, title: &'static str, app_id: &str, rune_args: Vec<String>) {
    let spec = AppSpec::new(title, spec::WINDOW, || State::new(0), view);
    rune::App::new(spec)
        // Without decorations, as the other apps open: the bench compositor offers no
        // xdg-decoration, so winit would draw its own grey bar above the content.
        .window_options(rune::WindowOptions { borderless: true, ..Default::default() }).init(move || State::new(count)).app_id(app_id).args(rune_args).run();
}

fn view(s: &State, _cx: &mut Cx<State>) -> El {
    let rows = col().key("rows").w_full().growth(GrowthSpec::default()).virtual_rows(
        s.rows.len(),
        spec::ORDER_ROW_HEIGHT,
        |s: &State, i| format!("order{}", s.rows[i]).into(),
        |s: &State, i| orders::order_row(&spec::order(s.rows[i] as usize), &s.k),
    );
    col()
        .key("list")
        .w_full()
        .h_full()
        .fill(c(spec::CARD_BG))
        .child(orders::header(s.sorted, State::toggle_sort))
        .child(col().key("viewport").w_full().grow(1.0).min_h(0.0).scroll(ScrollSpec::default()).child(rows))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    #[test]
    fn the_list_builds_the_rows_in_view_and_sorts() {
        let mut rt = Runtime::new(State::new(1_000_000), view, spec::WINDOW, Env::new(false, 1.0));
        rt.frame(0.0);
        let built = rt.elements().into_iter().filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with("order"))).count();
        assert!((15..100).contains(&built), "{built} rows built");
        assert_eq!(rt.find("order0").map(|(_, y)| y), Some(spec::LIST_ROWS_TOP + 26.0));
        let (x, y) = rt.find("sort").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert!(rt.state.sorted);
        let first = spec::list_order(1_000_000, true)[0];
        assert!(rt.find(&format!("order{first}")).is_some());
    }
}
