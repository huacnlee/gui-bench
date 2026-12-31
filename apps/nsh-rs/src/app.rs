//! The `app` scenario in NSH's Rust API, part for part the TSX app (`apps/nsh/src/Dashboard.tsx`):
//! one signal per value, `each` for the rows (no virtualization: every order is an element), and
//! the same Tailwind values the TSX app spells as styles.

use std::time::Duration;

use nsh_base::{button, checkbox, input, menu, menu_item, switch};
use nsh_core::{
    desktop::{WindowAttributes, WindowFrameStyle},
    element::desktop::window as app_window,
    prelude::*,
};

use crate::data::{self, Message, Order, Page, Status};

const SHADOW_CARD: &str = "shadow-[0_4px_12px_rgba(17,24,39,0.10)]";
const SHADOW_SMALL: &str = "shadow-[0_1px_3px_rgba(17,24,39,0.25)]";
const CARD: &str = "bg-white rounded-[12px] shadow-[0_4px_12px_rgba(17,24,39,0.10)]";
const LIVE_INTERVAL: Duration = Duration::from_millis(100);

fn cls(class: impl Into<String>) -> Option<SharedString> {
    Some(SharedString::from(class.into()))
}

fn v(class: &str) -> View {
    view().app_class(cls(class))
}

fn t(content: impl IntoReactive<SharedString>, class: &str) -> Text {
    text(content).app_class(cls(class))
}

/// What the user changed: the filters, the search, the sorting and the live timer.
#[derive(Clone, Copy)]
struct State {
    active: Signal<usize>,
    query: Signal<String>,
    shown: Signal<[bool; 4]>,
    sorted: Signal<bool>,
    compare: Signal<bool>,
    segment: Signal<usize>,
    live: Signal<bool>,
    tick: Signal<u64>,
}

#[component]
pub fn App() -> impl IntoElement {
    app_window()
        .id("main")
        .title("gui-bench app")
        .default_size(size(px(1280.0), px(800.0)))
        .attributes({
            let mut attributes = WindowAttributes::default();
            attributes.frame = Some(WindowFrameStyle::None);
            attributes
        })
        .content(|| if data::list() { order_list().into_element() } else { dashboard().into_element() })
}

fn dashboard() -> impl IntoElement {
    let s = State {
        active: signal(0),
        query: signal(String::new()),
        shown: signal([true; 4]),
        sorted: signal(false),
        compare: signal(false),
        segment: signal(0),
        live: signal(false),
        tick: signal(0),
    };
    let count = data::rows();
    let orders: Vec<Order> = data::orders(count);
    let messages: Vec<(usize, Message)> = data::messages(count).into_iter().enumerate().collect();
    let page = move || data::page(s.active.get());
    v("flex-1 flex-row bg-[#f3f4f6]")
        .child(sidebar(s))
        .child(
            v("flex-1 min-w-0")
                .child(topbar(s))
                .child(when(move || page() == Page::Overview, move || {
                    scroll().flex_1().child(
                        v("p-[24px] gap-[16px]")
                            .child(kpis(s))
                            .child(v("flex-row gap-[16px] h-[320px]").child(chart(s)).child(filters(s)))
                            .child(orders_card(s, orders.clone())),
                    )
                }))
                .child(when(move || page() == Page::Messages, move || {
                    let messages = messages.clone();
                    scroll().flex_1().child(v("p-[24px] gap-[12px]").child(each(
                        move || messages.clone(),
                        |m: &(usize, Message)| m.0,
                        |m, _| message_card(m.get_untracked().1),
                    )))
                }))
                .child(when(move || page() == Page::Empty, || {
                    scroll()
                        .flex_1()
                        .child(v("pt-[72px] items-center").child(t("Nothing here yet", "text-[14px] text-[#6b7280]")))
                })),
        )
}

// ---- Sidebar ----------------------------------------------------------------------------------

fn sidebar(s: State) -> impl IntoElement {
    v("w-[240px] bg-[#111827]")
        .child(
            v("h-[80px] flex-row pl-[20px] pt-[18px] gap-[12px]")
                .child(v("w-[28px] h-[28px] rounded-[8px] bg-[#6366f1]"))
                .child(t("Acme Analytics", "text-[16px] leading-[28px] font-bold text-white")),
        )
        .child(v("px-[12px] gap-[4px]").child(each(
            || (0..data::NAV_ITEMS.len()).collect::<Vec<_>>(),
            |i: &usize| *i,
            move |i, _| nav_item(s, i.get_untracked()),
        )))
        .child(v("flex-1"))
        .child(
            v("h-[80px] border-t border-[#1f2937] flex-row pl-[20px] pt-[19px] gap-[12px]")
                .child(
                    v("w-[32px] h-[32px] rounded-[16px] bg-[#f59e0b] items-center justify-center")
                        .child(t("AL", "text-[12px] font-semibold text-white")),
                )
                .child(
                    v("")
                        .child(t("Ada Lovelace", "text-[14px] leading-[18px] text-white"))
                        .child(t("Admin", "text-[12px] leading-[16px] text-[#9ca3af]")),
                ),
        )
}

