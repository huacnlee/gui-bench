package main

// The list scenario: the orders header over MyGo's virtual list (ui.List), which builds only
// the rows on screen.

import (
	s "github.com/egoist/mygo/style"
	"github.com/egoist/mygo/ui"
)

type list struct {
	theme  *ui.Theme
	count  int
	sorted *ui.Signal[bool]
	rows   *ui.Signal[[]uint32]
}

func newList(count int) *list {
	return &list{
		theme:  benchTheme(),
		count:  count,
		sorted: ui.NewSignal(false),
		rows:   ui.NewSignalFunc(listOrder(count, false), nil),
	}
}

func (l *list) view() {
	ui.Current().SetTheme(l.theme)
	ui.Watch(l.sorted.Get, func(sorted, prev bool) {
		if sorted != prev {
			l.rows.Set(listOrder(l.count, sorted))
		}
	})
	ui.Column().Style(s.Width(s.Fill), s.Height(s.Fill), s.Background(cardBG)).Children(func() {
		ordersHeader(l.sorted, 0)
		ui.List(l.rows, func(r uint32) uint32 { return r }, func(r uint32, _ ui.ListRow) {
			o := order(int(r))
			orderRow(&o)
		}).Style(s.Grow(1))
	})
}
