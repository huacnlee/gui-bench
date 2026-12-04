package main

// The list scenario: the orders header over MyGo's virtual list (ui.List), which builds only
// the rows on screen.

import "github.com/egoist/mygo/ui"

type list struct {
	theme  *ui.Theme
	count  int
	sorted bool
	rows   []uint32
	state  ui.ListState
}

func newList(count int) *list {
	return &list{theme: benchTheme(), count: count, rows: listOrder(count, false)}
}

func (l *list) view(c *ui.Context) {
	c.SetTheme(l.theme)
	ui.Column(c).Fill().Background(cardBG).Children(func() {
		sorted := l.sorted
		ordersHeader(c, &l.sorted, 0)
		if l.sorted != sorted {
			l.rows = listOrder(l.count, l.sorted)
		}
		ui.List(c.Key("orders"), &l.state, len(l.rows), func(r int) {
			o := order(int(l.rows[r]))
			orderRow(c, &o)
		}).Grow(1)
	})
}
