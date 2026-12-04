//! The `app` scenario: the sidebar, the top bar and the page of the active nav item, in one
//! `view` function over one state, as Rune's examples write an app.

use rune::{
    AppSpec, Cx, El, LoopSpec, ScrollSpec, TextEdit, Tx, col, el, row, text,
};
use rune_kit::{
    Button, ButtonVariant, Checkbox, Kit, Menu, MenuItem, SegmentedControl, Switch, TextInput,
};

use crate::orders;
use crate::spec::{self, Message, Order, Page, Status};
use crate::theme::{BOLD, REGULAR, SEMIBOLD, c, card, font, kit, shadow};

pub struct State {
    k: Kit,
    orders: Vec<Order>,
    messages: Vec<Message>,
    /// The active nav item.
    nav: usize,
    search: TextEdit,
    live: bool,
    tick: u64,
    /// When the live timer ticks next, on the window clock.
    next_tick: Option<f64>,
    menu: bool,
    segment: usize,
    shown: [bool; 4],
    compare: bool,
    sorted: bool,
}

impl State {
    fn new(count: usize) -> State {
        State {
            k: kit(),
            orders: spec::orders(count),
            messages: spec::messages(count),
            nav: 0,
            search: TextEdit::new(""),
            live: false,
            tick: 0,
            next_tick: None,
            menu: false,
            segment: 0,
            shown: [true; 4],
            compare: false,
            sorted: false,
        }
    }

    fn reset(&mut self) {
        self.shown = [true; 4];
        self.compare = false;
        self.segment = 0;
        self.search.clear();
    }
}

pub fn run(count: usize, title: &'static str, app_id: &str, rune_args: Vec<String>) {
    let spec = AppSpec {
        poll: Some(poll),
        scenes: SCENES,
        ..AppSpec::new(title, spec::WINDOW, || State::new(0), view)
    };
    rune::App::new(spec)
        // Without decorations, as the other apps open: the bench compositor offers no
        // xdg-decoration, so winit would draw its own grey bar above the content.
        .window_options(rune::WindowOptions { borderless: true, ..Default::default() }).init(move || State::new(count)).app_id(app_id).args(rune_args).run();
}

/// States to render headless with `-- --snap out.png --scene NAME` (debug builds).
#[allow(clippy::type_complexity)]
const SCENES: &[(&str, fn(&mut State))] = &[
    ("messages", |s| s.nav = spec::MESSAGES_ITEM),
    ("empty", |s| s.nav = 3),
    ("menu", |s| s.menu = true),
    ("live", |s| {
        s.live = true;
        s.tick = 5;
    }),
    ("compare", |s| {
        s.compare = true;
        s.segment = 2;
        s.shown[3] = false;
        s.sorted = true;
    }),
];

/// The live timer: while live is on, a tick every `LIVE_INTERVAL_MS` on the window clock.
fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    if !s.live {
        s.next_tick = None;
        return false;
    }
    let interval = spec::LIVE_INTERVAL_MS as f64 / 1000.0;
    let due = *s.next_tick.get_or_insert(clock + interval);
    let ticked = clock >= due;
    if ticked {
        s.tick += 1;
        s.next_tick = Some(clock + interval);
    }
    tx.wake_at(s.next_tick.unwrap_or(clock + interval));
    ticked
}

fn view(s: &State, _cx: &mut Cx<State>) -> El {
    let mut layer = Vec::new();
    let page = match spec::page(s.nav) {
        Page::Overview => overview(s),
        Page::Messages => messages(s),
        Page::Empty => empty(),
    };
    let content = col()
        .key("content")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .fill(c(spec::PAGE_BG))
        .scroll(ScrollSpec::default())
        .child(page);
    let main = col()
        .key("main")
        .grow(1.0)
        .h_full()
        .min_w(0.0)
        .child(topbar(s, &mut layer))
        .child(content);
    let body = row().key("body").w_full().h_full().fill(c(spec::PAGE_BG)).child(sidebar(s)).child(main);
    rune_kit::root(body, layer)
}

// ---- Sidebar ------------------------------------------------------------------------------

