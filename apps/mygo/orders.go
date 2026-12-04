package main

// The parts of the orders that the app's table and the list scenario share: the header with
// its sorting title, and a row.

import "github.com/egoist/mygo/ui"

// ordersHeader builds the header of the orders, 44 px with its bottom rule: the column titles
// and the AMOUNT title, a button that toggles *sorted. radius rounds its top corners.
func ordersHeader(c *ui.Context, sorted *bool, radius float32) {
	head := func(s string, width float32) ui.Element {
		return label(c, s, 12, muted).FontWeight(semibold).Width(width)
	}
	ui.Row(c).Height(44).Shrink(0).PaddingX(24).Background(tableHeaderBG).
		BorderWidth(0, 0, 1, 0).BorderColor(rule).Radius(radius, radius, 0, 0).Children(func() {
		head(columns[0], 116)
		head(columns[1], 300)
		head(columns[2], 160)
		head(columns[3], 0).Width(0).Grow(1)
		sort := ui.ButtonBase(c.Key("sort")).Width(120).FillHeight().Justify(ui.End).Label("Sort by amount")
		sort.Children(func() {
			color := muted
			if *sorted {
				color = primary
			}
			label(c, columns[4], 12, color).FontWeight(semibold)
		})
		if sort.Clicked() {
			*sorted = !*sorted
		}
	})
}

// orderRow builds the row of an order: 52 px with its bottom rule, ROW_HOVER under the pointer.
func orderRow(c *ui.Context, o *Order) {
	row := ui.Row(c).Height(52).PaddingX(24).BorderWidth(0, 0, 1, 0).BorderColor(rowRule)
	if row.Hovered() {
		row.Background(rowHover)
	} else {
		row.Background(cardBG)
	}
	row.Children(func() {
		label(c, o.NumberText(), 14, muted).Width(116)
		ui.Row(c).Width(300).Gap(12).Children(func() {
			circle(c, 28, rgb(o.Avatar), o.Initials, 11)
			label(c, o.Customer, 14, textColor)
		})
		bg, fg := o.Status.Colors()
		ui.Row(c).Width(160).Children(func() {
			ui.Row(c).Height(22).Radius(11).PaddingX(10).Background(rgb(bg)).Children(func() {
				label(c, o.Status.Label(), 12, rgb(fg)).FontWeight(semibold)
			})
		})
		ui.Row(c).Grow(1).Basis(0).MinWidth(0).Children(func() {
			ui.Box(c).Size(120, 6).Radius(3).Background(track).Children(func() {
				ui.Box(c).Size(120*float32(o.Progress)/100, 6).Radius(3).Background(primary)
			})
		})
		label(c, o.Amount(), 14, textColor).FontWeight(semibold).Width(120).TextAlign(ui.End)
	})
}