fn nav_item(s: State, index: usize) -> impl IntoElement {
    let active = move || s.active.get() == index;
    view()
        .role(nsh_core::AccessibilityRole::Button)
        .on_press(move || s.active.set(index))
        .app_class(Prop::bind(move || {
            cls(if active() {
                "h-[40px] rounded-[8px] flex-row items-center pl-[16px] gap-[12px] bg-[#1f2937]"
            } else {
                "h-[40px] rounded-[8px] flex-row items-center pl-[16px] gap-[12px] hover:bg-[#374151]"
            })
        }))
        .child(view().app_class(Prop::bind(move || {
            cls(if active() {
                "w-[16px] h-[16px] rounded-[4px] bg-[#818cf8]"
            } else {
                "w-[16px] h-[16px] rounded-[4px] bg-[#4b5563]"
            })
        })))
        .child(text(data::NAV_ITEMS[index]).app_class(Prop::bind(move || {
            cls(if active() {
                "flex-1 text-[14px] text-white"
            } else {
                "flex-1 text-[14px] text-[#d1d5db]"
            })
        })))
        .child(when(move || index == data::BADGE_ITEM, || {
            v("h-[20px] rounded-[10px] px-[7px] mr-[12px] bg-[#ef4444] justify-center")
                .child(t(data::BADGE_COUNT.to_string(), "text-[12px] font-semibold text-white"))
        }))
}

// ---- Top bar ----------------------------------------------------------------------------------

fn topbar(s: State) -> impl IntoElement {
    // The live timer: while on, a tick every 100 ms.
    effect(move || {
        if !s.live.get() {
            s.tick.set(0);
            return;
        }
        let timer = set_interval(LIVE_INTERVAL, move || s.tick.update(|t| *t += 1));
        cleanup(move || timer.cancel());
    });
    v("h-[64px] flex-row items-start pt-[14px] px-[24px] border-b border-[#e5e7eb] bg-white")
        .child(text(move || data::NAV_ITEMS[s.active.get()].to_owned()).app_class(cls(
            "flex-1 min-w-0 text-[20px] font-semibold leading-[36px] text-[#111827]",
        )))
        .child(
            input()
                .value(move || s.query.get())
                .on_change(move |value: &str| s.query.set(value.to_owned()))
                .placeholder("Search customers")
                .app_class(cls(
                    "w-[280px] h-[36px] px-[12px] border border-[#d1d5db] rounded-[8px] bg-[#f9fafb] text-[#111827] text-[14px] focus:border-[#4f46e5]",
                )),
        )
        .child(v("ml-[20px] mt-[7px]").child(bench_switch(s.live, "Live updates")))
        .child(v("w-[24px] h-[24px] ml-[24px] mt-[6px]").child(when(move || s.live.get(), || {
            v("w-[24px] h-[24px] rounded-[6px] bg-[#4f46e5] animate-spin")
        })))
        .child(v("ml-[36px] mr-[24px]").child(export_menu()))
        .child(
            v("w-[36px] h-[36px] rounded-[18px] bg-[#f59e0b] items-center justify-center")
                .child(t("AL", "text-[13px] font-semibold text-white")),
        )
}

fn export_menu() -> impl IntoElement {
    let items = ["Export CSV", "Export PDF", "Print"];
    items.into_iter().fold(
        menu()
            .placement(Placement::Bottom)
            .align(Align::Start)
            .offset(px(4.0))
            .popup_class(cls(format!(
                "w-[160px] p-[4px] bg-white rounded-[8px] border border-[#e5e7eb] {SHADOW_CARD}"
            )))
            .trigger(
                view()
                    .role(nsh_core::AccessibilityRole::Button)
                    .app_class(cls(format!(
                        "w-[96px] h-[36px] rounded-[8px] bg-[#4f46e5] {SHADOW_SMALL} items-center justify-center"
                    )))
                    .child(t("Export", "text-[14px] font-semibold text-white")),
            ),
        |menu, label| {
            menu.child(
                menu_item()
                    .app_class(cls(
                        "h-[36px] pl-[12px] rounded-[6px] justify-center hover:bg-[#f3f4f6] focus:bg-[#f3f4f6]",
                    ))
                    .child(t(label, "text-[14px] text-[#111827]")),
            )
        },
    )
}