fn sidebar(s: &State) -> El {
    let brand = row()
        .key("brand")
        .h(spec::TOPBAR_HEIGHT)
        .pl(20.0)
        .gap(60.0 - 20.0 - spec::LOGO_SIZE)
        .center_y()
        .child(el().size(spec::LOGO_SIZE, spec::LOGO_SIZE).radius(spec::LOGO_RADIUS).fill(c(spec::LOGO)))
        .child(text(spec::APP_NAME).font(font(spec::TITLE_FONT, SEMIBOLD)).color(c(spec::PRIMARY_TEXT)));
    let nav = col()
        .key("nav")
        .pt(spec::NAV_TOP - spec::TOPBAR_HEIGHT)
        .px(spec::NAV_X)
        .gap(spec::NAV_STRIDE - spec::NAV_HEIGHT)
        .children(spec::NAV_ITEMS.iter().enumerate().map(|(i, label)| nav_item(i, label, i == s.nav)));
    let user = row()
        .key("user")
        .h(spec::WINDOW.1 - spec::USER_RULE_Y)
        .pl(20.0)
        .pt(20.0)
        .gap(64.0 - 20.0 - spec::USER_AVATAR)
        .items_start()
        .border_sides([1.0, 0.0, 0.0, 0.0], c(spec::SIDEBAR_RULE))
        .child(initials(spec::USER_INITIALS, spec::USER_AVATAR, spec::USER_COLOR, 13.0))
        .child(
            col()
                .h(spec::USER_AVATAR)
                .justify_center()
                .child(text(spec::USER_NAME).font(font(14.0, REGULAR)).color(c(spec::PRIMARY_TEXT)))
                .child(text(spec::USER_ROLE).font(font(12.0, REGULAR)).color(c(spec::SIDEBAR_MUTED))),
        );
    col()
        .key("sidebar")
        .w(spec::SIDEBAR_WIDTH)
        .h_full()
        .fill(c(spec::SIDEBAR_BG))
        .child(brand)
        .child(nav)
        .child(el().grow(1.0))
        .child(user)
}

fn nav_item(i: usize, label: &'static str, active: bool) -> El {
    let icon = el()
        .size(spec::NAV_ICON, spec::NAV_ICON)
        .radius(4.0)
        .fill(c(if active { spec::NAV_ICON_ACTIVE } else { spec::NAV_ICON_COLOR }));
    let mut item = row()
        .key(format!("nav{i}"))
        .role("button")
        .label(label)
        .w(spec::NAV_WIDTH)
        .h(spec::NAV_HEIGHT)
        .radius(spec::NAV_RADIUS)
        .pl(16.0)
        .pr(12.0)
        .gap(44.0 - 16.0 - spec::NAV_ICON)
        .center_y()
        .on_press(move |s: &mut State| s.nav = i)
        .child(icon)
        .child(
            text(label)
                .font(font(spec::FONT_SIZE, if active { SEMIBOLD } else { REGULAR }))
                .color(c(if active { spec::PRIMARY_TEXT } else { spec::SIDEBAR_TEXT })),
        );
    item = if active { item.fill(c(spec::NAV_ACTIVE)) } else { item.hover_fill(c(spec::NAV_HOVER)) };
    if i == spec::BADGE_ITEM {
        let badge = row()
            .h(20.0)
            .px(7.0)
            .radius(10.0)
            .fill(c(spec::BADGE_BG))
            .center()
            .child(text(spec::BADGE_COUNT.to_string()).font(font(12.0, SEMIBOLD)).color(c(spec::PRIMARY_TEXT)));
        item = item.child(el().grow(1.0)).child(badge);
    }
    item
}

/// A colored circle with white initials.
fn initials(t: &str, size: f32, color: u32, font_size: f32) -> El {
    row()
        .size(size, size)
        .radius(size / 2.0)
        .fill(c(color))
        .center()
        .child(text(t.to_owned()).font(font(font_size, SEMIBOLD)).color(c(spec::PRIMARY_TEXT)))
}

// ---- Top bar ------------------------------------------------------------------------------

