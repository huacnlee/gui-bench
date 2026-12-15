use super::*;
use std::time::Duration;

const SPINNER_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg"
    viewBox="0 0 24 24">
    <rect width="24" height="24" rx="6" fill="#4f46e5"/>
</svg>"##;

pub struct App {
    nav: usize,
    search: String,
    sorted: bool,
    compare: bool,
    shown: [bool; 4],
    segment: usize,
    menu: bool,
    live: bool,
    since: Option<Duration>,
    orders: Vec<Order>,
    messages: Vec<Message>,
}

fn shadow() -> plico::Elevation {
    let s = SHADOW_CARD;
    plico::Elevation {
        ambient: None,
        contact: Some(plico::BoxShadow {
            offset_x: s.x,
            offset_y: s.y,
            blur: s.blur,
            spread: 0.,
            opacity: s.alpha,
            color: rgb(s.color),
        }),
    }
}

impl TreeView for App {
    fn theme(&self) -> Theme {
        let mut t = Theme::light();
        t.accent = PRIMARY;
        t
    }

    #[component]
    fn show(&mut self, ui: &mut Ui<'_>) {
        row().size_full().background(rgb(PAGE_BG)).show(ui, |ui| {
            self.sidebar(ui);
            column()
                .width(0.)
                .min_width(0.)
                .grow(1.)
                .height_full()
                .show(ui, |ui| {
                    self.topbar(ui);
                    scroll()
                        .key(self.nav)
                        .width_full()
                        .height(0.)
                        .grow(1.)
                        .min_height(0.)
                        .show(ui, |ui| {
                            column()
                                .width_full()
                                .padding(CONTENT_PADDING)
                                .gap(if self.nav == MESSAGES_ITEM {
                                    MESSAGE_GAP
                                } else {
                                    GAP
                                })
                                .show(ui, |ui| match page(self.nav) {
                                    Page::Overview => self.overview(ui),
                                    Page::Messages => self.inbox(ui),
                                    Page::Empty => {
                                        row()
                                            .width_full()
                                            .padding_top(48.)
                                            .justify(Justify::Center)
                                            .show(ui, |ui| {
                                                text(EMPTY_LABEL).color(rgb(MUTED)).show(ui)
                                            });
                                    }
                                });
                        });
                });
        });
    }
}

impl App {
    pub fn new(count: usize) -> Self {
        Self {
            nav: 0,
            search: String::new(),
            sorted: false,
            compare: false,
            shown: [true; 4],
            segment: 0,
            menu: false,
            live: false,
            since: None,
            orders: orders(count),
            messages: messages(count),
        }
    }

