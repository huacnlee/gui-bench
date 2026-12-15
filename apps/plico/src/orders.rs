use super::*;
#[component]
pub fn header(ui: &mut Ui<'_>, sorted: bool) -> bool {
    row()
        .width_full()
        .height(TABLE_HEADER_HEIGHT)
        .shrink(0.)
        .padding_x(24.)
        .align(Align::Center)
        .background(rgb(TABLE_HEADER_BG))
        .show(ui, |ui| {
            for (i, width) in [116., 300., 160., 0.].into_iter().enumerate() {
                row()
                    .key(i)
                    .width(width)
                    .grow(if i == 3 { 1. } else { 0. })
                    .show(ui, |ui| {
                        text(COLUMNS[i])
                            .weight(600)
                            .font_size(12.)
                            .color(rgb(MUTED))
                            .wrap(false)
                            .show(ui);
                    });
            }
            box_()
                .absolute(0., 43.)
                .width_full()
                .height(1.)
                .background(rgb(RULE))
                .show(ui);
            button_base("Sort by amount")
                .size(SORT_WIDTH, TABLE_HEADER_HEIGHT)
                .align(Align::Center)
                .justify(Justify::End)
                .show_children(ui, |ui| {
                    text(COLUMNS[4])
                        .font_size(12.)
                        .weight(600)
                        .color(rgb(if sorted { PRIMARY } else { MUTED }))
                        .show(ui)
                })
                .response
                .clicked()
        })
        .inner
}

#[component]
pub fn order_row(ui: &mut Ui<'_>, o: &Order) {
    row()
        .track_hover()
        .key(o.number)
        .width_full()
        .height(ORDER_ROW_HEIGHT)
        .shrink(0.)
        .padding_x(24.)
        .align(Align::Center)
        .background(rgb(CARD_BG))
        .hover_background(rgb(ROW_HOVER))
        .show(ui, |ui| {
            row().width(116.).show(ui, |ui| {
                text(o.number_text())
                    .font_size(14.)
                    .color(rgb(MUTED))
                    .show(ui)
            });
            row()
                .width(300.)
                .gap(12.)
                .align(Align::Center)
                .show(ui, |ui| {
                    avatar(ui, &o.initials, o.avatar, AVATAR);
                    text(&o.customer)
                        .wrap(false)
                        .font_size(14.)
                        .color(rgb(TEXT))
                        .show(ui);
                });
            let (bg, fg) = o.status.colors();
            row().width(160.).show(ui, |ui| {
                row()
                    .height(22.)
                    .radius(11.)
                    .padding_x(10.)
                    .background(rgb(bg))
                    .align(Align::Center)
                    .show(ui, |ui| {
                        text(o.status.label())
                            .font_size(12.)
                            .weight(600)
                            .color(rgb(fg))
                            .show(ui);
                    });
            });
            row().width(0.).grow(1.).min_width(0.).show(ui, |ui| {
                row()
                    .size(PROGRESS_WIDTH, PROGRESS_HEIGHT)
                    .background(rgb(TRACK))
                    .radius(3.)
                    .show(ui, |ui| {
                        box_()
                            .size(PROGRESS_WIDTH * o.progress as f32 / 100., PROGRESS_HEIGHT)
                            .background(rgb(PRIMARY))
                            .radius(3.)
                            .show(ui);
                    });
            });
            row().width(120.).justify(Justify::End).show(ui, |ui| {
                text(o.amount())
                    .font_size(14.)
                    .weight(600)
                    .color(rgb(TEXT))
                    .show(ui)
            });
            box_()
                .absolute(0., 51.)
                .width_full()
                .height(1.)
                .background(rgb(ROW_RULE))
                .show(ui);
        });
}
pub struct List {
    indices: Vec<u32>,
    sorted: bool,
}
impl List {
    pub fn new(count: usize) -> Self {
        Self {
            indices: list_order(count, false),
            sorted: false,
        }
    }
}
impl TreeView for List {
    #[component]
    fn show(&mut self, ui: &mut Ui<'_>) {
        column()
            .size_full()
            .background(rgb(CARD_BG))
            .show(ui, |ui| {
                if header(ui, self.sorted) {
                    self.sorted = !self.sorted;
                    self.indices = list_order(self.indices.len(), self.sorted);
                    ui.request_rebuild();
                }
                column()
                    .width_full()
                    .height(0.)
                    .grow(1.)
                    .min_height(0.)
                    .show(ui, |ui| {
                        each(&self.indices)
                            .key(|id| *id)
                            .item_height(ORDER_ROW_HEIGHT)
                            .show(ui, |ui, id| order_row(ui, &order(*id as usize)));
                    });
            });
    }
}

#[test]
fn sorting_brings_an_unmounted_order_into_view() {
    let count = 10_000;
    let mut t = plico_tree::TreeTester::new(List::new(count));
    t.resize(1280, 800);
    t.frame();
    let first = order(0).number_text();
    let highest = order(list_order(count, true)[0] as usize).number_text();
    assert!(t.has_text(&first));
    assert!(!t.has_text(&highest));
    t.click_button("Sort by amount");
    t.frame();
    assert!(t.has_text(&highest));
    assert!(!t.has_text(&first));
    t.click_button("Sort by amount");
    t.frame();
    assert!(t.has_text(&first));
    assert!(!t.has_text(&highest));
}