fn topbar(s: &State, layer: &mut Vec<El>) -> El {
    let k = &s.k;
    let search = TextInput::new(&s.search)
        .placeholder(spec::SEARCH_PLACEHOLDER)
        .label(spec::SEARCH_PLACEHOLDER)
        .width(Some(spec::SEARCH_WIDTH))
        .height(spec::CONTROL_HEIGHT)
        .text_style(font(spec::FONT_SIZE, REGULAR))
        .on_edit(|s: &mut State| &mut s.search)
        .build(k)
        .fill(c(spec::INPUT_BG))
        .border(1.0, c(spec::INPUT_BORDER));
    let live = Switch::new(s.live)
        .label(spec::LIVE_LABEL)
        .hide_label()
        .on_toggle(|s: &mut State| {
            s.live = !s.live;
            s.tick = 0;
            s.next_tick = None;
        })
        .build(k);
    // The spinner's slot keeps its place while live is off.
    let mut spinner = el().key("spinner-slot").size(spec::SPINNER_SIZE, spec::SPINNER_SIZE);
    if s.live {
        spinner = spinner.child(
            el().key("spinner")
                .size(spec::SPINNER_SIZE, spec::SPINNER_SIZE)
                .radius(spec::SPINNER_RADIUS)
                .fill(c(spec::PRIMARY))
                .looping(LoopSpec::rotation(spec::SPINNER_PERIOD_MS as f64 / 1000.0)),
        );
    }
    let button = shadow(
        Button::new(spec::EXPORT_LABEL)
            .variant(ButtonVariant::Contrast)
            .on_press(|s: &mut State| s.menu = !s.menu)
            .build(k)
            .w(spec::EXPORT_WIDTH),
        spec::SHADOW_SMALL,
    );
    let mut menu = Menu::new("export")
        .trigger(button)
        .open(s.menu)
        .gutter(spec::MENU_Y - (spec::TOPBAR_HEIGHT + spec::CONTROL_HEIGHT) / 2.0)
        .min_width(spec::MENU_WIDTH)
        .surface_fill(c(spec::CARD_BG))
        .on_close(|s: &mut State| s.menu = false);
    for item in spec::MENU_ITEMS {
        menu = menu.item(MenuItem::new(item).on_select(|s: &mut State| s.menu = false));
    }
    let export = menu.build(k, layer);
    row()
        .key("topbar")
        .w_full()
        .h(spec::TOPBAR_HEIGHT)
        .pl(spec::TOPBAR_TITLE_X - spec::SIDEBAR_WIDTH)
        .pr(spec::WINDOW.0 - spec::TOPBAR_AVATAR_X - 36.0)
        .center_y()
        .fill(c(spec::TOPBAR_BG))
        .border_sides([0.0, 0.0, 1.0, 0.0], c(spec::RULE))
        .child(text(spec::NAV_ITEMS[s.nav]).font(font(spec::TITLE_FONT + 4.0, SEMIBOLD)).color(c(spec::TEXT)))
        .child(el().grow(1.0))
        .child(search)
        .child(row().ml(spec::LIVE_X - spec::SEARCH_X - spec::SEARCH_WIDTH).child(live))
        .child(spinner.ml(spec::SPINNER_X - spec::LIVE_X - spec::SWITCH_WIDTH))
        .child(row().ml(spec::EXPORT_X - spec::SPINNER_X - spec::SPINNER_SIZE).child(export))
        .child(
            initials(spec::USER_INITIALS, 36.0, spec::USER_COLOR, 13.0)
                .ml(spec::TOPBAR_AVATAR_X - spec::EXPORT_X - spec::EXPORT_WIDTH),
        )
}

// ---- Overview -----------------------------------------------------------------------------

fn overview(s: &State) -> El {
    col()
        .key("overview")
        .w_full()
        .padding(spec::CONTENT_PADDING)
        .gap(spec::GAP)
        .child(kpis(s))
        .child(
            row()
                .key("row2")
                .w_full()
                .h(spec::ROW2_HEIGHT)
                .gap(spec::GAP)
                .child(chart(s))
                .child(filters(s)),
        )
        .child(orders_card(s))
}