    #[component]
    fn sidebar(&mut self, ui: &mut Ui<'_>) {
        column()
            .width(SIDEBAR_WIDTH)
            .shrink(0.)
            .height_full()
            .background(rgb(SIDEBAR_BG))
            .show(ui, |ui| {
                row()
                    .absolute(20., 18.)
                    .align(Align::Center)
                    .gap(12.)
                    .show(ui, |ui| {
                        box_()
                            .size(LOGO_SIZE, LOGO_SIZE)
                            .radius(LOGO_RADIUS)
                            .background(rgb(LOGO))
                            .show(ui);
                        text(APP_NAME)
                            .font_size(18.)
                            .weight(700)
                            .color(rgb(CARD_BG))
                            .show(ui);
                    });
                for (i, name) in NAV_ITEMS.into_iter().enumerate() {
                    let active = self.nav == i;
                    if button_base(name)
                        .key(i)
                        .absolute(NAV_X, NAV_TOP + NAV_STRIDE * i as f32)
                        .size(NAV_WIDTH, NAV_HEIGHT)
                        .radius(NAV_RADIUS)
                        .background(rgb(if active { NAV_ACTIVE } else { SIDEBAR_BG }))
                        .hover_background(rgb(NAV_HOVER))
                        .align(Align::Center)
                        .justify(Justify::Start)
                        .padding_left(16.)
                        .gap(12.)
                        .show_children(ui, |ui| {
                            box_()
                                .size(NAV_ICON, NAV_ICON)
                                .radius(4.)
                                .background(rgb(if active {
                                    NAV_ICON_ACTIVE
                                } else {
                                    NAV_ICON_COLOR
                                }))
                                .show(ui);
                            text(name)
                                .font_size(14.)
                                .color(rgb(if active { CARD_BG } else { SIDEBAR_TEXT }))
                                .show(ui);
                            if i == BADGE_ITEM {
                                row()
                                    .absolute_right(12., 10.)
                                    .height(20.)
                                    .padding_x(7.)
                                    .radius(10.)
                                    .align(Align::Center)
                                    .background(rgb(BADGE_BG))
                                    .show(ui, |ui| {
                                        text(BADGE_COUNT.to_string())
                                            .font_size(12.)
                                            .color(rgb(CARD_BG))
                                            .show(ui)
                                    });
                            }
                        })
                        .response
                        .clicked()
                    {
                        self.nav = i;
                        ui.request_rebuild();
                    }
                }
                row()
                    .absolute_bottom_right(0., 0.)
                    .width_full()
                    .height(80.)
                    .padding_left(20.)
                    .align(Align::Center)
                    .gap(12.)
                    .show(ui, |ui| {
                        box_()
                            .absolute(0., 0.)
                            .width_full()
                            .height(1.)
                            .background(rgb(SIDEBAR_RULE))
                            .show(ui);
                        avatar(ui, USER_INITIALS, USER_COLOR, USER_AVATAR);
                        column().show(ui, |ui| {
                            text(USER_NAME)
                                .font_size(14.)
                                .weight(600)
                                .color(rgb(CARD_BG))
                                .show(ui);
                            text(USER_ROLE)
                                .font_size(12.)
                                .color(rgb(SIDEBAR_MUTED))
                                .show(ui);
                        });
                    });
            });
    }

    #[component]
    fn topbar(&mut self, ui: &mut Ui<'_>) {
        row()
            .width_full()
            .height(TOPBAR_HEIGHT)
            .shrink(0.)
            .background(rgb(TOPBAR_BG))
            .align(Align::Center)
            .padding_left(24.)
            .show(ui, |ui| {
                box_()
                    .absolute(0., 63.)
                    .width_full()
                    .height(1.)
                    .background(rgb(RULE))
                    .show(ui);
                text(NAV_ITEMS[self.nav])
                    .font_size(20.)
                    .weight(600)
                    .color(rgb(TEXT))
                    .show(ui);
                row()
                    .absolute_right(324., 14.)
                    .width(SEARCH_WIDTH)
                    .show(ui, |ui| {
                        text_input(SEARCH_PLACEHOLDER, &mut self.search)
                            .placeholder(SEARCH_PLACEHOLDER)
                            .size(SEARCH_WIDTH, CONTROL_HEIGHT)
                            .radius(8.)
                            .border(1., rgb(INPUT_BORDER))
                            .background(rgb(INPUT_BG))
                            .show(ui);
                    });
                row().absolute_right(264., LIVE_Y).show(ui, |ui| {
                    switch(LIVE_LABEL, &mut self.live)
                        .indicator_only()
                        .width(SWITCH_WIDTH)
                        .height(SWITCH_HEIGHT)
                        .show(ui);
                });
                if self.live {
                    row().absolute_right(216., 20.).show(ui, |ui| {
                        svg_source(SPINNER_SVG)
                            .size(SPINNER_SIZE, SPINNER_SIZE)
                            .spin(Duration::from_millis(SPINNER_PERIOD_MS as u64))
                            .show(ui);
                    });
                } else {
                    self.since = None;
                }
                row()
                    .absolute_right(84., 14.)
                    .size(EXPORT_WIDTH, CONTROL_HEIGHT)
                    .show(ui, |ui| {
                        let close = anchored_popover(EXPORT_LABEL, &mut self.menu)
                            .trigger(
                                button(EXPORT_LABEL)
                                    .primary()
                                    .size(EXPORT_WIDTH, CONTROL_HEIGHT),
                            )
                            .attachment(
                                plico::AttachmentPoint::BottomStart,
                                plico::AttachmentPoint::TopStart,
                            )
                            .gap(4.)
                            .width(MENU_WIDTH)
                            .show(ui, |ui| {
                                let mut selected = false;
                                for label in MENU_ITEMS {
                                    selected |= button(label)
                                        .key(label)
                                        .width_full()
                                        .height(MENU_ITEM_HEIGHT)
                                        .background(rgb(CARD_BG))
                                        .hover_background(rgb(MENU_HOVER))
                                        .radius(6.)
                                        .justify(Justify::Start)
                                        .show(ui)
                                        .clicked();
                                }
                                selected
                            });
                        if close == Some(true) {
                            self.menu = false;
                            ui.request_rebuild();
                        }
                    });
                row()
                    .absolute_right(24., 14.)
                    .show(ui, |ui| avatar(ui, USER_INITIALS, USER_COLOR, 36.));
            });
    }

