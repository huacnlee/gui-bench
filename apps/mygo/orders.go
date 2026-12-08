package main

// The parts of the orders that the app's table and the list scenario share: the header with
// its sorting title, and a row.

import (
	s "github.com/egoist/mygo/style"
	"github.com/egoist/mygo/ui"
)

// ordersHeader builds the header of the orders, 44 px with its bottom rule: the column titles
// and the AMOUNT title, a button that toggles sorted. radius rounds its top corners.
func ordersHeader(sorted *ui.Signal[bool], radius float32) {
	head := func(str string, width float32) ui.Element {
		return label(str, 12, muted).Style(s.FontWeight(semibold), s.Width(width))
	}
	ui.Row().Style(s.Height(44), s.NoShrink(true), s.Padding(0, 24, 0, 24), s.Background(tableHeaderBG),
		s.BorderWidth(0, 0, 1, 0), s.BorderColor(rule), s.Radius(radius, radius, 0, 0)).Children(func() {
		head(columns[0], 116)
		head(columns[1], 300)
		head(columns[2], 160)
		head(columns[3], 0).Style(s.Grow(1))
		ui.ButtonBase().Label("Sort by amount").
			OnClick(func() { sorted.Set(!sorted.Peek()) }).
			Style(s.Width(120), s.Height(s.Fill), s.Justify(s.End)).
			Children(func() {
				label(columns[4], 12, func() s.Color {
					if sorted.Get() {
						return primary
					}
					return muted
				}).Style(s.FontWeight(semibold))
			})
	})
}

var orderRowStyle = s.Of(s.Height(52), s.Padding(0, 24, 0, 24), s.BorderWidth(0, 0, 1, 0), s.BorderColor(rowRule),
	s.Background(cardBG), s.Hover(s.Background(rowHover)))

// orderRow builds the row of an order: 52 px with its bottom rule, ROW_HOVER under the pointer.
func orderRow(o *Order) {
	ui.Row().Style(orderRowStyle).Children(func() {
		label(o.NumberText(), 14, muted).Style(s.Width(116))
		ui.Row().Style(s.Width(300), s.Gap(12)).Children(func() {
			circle(28, rgb(o.Avatar), o.Initials, 11)
			label(o.Customer, 14, textColor)
		})
		bg, fg := o.Status.Colors()
		ui.Row().Style(s.Width(160)).Children(func() {
			ui.Row().Style(s.Height(22), s.Radius(11), s.Padding(0, 10, 0, 10), s.Background(rgb(bg))).Children(func() {
				label(o.Status.Label(), 12, rgb(fg)).Style(s.FontWeight(semibold))
			})
		})
		ui.Row().Style(s.Grow(1), s.Basis(0), s.MinWidth(0)).Children(func() {
			ui.Box().Style(s.Width(120), s.Height(6), s.Radius(3), s.Background(track)).Children(func() {
				ui.Box().Style(s.Width(120*float32(o.Progress)/100), s.Height(6), s.Radius(3), s.Background(primary))
			})
		})
		label(o.Amount(), 14, textColor).Style(s.FontWeight(semibold), s.Width(120), s.TextAlign(s.End))
	})
}