fn kpis(s: &State) -> El {
    let tick = if s.live { s.tick } else { 0 };
    row().key("kpis").w_full().h(spec::KPI_HEIGHT).gap(spec::GAP).children(spec::KPIS.iter().enumerate().map(|(i, kpi)| {
        let (bg, fg) = if kpi.up { (spec::UP_BG, spec::UP_TEXT) } else { (spec::DOWN_BG, spec::DOWN_TEXT) };
        let spark = row()
            .key("spark")
            .gap(spec::SPARK_STEP - spec::SPARK_BAR_WIDTH)
            .items_end()
            .pin(None, None, Some(spec::CARD_PADDING), Some(spec::KPI_HEIGHT - 92.0))
            .children(kpi.spark.iter().map(|h| el().size(spec::SPARK_BAR_WIDTH, *h).radius(2.0).fill(c(spec::SPARK))));
        let delta = row()
            .h(22.0)
            .px(8.0)
            .radius(11.0)
            .fill(c(bg))
            .center()
            .absolute(spec::CARD_PADDING, 78.0)
            .child(text(kpi.delta).font(font(12.0, SEMIBOLD)).color(c(fg)));
        card()
            .key(format!("kpi{i}"))
            .w(0.0)
            .grow(1.0)
            .h_full()
            .child(text(kpi.label).font(font(13.0, REGULAR)).color(c(spec::MUTED)).absolute(spec::CARD_PADDING, 18.0))
            .child(text(spec::kpi_value(i, tick)).font(font(24.0, BOLD)).color(c(spec::TEXT)).absolute(spec::CARD_PADDING, 40.0))
            .child(delta)
            .child(spark)
    }))
}

fn chart(s: &State) -> El {
    let plot_w = spec::CHART_SLOT * spec::CHART_BARS as f32;
    let plot_h = spec::PLOT_BOTTOM - spec::PLOT_TOP;
    let top = spec::KPI_HEIGHT + spec::CONTENT_PADDING + spec::TOPBAR_HEIGHT + spec::GAP;
    let mut plot = el().key("plot").absolute(spec::PLOT_X - 264.0, spec::PLOT_TOP - top).size(plot_w, plot_h);
    for (i, y) in spec::GRID_LINES.iter().enumerate() {
        plot = plot.child(el().key(format!("grid{i}")).absolute(0.0, y - spec::PLOT_TOP).size(plot_w, 1.0).fill(c(spec::GRID)));
    }
    let bar = |x: f32, w: f32, h: f32, color: u32| el().absolute(x, plot_h - h).size(w, h).corners([4.0, 4.0, 0.0, 0.0]).fill(c(color));
    for i in 0..spec::CHART_BARS {
        let x = i as f32 * spec::CHART_SLOT;
        let h = spec::bar_height(s.segment, i);
        if s.compare {
            plot = plot
                .child(bar(x + 3.0, 8.0, spec::previous_height(s.segment, i), spec::BAR_PREVIOUS).key(format!("prev{i}")))
                .child(bar(x + 13.0, 8.0, h, spec::BAR).key(format!("bar{i}")));
        } else {
            plot = plot.child(bar(x + 4.0, 17.0, h, spec::BAR).key(format!("bar{i}")));
        }
    }
    let segments = SegmentedControl::new(&spec::SEGMENTS, Some(s.segment))
        .label("Period")
        .width(Some(spec::SEGMENT_WIDTH * 3.0 + 4.0))
        .on_pick(|s: &mut State, i, _tx: &mut Tx| s.segment = i)
        .build(&s.k)
        .pin(None, Some(top_offset(232.0, top)), Some(spec::CARD_PADDING), None);
    card()
        .key("chart")
        .w(0.0)
        .grow(1.0)
        .h_full()
        .child(card_title(spec::CHART_TITLE).absolute(spec::CARD_PADDING, spec::CARD_PADDING))
        .child(segments)
        .child(plot)
}

/// A window y as an offset from the top of a card at window y `top`.
fn top_offset(y: f32, top: f32) -> f32 {
    y - top
}

fn card_title(t: &'static str) -> El {
    text(t).font(font(spec::TITLE_FONT, SEMIBOLD)).color(c(spec::TEXT))
}