    #[component]
    fn overview(&mut self, ui: &mut Ui<'_>) {
        let tick = if self.live {
            let now = ui.now();
            let start = *self.since.get_or_insert(now);
            let tick = (now - start).as_millis() as u64 / LIVE_INTERVAL_MS;
            ui.request_rebuild_at(start + Duration::from_millis((tick + 1) * LIVE_INTERVAL_MS));
            tick
        } else {
            self.since = None;
            0
        };
        row()
            .width_full()
            .height(KPI_HEIGHT)
            .gap(GAP)
            .show(ui, |ui| {
                for (i, k) in KPIS.iter().enumerate() {
                    column()
                        .key(i)
                        .width(0.)
                        .grow(1.)
                        .height_full()
                        .radius(CARD_RADIUS)
                        .background(rgb(CARD_BG))
                        .elevation(shadow())
                        .clip(true)
                        .show(ui, |ui| {
                            row().absolute(20., 18.).show(ui, |ui| {
                                text(k.label).font_size(13.).color(rgb(MUTED)).show(ui)
                            });
                            row().absolute(20., 40.).show(ui, |ui| {
                                text(kpi_value(i, tick))
                                    .font_size(24.)
                                    .weight(700)
                                    .color(rgb(TEXT))
                                    .show(ui)
                            });
                            row()
                                .absolute(20., 78.)
                                .height(22.)
                                .padding_x(8.)
                                .radius(11.)
                                .background(rgb(if k.up { UP_BG } else { DOWN_BG }))
                                .align(Align::Center)
                                .show(ui, |ui| {
                                    text(k.delta)
                                        .font_size(12.)
                                        .color(rgb(if k.up { UP_TEXT } else { DOWN_TEXT }))
                                        .show(ui)
                                });
                            for (n, h) in k.spark.into_iter().enumerate() {
                                box_()
                                    .key(n)
                                    .absolute_bottom_right(
                                        20. + (SPARK_BARS - 1 - n) as f32 * SPARK_STEP,
                                        20.,
                                    )
                                    .size(SPARK_BAR_WIDTH, h)
                                    .radius(2.)
                                    .background(rgb(SPARK))
                                    .show(ui);
                            }
                        });
                }
            });
        row()
            .width_full()
            .height(ROW2_HEIGHT)
            .gap(GAP)
            .show(ui, |ui| {
                self.chart(ui);
                self.filters(ui);
            });
        column()
            .width_full()
            .radius(CARD_RADIUS)
            .background(rgb(CARD_BG))
            .elevation(shadow())
            .clip(true)
            .show(ui, |ui| {
                if orders::header(ui, self.sorted) {
                    self.sorted = !self.sorted;
                    if self.sorted {
                        self.orders = arranged(std::mem::take(&mut self.orders), true);
                    } else {
                        self.orders.sort_by_key(|o| o.number);
                    }
                    ui.request_rebuild();
                }
                let matching: Vec<_> = self
                    .orders
                    .iter()
                    .filter(|order| visible(order, &self.shown, &self.search))
                    .collect();
                each(&matching)
                    .key(|order| order.number)
                    .item_height(ORDER_ROW_HEIGHT)
                    .show(ui, |ui, order| orders::order_row(ui, order));
            });
    }

