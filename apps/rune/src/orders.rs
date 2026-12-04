//! The header and the rows of the orders, shared by the orders card and the list scenario.

use rune::{Anim, El, el, row, text};
use rune_kit::{Kit, Progress};

use crate::spec::{self, Order};
use crate::theme::{REGULAR, SEMIBOLD, c, font};

/// The widths of the first four columns, from `COL_ORDER` on; the amount column takes the rest
/// and ends 24 px from the right.
const WIDTHS: [f32; 4] = [
    spec::COL_CUSTOMER - spec::COL_ORDER,
    spec::COL_STATUS - spec::COL_CUSTOMER,
    spec::COL_PROGRESS - spec::COL_STATUS,
    spec::PROGRESS_WIDTH,
];

/// The column titles. A press on "AMOUNT" calls `toggle`; while `sorted` it is `PRIMARY`.
pub fn header<S: 'static>(sorted: bool, toggle: fn(&mut S)) -> El {
    let title = |t: &str, color: u32| text(t).font(font(12.0, SEMIBOLD)).color(c(color));
    let mut r = row()
        .key("header")
        .w_full()
        .h(spec::TABLE_HEADER_HEIGHT)
        .pl(spec::COL_ORDER)
        .pr(spec::CONTENT_PADDING)
        .center_y()
        .fill(c(spec::TABLE_HEADER_BG))
        .border_sides([0.0, 0.0, 1.0, 0.0], c(spec::RULE));
    for (i, w) in WIDTHS.iter().enumerate() {
        r = r.child(row().w(*w).child(title(spec::COLUMNS[i], spec::MUTED)));
    }
    let amount = row()
        .key("sort")
        .role("button")
        .w(spec::SORT_WIDTH)
        .h_full()
        .center_y()
        .justify_end()
        .on_press(toggle)
        .child(title(spec::COLUMNS[spec::SORT_COLUMN], if sorted { spec::PRIMARY } else { spec::MUTED }));
    r.child(row().grow(1.0).h_full().justify_end().child(amount))
}

/// One order row, with the row hover at once.
pub fn order_row(o: &Order, k: &Kit) -> El {
    let (pill_bg, pill_fg) = o.status.colors();
    let avatar = row()
        .size(spec::AVATAR, spec::AVATAR)
        .radius(spec::AVATAR / 2.0)
        .fill(c(o.avatar))
        .center()
        .child(text(o.initials.clone()).font(font(11.0, SEMIBOLD)).color(c(spec::PRIMARY_TEXT)));
    let pill = row()
        .h(22.0)
        .px(10.0)
        .radius(11.0)
        .fill(c(pill_bg))
        .center()
        .child(text(o.status.label()).font(font(12.0, SEMIBOLD)).color(c(pill_fg)));
    let progress = el().w(spec::PROGRESS_WIDTH).child(Progress::new(Some(o.progress as f32 / 100.0)).build(k));
    row()
        .w_full()
        .h(spec::ORDER_ROW_HEIGHT)
        .pl(spec::COL_ORDER)
        .pr(spec::CONTENT_PADDING)
        .center_y()
        .border_sides([0.0, 0.0, 1.0, 0.0], c(spec::ROW_RULE))
        .hover_fill(c(spec::ROW_HOVER))
        .hover_motion(Anim::INSTANT, Anim::INSTANT)
        .child(row().w(WIDTHS[0]).child(text(o.number_text()).font(font(spec::FONT_SIZE, REGULAR)).color(c(spec::MUTED))))
        .child(
            row()
                .w(WIDTHS[1])
                .gap(40.0 - spec::AVATAR)
                .center_y()
                .child(avatar)
                .child(text(o.customer.clone()).font(font(spec::FONT_SIZE, REGULAR)).color(c(spec::TEXT))),
        )
        .child(row().w(WIDTHS[2]).child(pill))
        .child(row().w(WIDTHS[3]).center_y().child(progress))
        .child(
            row()
                .grow(1.0)
                .justify_end()
                .child(text(o.amount()).font(font(spec::FONT_SIZE, SEMIBOLD)).color(c(spec::TEXT))),
        )
}