/// NSH's switch, styled to the spec: 40x22, radius 11, an 18 px knob.
fn bench_switch(on: Signal<bool>, label: &'static str) -> impl IntoElement {
    switch()
        .checked(move || on.get())
        .on_change(move |&checked: &bool| on.set(checked))
        .accessibility_label(label)
        .track_class(cls("w-[40px] h-[22px] rounded-[11px] p-[2px] bg-[#d1d5db] checked:bg-[#4f46e5]"))
        .thumb_class(cls(format!(
            "w-[18px] h-[18px] rounded-[9px] bg-white {SHADOW_SMALL} checked:translate-x-[18px]"
        )))
}

// ---- Metric cards -----------------------------------------------------------------------------

fn kpis(s: State) -> impl IntoElement {
    data::KPIS.iter().enumerate().fold(v("flex-row gap-[16px] h-[112px]"), |row, (k, kpi)| {
        let (bg, fg) = if kpi.up { ("#dcfce7", "#166534") } else { ("#fee2e2", "#991b1b") };
        row.child(
            v(&format!("{CARD} flex-1 min-w-0 pl-[20px] pt-[18px]"))
                .child(t(kpi.label, "text-[13px] leading-[16px] text-[#6b7280]"))
                .child(text(move || data::kpi_value(k, s.tick.get())).app_class(cls(
                    "mt-[6px] text-[24px] leading-[30px] font-bold text-[#111827]",
                )))
                .child(
                    v(&format!("mt-[8px] self-start h-[22px] rounded-[11px] px-[8px] justify-center bg-[{bg}]"))
                        .child(t(kpi.delta, &format!("text-[12px] font-semibold text-[{fg}]"))),
                )
                .child(kpi.spark.iter().fold(
                    v("absolute right-[20px] top-0 h-[92px] flex-row items-end gap-[3px]"),
                    |spark, h| spark.child(v(&format!("w-[6px] h-[{h}px] rounded-[2px] bg-[#c7d2fe]"))),
                )),
        )
    })
}

// ---- Chart ------------------------------------------------------------------------------------

fn chart(s: State) -> impl IntoElement {
    let segments = data::SEGMENTS.iter().enumerate().fold(
        v("absolute right-[20px] top-[16px] flex-row p-[2px] rounded-[8px] bg-[#f3f4f6]"),
        |row, (i, label)| {
            let selected = move || s.segment.get() == i;
            row.child(
                button()
                    .on_press(move || s.segment.set(i))
                    .app_class(Prop::bind(move || {
                        cls(if selected() {
                            format!("w-[64px] h-[28px] rounded-[6px] items-center justify-center bg-white {SHADOW_SMALL}")
                        } else {
                            "w-[64px] h-[28px] rounded-[6px] items-center justify-center".to_owned()
                        })
                    }))
                    .child(text(*label).app_class(Prop::bind(move || {
                        cls(if selected() {
                            "text-[13px] font-semibold text-[#111827]"
                        } else {
                            "text-[13px] font-semibold text-[#6b7280]"
                        })
                    }))),
            )
        },
    );
    let grid = [12, 66, 120, 174].into_iter().fold(
        v("absolute left-[20px] top-[72px] w-[600px] h-[228px]"),
        |plot, y| plot.child(v(&format!("absolute left-0 right-0 top-[{y}px] h-[1px] bg-[#eef0f3]"))),
    );
    let bars = (0..data::CHART_BARS).fold(v("flex-row h-[228px] items-end"), |row, i| {
        let bar = move |ml: u32, w: u32, h: f32, color: &str| {
            format!("ml-[{ml}px] w-[{w}px] h-[{h}px] rounded-t-[4px] bg-[{color}]")
        };
        row.child(
            v("w-[25px] h-[228px] flex-row items-end")
                .child(when(move || !s.compare.get(), move || {
                    view().app_class(Prop::bind(move || {
                        cls(bar(4, 17, data::bar_height(s.segment.get(), i), "#6366f1"))
                    }))
                }))
                .child(when(move || s.compare.get(), move || {
                    [
                        view().app_class(Prop::bind(move || {
                            cls(bar(3, 8, data::previous_height(s.segment.get(), i), "#c7d2fe"))
                        })),
                        view().app_class(Prop::bind(move || {
                            cls(bar(2, 8, data::bar_height(s.segment.get(), i), "#6366f1"))
                        })),
                    ]
                })),
        )
    });
    v(&format!("{CARD} flex-1 min-w-0"))
        .child(t("Revenue", "absolute left-[20px] top-[20px] text-[16px] leading-[20px] font-semibold text-[#111827]"))
        .child(segments)
        .child(grid.child(bars))
}