    #[component]
    fn chart(&mut self, ui: &mut Ui<'_>) {
        column()
            .width(0.)
            .grow(1.)
            .height_full()
            .radius(CARD_RADIUS)
            .background(rgb(CARD_BG))
            .elevation(shadow())
            .clip(true)
            .show(ui, |ui| {
                row().absolute(20., 20.).show(ui, |ui| {
                    text(CHART_TITLE)
                        .weight(600)
                        .font_size(TITLE_FONT)
                        .color(rgb(TEXT))
                        .show(ui)
                });
                row()
                    .absolute_right(20., 16.)
                    .padding(2.)
                    .radius(8.)
                    .background(rgb(SEGMENT_TRACK))
                    .show(ui, |ui| {
                        for (i, s) in SEGMENTS.into_iter().enumerate() {
                            if button_base(s)
                                .key(i)
                                .size(SEGMENT_WIDTH, SEGMENT_HEIGHT)
                                .radius(6.)
                                .background(rgb(if i == self.segment {
                                    CARD_BG
                                } else {
                                    SEGMENT_TRACK
                                }))
                                .align(Align::Center)
                                .justify(Justify::Center)
                                .show_children(ui, |ui| {
                                    text(s).font_size(13.).color(rgb(TEXT)).show(ui)
                                })
                                .response
                                .clicked()
                            {
                                self.segment = i;
                                ui.request_rebuild();
                            }
                        }
                    });
                for (i, y) in GRID_LINES.into_iter().enumerate() {
                    box_()
                        .key(i)
                        .absolute(20., y - 216.)
                        .width(CHART_WIDTH - 40.)
                        .height(1.)
                        .background(rgb(GRID))
                        .show(ui);
                }
                row()
                    .absolute(20., 72.)
                    .width(CHART_WIDTH - 40.)
                    .height(PLOT_BOTTOM - PLOT_TOP)
                    .show(ui, |ui| {
                        for i in 0..CHART_BARS {
                            row()
                                .key(i)
                                .width(CHART_SLOT)
                                .height_full()
                                .justify(Justify::Center)
                                .align(Align::End)
                                .gap(2.)
                                .show(ui, |ui| {
                                    if self.compare {
                                        box_()
                                            .size(8., previous_height(self.segment, i))
                                            .radius(4.)
                                            .background(rgb(BAR_PREVIOUS))
                                            .show(ui);
                                    }
                                    box_()
                                        .size(
                                            if self.compare { 8. } else { 17. },
                                            bar_height(self.segment, i),
                                        )
                                        .radius(4.)
                                        .background(rgb(BAR))
                                        .show(ui);
                                });
                        }
                    });
            });
    }

    #[component]
    fn filters(&mut self, ui: &mut Ui<'_>) {
        column()
            .width(FILTERS_WIDTH)
            .shrink(0.)
            .height_full()
            .radius(CARD_RADIUS)
            .background(rgb(CARD_BG))
            .elevation(shadow())
            .show(ui, |ui| {
                row().absolute(20., 20.).show(ui, |ui| {
                    text(FILTERS_TITLE)
                        .font_size(TITLE_FONT)
                        .weight(600)
                        .color(rgb(TEXT))
                        .show(ui)
                });
                for (i, s) in Status::ALL.into_iter().enumerate() {
                    row()
                        .key(i)
                        .absolute(20., 56. + i as f32 * CHECK_STRIDE)
                        .height(CHECK_STRIDE)
                        .align(Align::Center)
                        .show(ui, |ui| checkbox(s.label(), &mut self.shown[i]).show(ui));
                }
                row()
                    .absolute(20., 196.)
                    .height(28.)
                    .align(Align::Center)
                    .show(ui, |ui| {
                        text(COMPARE_LABEL).font_size(14.).color(rgb(TEXT)).show(ui)
                    });
                row().absolute_right(20., 199.).show(ui, |ui| {
                    switch(COMPARE_LABEL, &mut self.compare)
                        .indicator_only()
                        .width(SWITCH_WIDTH)
                        .height(SWITCH_HEIGHT)
                        .show(ui)
                });
                row().absolute_right(20., 264.).gap(12.).show(ui, |ui| {
                    if button(RESET_LABEL)
                        .size(BUTTON_WIDTH, CONTROL_HEIGHT)
                        .show(ui)
                        .clicked()
                    {
                        self.search.clear();
                        self.shown = [true; 4];
                        self.compare = false;
                        self.segment = 0;
                        ui.request_rebuild();
                    }
                    button(APPLY_LABEL)
                        .primary()
                        .size(BUTTON_WIDTH, CONTROL_HEIGHT)
                        .show(ui);
                });
            });
    }