fn filters(s: &State) -> El {
    let k = &s.k;
    let checks = col().key("checks").mt(spec::CHECK_TOP - 216.0 - spec::CARD_PADDING - 20.0).children(
        Status::ALL.iter().enumerate().map(|(i, status)| {
            row().h(spec::CHECK_STRIDE).center_y().child(
                Checkbox::new(s.shown[i])
                    .label(status.label())
                    .on_toggle(move |s: &mut State| s.shown[i] = !s.shown[i])
                    .build(k),
            )
        }),
    );
    let compare = row()
        .key("compare")
        .h(28.0)
        .mt(spec::COMPARE_Y - spec::CHECK_TOP - 4.0 * spec::CHECK_STRIDE)
        .center_y()
        .justify_between()
        .child(text(spec::COMPARE_LABEL).font(font(spec::FONT_SIZE, REGULAR)).color(c(spec::TEXT)))
        .child(
            Switch::new(s.compare)
                .label(spec::COMPARE_LABEL)
                .hide_label()
                .on_toggle(|s: &mut State| s.compare = !s.compare)
                .build(k),
        );
    let buttons = row()
        .key("buttons")
        .justify_end()
        .gap(spec::APPLY_X - spec::RESET_X - spec::BUTTON_WIDTH)
        .child(
            Button::new(spec::RESET_LABEL)
                .variant(ButtonVariant::Outline)
                .on_press(|s: &mut State| s.reset())
                .build(k)
                .w(spec::BUTTON_WIDTH),
        )
        .child(shadow(
            Button::new(spec::APPLY_LABEL).variant(ButtonVariant::Contrast).build(k).w(spec::BUTTON_WIDTH),
            spec::SHADOW_SMALL,
        ));
    card()
        .key("filters")
        .w(spec::FILTERS_WIDTH)
        .h_full()
        .padding(spec::CARD_PADDING)
        .child(card_title(spec::FILTERS_TITLE))
        .child(checks)
        .child(compare)
        .child(el().grow(1.0))
        .child(buttons)
}

fn orders_card(s: &State) -> El {
    let shown: Vec<Order> =
        s.orders.iter().filter(|o| spec::visible(o, &s.shown, &s.search.text)).cloned().collect();
    let rows = spec::arranged(shown, s.sorted)
        .iter()
        .map(|o| orders::order_row(o, &s.k).key(format!("order{}", o.number)))
        .collect::<Vec<_>>();
    card()
        .key("orders")
        .w_full()
        .clip_rounded(spec::CARD_RADIUS)
        .child(orders::header(s.sorted, |s: &mut State| s.sorted = !s.sorted).corners([spec::CARD_RADIUS, spec::CARD_RADIUS, 0.0, 0.0]))
        .child(col().key("rows").w_full().children(rows))
}

// ---- Messages and empty pages -------------------------------------------------------------

fn messages(s: &State) -> El {
    col()
        .key("messages")
        .w_full()
        .padding(spec::CONTENT_PADDING)
        .gap(spec::MESSAGE_GAP)
        .children(s.messages.iter().enumerate().map(|(i, m)| message(i, m)))
}

fn message(i: usize, m: &Message) -> El {
    let (py, px) = spec::MESSAGE_PADDING;
    let head = row()
        .h(spec::MESSAGE_LINE)
        .gap(8.0)
        .center_y()
        .child(text(m.author.clone()).font(font(spec::FONT_SIZE, SEMIBOLD)).color(c(spec::TEXT)))
        .child(text(m.time.clone()).font(font(13.0, REGULAR)).color(c(spec::MUTED)));
    let body = text(m.body.clone())
        .font(rune::TextStyle { line_height: spec::MESSAGE_LINE, ..font(spec::FONT_SIZE, REGULAR) })
        .color(c(spec::TEXT))
        .wrap()
        .w_full();
    card()
        .key(format!("message{i}"))
        .w_full()
        .py(py)
        .px(px)
        .child(
            row()
                .w_full()
                .gap(spec::MESSAGE_TEXT_X - px - spec::MESSAGE_AVATAR)
                .items_start()
                .child(initials(&m.initials, spec::MESSAGE_AVATAR, m.avatar, 13.0))
                .child(col().grow(1.0).w(0.0).min_w(0.0).child(head).child(body)),
        )
}