// ---- Filters ----------------------------------------------------------------------------------

fn filters(s: State) -> impl IntoElement {
    let reset = move || {
        batch(|| {
            s.shown.set([true; 4]);
            s.compare.set(false);
            s.segment.set(0);
            s.query.set(String::new());
        })
    };
    let boxes = Status::ALL.iter().enumerate().fold(v("mt-[16px]"), |list, (k, status)| {
        let checked = move || s.shown.with(|shown| shown[k]);
        list.child(
            v("h-[32px] flex-row items-center gap-[10px]")
                .child(
                    checkbox()
                        .checked(checked)
                        .on_change(move |&on: &bool| s.shown.update(|shown| shown[k] = on))
                        .accessibility_label(status.label())
                        .app_class(cls(
                            "w-[18px] h-[18px] rounded-[4px] border border-[#d1d5db] bg-white items-center justify-center checked:bg-[#4f46e5] checked:border-[#4f46e5]",
                        ))
                        .child(when(checked, || t("✓", "text-[12px] leading-[14px] font-bold text-white"))),
                )
                .child(t(status.label(), "text-[14px] text-[#111827]")),
        )
    });
    v(&format!("{CARD} w-[336px] p-[20px]"))
        .child(t("Filters", "text-[16px] leading-[20px] font-semibold text-[#111827]"))
        .child(boxes)
        .child(
            v("mt-[12px] h-[28px] flex-row items-center")
                .child(t("Compare to previous period", "flex-1 text-[14px] text-[#111827]"))
                .child(bench_switch(s.compare, "Compare to previous period")),
        )
        .child(
            v("mt-[40px] flex-row justify-end gap-[12px]")
                .child(
                    button()
                        .on_press(reset)
                        .app_class(cls(
                            "w-[100px] h-[36px] rounded-[8px] border border-[#d1d5db] bg-white items-center justify-center",
                        ))
                        .child(t("Reset", "text-[14px] font-semibold text-[#111827]")),
                )
                .child(
                    button()
                        .on_press(|| {})
                        .app_class(cls(format!(
                            "w-[100px] h-[36px] rounded-[8px] bg-[#4f46e5] {SHADOW_SMALL} items-center justify-center"
                        )))
                        .child(t("Apply", "text-[14px] font-semibold text-white")),
                ),
        )
}

// ---- Orders -----------------------------------------------------------------------------------

const HEAD: &str = "text-[12px] font-semibold text-[#6b7280]";

fn orders_head(s: State) -> impl IntoElement {
    orders_head_in(s, "rounded-t-[12px]")
}

fn orders_head_flat(s: State) -> impl IntoElement {
    orders_head_in(s, "")
}

fn orders_head_in(s: State, radius: &str) -> impl IntoElement {
    v(&format!("h-[44px] flex-row items-center pl-[24px] pr-[24px] bg-[#f9fafb] border-b border-[#e5e7eb] {radius}"))
        .child(t("ORDER", &format!("{HEAD} w-[116px]")))
        .child(t("CUSTOMER", &format!("{HEAD} w-[300px]")))
        .child(t("STATUS", &format!("{HEAD} w-[160px]")))
        .child(t("PROGRESS", &format!("{HEAD} flex-1")))
        .child(
            view()
                .role(nsh_core::AccessibilityRole::Button)
                .on_press(move || s.sorted.update(|on| *on = !*on))
                .app_class(cls("w-[120px] self-stretch items-end justify-center"))
                .child(text("AMOUNT").app_class(Prop::bind(move || {
                    cls(if s.sorted.get() {
                        "text-[12px] font-semibold text-[#4f46e5]"
                    } else {
                        HEAD
                    })
                }))),
        )
}

fn orders_card(s: State, orders: Vec<Order>) -> impl IntoElement {
    let arranged = computed(move || {
        let query = s.query.get().to_lowercase();
        let shown = s.shown.get();
        let passing: Vec<Order> = orders
            .iter()
            .filter(|o| data::visible(o, &shown, &query))
            .cloned()
            .collect();
        data::arranged(passing, s.sorted.get())
    });
    v(CARD).child(orders_head(s)).child(each(
        move || arranged.get(),
        |o: &Order| o.number,
        |o, _| order_row(o.get_untracked()),
    ))
}