    #[component]
    fn inbox(&self, ui: &mut Ui<'_>) {
        each(&self.messages).show(ui, |ui, m| {
            row()
                .width_full()
                .padding_y(MESSAGE_PADDING.0)
                .padding_x(MESSAGE_PADDING.1)
                .gap(12.)
                .background(rgb(CARD_BG))
                .radius(CARD_RADIUS)
                .elevation(shadow())
                .show(ui, |ui| {
                    avatar(ui, &m.initials, m.avatar, MESSAGE_AVATAR);
                    column().width(0.).grow(1.).min_width(0.).show(ui, |ui| {
                        row().gap(8.).height(MESSAGE_LINE).show(ui, |ui| {
                            text(&m.author)
                                .font_size(14.)
                                .weight(600)
                                .color(rgb(TEXT))
                                .show(ui);
                            text(&m.time).font_size(13.).color(rgb(MUTED)).show(ui);
                        });
                        text(&m.body)
                            .font_size(14.)
                            .line_height(MESSAGE_LINE)
                            .wrap(true)
                            .color(rgb(TEXT))
                            .show(ui);
                    });
                });
            if self
                .messages
                .last()
                .is_some_and(|last| !std::ptr::eq(m, last))
            {
                box_().height(MESSAGE_GAP).show(ui);
            }
        });
    }
}

#[test]
fn dashboard_probes() {
    let mut t = plico_tree::TreeTester::new(App::new(30));
    t.resize(1280, 800);
    t.frame();
    let first = t.view().orders[0].number;
    for sorted in [true, false] {
        t.click_point(1202., 574.);
        t.frame();
        assert_eq!(t.view().orders[0].number != first, sorted);
    }
    for open in [true, false] {
        t.click_point(1148., 32.);
        t.settle_for(60, Duration::from_millis(16));
        assert_eq!(t.view().menu, open);
        assert_eq!(t.has_text(MENU_ITEMS[0]), open);
    }
    t.click_point(90., 364.);
    t.frame();
    assert_eq!(t.view().nav, MESSAGES_ITEM);
}

#[test]
fn overview_virtualizes_orders_and_updates_live_metrics() {
    let mut t = plico_tree::TreeTester::new(App::new(100));
    t.resize(1280, 800);
    t.frame();
    assert!(t.has_text(&order(0).number_text()));
    assert!(!t.has_text(&order(99).number_text()));
    t.click_point(996., 32.);
    t.frame();
    assert!(t.view().live);
    t.advance(Duration::from_millis(LIVE_INTERVAL_MS));
    t.frame();
    assert!(t.has_text(&kpi_value(0, 1)));
    t.click_point(996., 32.);
    t.frame();
    assert!(t.has_text(&kpi_value(0, 0)));
}

#[test]
fn search_can_empty_and_restore_the_order_viewport() {
    let mut t = plico_tree::TreeTester::new(App::new(3000));
    t.resize(1280, 800);
    t.frame();
    let first = order(0).number_text();
    assert!(t.has_text(&first));
    t.click_point(SEARCH_X + SEARCH_WIDTH / 2., 32.);
    t.type_text("z");
    t.frame();
    assert_eq!(t.view().search, "z");
    assert!(!t.has_text(&first));
    t.press_key("Backspace");
    t.frame();
    assert!(t.view().search.is_empty());
    assert!(t.has_text(&first));
}