fn empty() -> El {
    col()
        .key("empty")
        .w_full()
        .pt(spec::EMPTY_TOP)
        .items_center()
        .child(text(spec::EMPTY_LABEL).font(font(spec::FONT_SIZE, REGULAR)).color(c(spec::MUTED)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    fn runtime(count: usize) -> Runtime<State> {
        let mut rt = Runtime::new(State::new(count), view, spec::WINDOW, Env::new(false, 1.0));
        rt.frame(0.0);
        rt
    }

    fn press(rt: &mut Runtime<State>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no {key}"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..120 {
            rt.frame(1.0 / 60.0);
        }
    }

    fn rect(rt: &Runtime<State>, key: &str) -> [f32; 4] {
        rt.elements().into_iter().find(|e| e.key.as_deref() == Some(key)).unwrap_or_else(|| panic!("no {key}")).rect
    }

    #[test]
    fn the_layout_follows_the_spec() {
        let rt = runtime(5);
        assert_eq!(rect(&rt, "nav0"), [12.0, 80.0, 216.0, 40.0]);
        assert_eq!(rect(&rt, "kpi1"), [516.0, 88.0, 236.0, 112.0]);
        assert_eq!(rect(&rt, "chart"), [264.0, 216.0, 640.0, 320.0]);
        assert_eq!(rect(&rt, "filters"), [920.0, 216.0, 336.0, 320.0]);
        assert_eq!(rect(&rt, "plot"), [284.0, 288.0, 600.0, 228.0]);
        assert_eq!(rect(&rt, "export-trigger"), [1100.0, 14.0, 96.0, 36.0]);
        assert_eq!(rect(&rt, "header"), [264.0, 552.0, 992.0, 44.0]);
        assert_eq!(rect(&rt, "order10201"), [264.0, 648.0, 992.0, 52.0]);
        assert_eq!(rect(&rt, "sort"), [264.0 + spec::SORT_X, 552.0, spec::SORT_WIDTH, 44.0]);
    }

    #[test]
    fn nav_items_switch_the_page() {
        let mut rt = runtime(5);
        press(&mut rt, "nav6");
        assert_eq!(rt.state.nav, spec::MESSAGES_ITEM);
        assert!(rt.find("message4").is_some());
        press(&mut rt, "nav3");
        assert!(rt.find("empty").is_some() && rt.find("message0").is_none());
        press(&mut rt, "nav0");
        assert!(rt.find("orders").is_some());
    }

    #[test]
    fn the_amount_title_sorts_the_orders() {
        let mut rt = runtime(50);
        press(&mut rt, "sort");
        assert!(rt.state.sorted);
        let first = spec::arranged(spec::orders(50), true)[0].number;
        assert_eq!(rect(&rt, &format!("order{first}"))[1], 596.0);
        press(&mut rt, "sort");
        assert_eq!(rect(&rt, "order10200")[1], 596.0);
    }

    #[test]
    fn the_export_menu_opens_and_closes() {
        let mut rt = runtime(5);
        press(&mut rt, "export-trigger");
        assert!(rt.state.menu);
        assert_eq!(rect(&rt, "export-menu"), [1100.0, 54.0, 160.0, 116.0]);
        press(&mut rt, "export-item1");
        assert!(!rt.state.menu && rt.find("export-menu").is_none());
    }

    #[test]
    fn filters_and_search_hide_orders_and_reset_brings_them_back() {
        let mut rt = runtime(8);
        rt.update(|s, _| s.shown[3] = false);
        rt.frame(1.0 / 60.0);
        assert!(rt.find("order10201").is_none() && rt.find("order10202").is_some());
        rt.update(|s, _| s.search = TextEdit::new("zzz"));
        rt.frame(1.0 / 60.0);
        assert!(rt.find("order10202").is_none());
        let (x, y) = (spec::RESET_X + 50.0, spec::BUTTONS_Y + 18.0);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.shown, [true; 4]);
        assert!(rt.state.search.text.is_empty());
        assert!(rt.find("order10201").is_some());
    }

    #[test]
    fn the_live_switch_ticks_every_interval() {
        let mut rt = runtime(5);
        let (x, y) = (spec::LIVE_X + 20.0, spec::LIVE_Y + 11.0);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert!(rt.state.live);
        assert!(rt.find("spinner").is_some());
        let mut tx = Tx::default();
        let mut s = State::new(1);
        s.live = true;
        assert!(!poll(&mut s, 1.0, &mut tx));
        assert!(!poll(&mut s, 1.05, &mut tx));
        assert!(poll(&mut s, 1.1, &mut tx));
        assert_eq!(s.tick, 1);
    }
}