/// The `list` scenario, as `apps/nsh/src/OrderList.tsx`: the orders header over the full width,
/// then NSH's virtual list of `rows` orders. A row's order is made from its index when the row
/// comes into view, as `list_order` and `order` of the spec do; a recycled cell rebuilds its row.
fn order_list() -> impl IntoElement {
    let s = State {
        active: signal(0),
        query: signal(String::new()),
        shown: signal([true; 4]),
        sorted: signal(false),
        compare: signal(false),
        segment: signal(0),
        live: signal(false),
        tick: signal(0),
    };
    let count = data::rows();
    let indices = computed(move || data::list_order(count, s.sorted.get()));
    v("flex-1 bg-white").child(orders_head_flat(s)).child(
        list(count, move |at| {
            dynamic(move || order_row(data::order(indices.with(|i| i[at.index()]) as usize)))
        })
        .key_at(move |i| indices.with(|v| v[i]))
        .app_class(cls("flex-1")),
    )
}

fn order_row(order: Order) -> impl IntoElement {
    // The rows use typed style calls, not class strings: a class per row value (`w-[37px]`)
    // would be parsed for every row.
    let (bg, fg) = order.status.colors();
    let progress = 120.0 * order.progress as f32 / 100.0;
    let label = |content: SharedString, color: u32| {
        text(content).text_size(px(14.0)).text_color(rgb(color))
    };
    view()
        .h(px(52.0))
        .flex_row()
        .items_center()
        .pl(px(24.0))
        .pr(px(24.0))
        .border_b_1()
        .border_b_color(rgb(0xf3f4f6))
        .bg(rgb(0xffffff))
        .hover(|s| s.bg(rgb(0xeef2ff)))
        .child(label(order.number_text().into(), 0x6b7280).w(px(116.0)))
        .child(
            view()
                .w(px(300.0))
                .flex_row()
                .items_center()
                .gap(px(12.0))
                .child(
                    view()
                        .w(px(28.0))
                        .h(px(28.0))
                        .rounded(px(14.0))
                        .bg(rgb(order.avatar))
                        .items_center()
                        .justify_center()
                        .child(
                            text(SharedString::from(order.initials.clone()))
                                .text_size(px(11.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(0xffffff)),
                        ),
                )
                .child(label(order.customer.clone().into(), 0x111827)),
        )
        .child(
            view().w(px(160.0)).flex_row().child(
                view()
                    .h(px(22.0))
                    .rounded(px(11.0))
                    .px(px(10.0))
                    .justify_center()
                    .bg(rgb(bg))
                    .child(
                        text(order.status.label())
                            .text_size(px(12.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(fg)),
                    ),
            ),
        )
        .child(
            view().flex_1().min_w(px(0.0)).child(
                view()
                    .w(px(120.0))
                    .h(px(6.0))
                    .rounded(px(3.0))
                    .bg(rgb(0xe5e7eb))
                    .child(view().w(px(progress)).h(px(6.0)).rounded(px(3.0)).bg(rgb(0x4f46e5))),
            ),
        )
        .child(
            label(order.amount().into(), 0x111827)
                .w(px(120.0))
                .text_right()
                .font_weight(FontWeight::SEMIBOLD),
        )
}

// ---- Messages ---------------------------------------------------------------------------------

fn message_card(m: Message) -> impl IntoElement {
    let line = |content: String, size: f32, color: u32| {
        text(SharedString::from(content))
            .text_size(px(size))
            .line_height(px(20.0))
            .text_color(rgb(color))
    };
    view()
        .bg(rgb(0xffffff))
        .rounded(px(12.0))
        .app_class(cls(SHADOW_CARD))
        .flex_row()
        .py(px(16.0))
        .px(px(20.0))
        .child(
            view()
                .w(px(36.0))
                .h(px(36.0))
                .rounded(px(18.0))
                .bg(rgb(m.avatar))
                .items_center()
                .justify_center()
                .child(
                    text(SharedString::from(m.initials))
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(0xffffff)),
                ),
        )
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .ml(px(12.0))
                .child(
                    view()
                        .flex_row()
                        .gap(px(8.0))
                        .h(px(20.0))
                        .items_center()
                        .child(line(m.author, 14.0, 0x111827).font_weight(FontWeight::SEMIBOLD))
                        .child(line(m.time, 13.0, 0x6b7280)),
                )
                .child(line(m.body, 14.0, 0x111827)),
        )
}
