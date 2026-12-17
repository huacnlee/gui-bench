package main

// The list scenario: the orders header over NSGo's virtual list (core.List), which builds only the
// rows near the viewport.

import (
	"github.com/nsgo-dev/nsgo/core"
)

type list struct {
	count  int
	sorted *core.Signal[bool]
	rows   *core.Memo[[]uint32]
}

func newList(cx *core.Scope, count int) *list {
	l := &list{count: count, sorted: core.NewSignal(cx, false)}
	l.rows = core.NewMemoFunc(cx, func() []uint32 { return listOrder(l.count, l.sorted.Get()) }, nil)
	return l
}

func (l *list) view() core.Node {
	return core.View{Style: core.Style{Width: core.Pct(100), Height: core.Pct(100), Background: cardBG},
		Children: []core.Node{
			ordersHeader(l.sorted, 0),
			core.List{
				Count:         func() int { return len(l.rows.Get()) },
				Key:           func(i int) any { return l.rows.Get()[i] },
				EstimatedSize: 52,
				Style:         core.Style{FlexGrow: 1, Width: core.Pct(100)},
				Row: func(_ *core.Scope, r core.ListRow) core.Node {
					return orderRow(func() Order { return order(int(l.rows.Get()[r.Index()])) })
				},
			},
		}}
}
