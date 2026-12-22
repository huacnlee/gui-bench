package main

// The app scenario: the dashboard of apps/shared/dashboard.rs as an NSGo app of signals, the
// way NSGo's guides build one (components return elements, only the functions an element calls
// run again). Every order row and message card is a real element (no virtualization).

import (
	"time"

	"github.com/nsgo-dev/nsgo/base"
	"github.com/nsgo-dev/nsgo/core"
	"github.com/nsgo-dev/nsgo/ui"
)

// filterState is what decides the orders the table shows.
type filterState struct {
	shown  [4]bool
	query  string
	sorted bool
}

// dashboard is the state of the app scenario.
type dashboard struct {
	cx       *core.Scope
	orders   []Order
	messages []Message

	active    *core.Signal[int]
	query     *core.Signal[string]
	shown     [4]*core.Signal[bool]
	sorted    *core.Signal[bool]
	compare   *core.Signal[bool]
	segment   *core.Signal[int]
	menu      *core.Signal[bool]
	live      *core.Signal[bool]
	liveSince time.Time
	tick      *core.Signal[uint64]
	stopTick  func() bool

	// shownOrders are the orders that pass the filters, in the order the table shows them.
	shownOrders *core.Memo[[]Order]
}

func newDashboard(cx *core.Scope, count int) *dashboard {
	d := &dashboard{
		cx:       cx,
		orders:   orders(count),
		messages: messages(count),
		active:   core.NewSignal(cx, 0),
		query:    core.NewSignal(cx, ""),
		sorted:   core.NewSignal(cx, false),
		compare:  core.NewSignal(cx, false),
		segment:  core.NewSignal(cx, 0),
		menu:     core.NewSignal(cx, false),
		live:     core.NewSignal(cx, false),
		tick:     core.NewSignal(cx, uint64(0)),
	}
	for k := range d.shown {
		d.shown[k] = core.NewSignal(cx, true)
	}
	d.shownOrders = core.NewMemoFunc(cx, func() []Order { return d.arranged(d.filters()) }, nil)
	return d
}

// filters reads the filters, the search and the sorting.
func (d *dashboard) filters() filterState {
	f := filterState{query: d.query.Get(), sorted: d.sorted.Get()}
	for k := range d.shown {
		f.shown[k] = d.shown[k].Get()
	}
	return f
}

// arranged computes the orders the table shows from the filters, the search and the sorting.
func (d *dashboard) arranged(f filterState) []Order {
	passing := make([]Order, 0, len(d.orders))
	for i := range d.orders {
		if visible(&d.orders[i], &f.shown, f.query) {
			passing = append(passing, d.orders[i])
		}
	}
	return arranged(passing, f.sorted)
}

// setLive turns live updates on or off: on, the tick is 1 and follows the elapsed time in
// 100 ms steps. The tick's timer belongs to the app's own scope, not to the scope of the press
// handler that asks for it, so it outlives the handler.
func (d *dashboard) setLive(on bool) {
	d.live.Set(on)
	if d.stopTick != nil {
		d.stopTick()
		d.stopTick = nil
	}
	if !on {
		d.tick.Set(0)
		return
	}
	d.liveSince = d.cx.Now()
	interval := liveIntervalMS * time.Millisecond
	var step func()
	step = func() {
		elapsed := d.cx.Now().Sub(d.liveSince)
		d.tick.Set(uint64(elapsed/interval) + 1)
		// The next tick, as a clock waits for its next second.
		d.cx.Run(func() { d.stopTick = d.cx.AfterFunc(interval-elapsed%interval, step) })
	}
	step()
}

func (d *dashboard) view() core.Node {
	return core.View{
		Style: core.Style{Width: core.Pct(100), Height: core.Pct(100), Direction: core.Row,
			AlignItems: core.AlignStretch, Background: pageBG},
		Children: []core.Node{
			d.sidebar(),
			core.View{Style: core.Style{FlexGrow: 1, FlexBasis: pt(0), MinWidth: pt(0)}, Children: []core.Node{
				d.topbar(),
				core.Show{
					When: func() bool { return pageOf(d.active.Get()) == PageOverview },
					Then: func(*core.Scope) core.Node { return d.overview() },
				},
				core.Show{
					When: func() bool { return pageOf(d.active.Get()) == PageMessages },
					Then: func(*core.Scope) core.Node { return d.feed() },
				},
				core.Show{
					When: func() bool { return pageOf(d.active.Get()) == PageEmpty },
					Then: func(*core.Scope) core.Node {
						return core.Scroll{Style: core.Style{FlexGrow: 1}, Children: []core.Node{
							core.View{Style: core.Style{Padding: edges(72, 0, 0, 0), AlignItems: core.AlignCenter},
								Children: []core.Node{label(emptyLabel, 14, muted)}},
						}}
					},
				},
			}},
		},
	}
}

// ---- Sidebar --------------------------------------------------------------------------------

func (d *dashboard) sidebar() core.Node {
	return core.View{Style: core.Style{Width: pt(240), Background: sidebarBG}, Children: []core.Node{
		core.View{Style: core.Style{Height: pt(80), Padding: edges(18, 0, 0, 20), Direction: core.Row,
			AlignItems: core.AlignStart, Gap: 12}, Children: []core.Node{
			core.View{Style: core.Style{Width: pt(28), Height: pt(28), CornerRadius: 8, Background: logo}},
			core.Text{Content: appName, Style: core.Style{FontSize: 16, Color: white, FontWeight: core.FontWeightBold,
				LineHeight: 28}},
		}},
		core.View{Style: core.Style{Padding: edges(0, 12, 0, 12), Gap: 4}, Children: d.navItems()},
		core.View{Style: core.Style{FlexGrow: 1}},
		core.View{Style: core.Style{Height: pt(80), Borders: edges(1, 0, 0, 0), BorderColor: sidebarRule,
			Padding: edges(19, 0, 0, 20), Direction: core.Row, AlignItems: core.AlignStart, Gap: 12}, Children: []core.Node{
			circle(32, userColor, userInitials, 12),
			core.View{Children: []core.Node{
				core.Text{Content: userName, Style: core.Style{FontSize: 14, Color: white, LineHeight: 18}},
				core.Text{Content: userRole, Style: core.Style{FontSize: 12, Color: sidebarMuted, LineHeight: 16}},
			}},
		}},
	}}
}

func (d *dashboard) navItems() []core.Node {
	out := make([]core.Node, 0, len(navItems))
	for i, name := range navItems {
		out = append(out, d.navItem(i, name))
	}
	return out
}

func (d *dashboard) navItem(i int, name string) core.Node {
	active := func() bool { return d.active.Get() == i }
	return core.View{
		OnPress: func(core.PressEvent) { d.active.Set(i) },
		Role:    core.RoleButton,
		StyleFunc: func() core.Style {
			s := core.Style{Height: pt(40), CornerRadius: 8, Padding: edges(0, 0, 0, 16),
				Gap: 12, Direction: core.Row, AlignItems: core.AlignCenter, Hover: &core.Style{Background: navHover}}
			if active() {
				s.Background = navActive
				s.Hover = &core.Style{Background: navActive}
			}
			return s
		},
		Children: []core.Node{
			core.View{StyleFunc: func() core.Style {
				c := navIcon
				if active() {
					c = navIconActive
				}
				return core.Style{Width: pt(16), Height: pt(16), CornerRadius: 4, Background: c}
			}},
			core.Text{Content: name, StyleFunc: func() core.Style {
				c := sidebarText
				if active() {
					c = white
				}
				return core.Style{FontSize: 14, Color: c, FlexGrow: 1, WhiteSpace: core.WhiteSpaceNoWrap}
			}},
			core.Show{When: func() bool { return i == badgeItem }, Then: func(*core.Scope) core.Node {
				return core.View{Style: core.Style{Height: pt(20), CornerRadius: 10,
					Padding: edges(0, 7, 0, 7), Margin: edges(0, 12, 0, 0), Background: badgeBG,
					JustifyContent: core.JustifyCenter}.Merge(core.Style{AlignItems: core.AlignCenter}),
					Children: []core.Node{core.Text{Content: "3", Style: core.Style{FontSize: 12, Color: white,
						FontWeight: core.FontWeightSemibold}}}}
			}},
		},
	}
}

// ---- Top bar --------------------------------------------------------------------------------

func (d *dashboard) topbar() core.Node {
	return core.View{Style: core.Style{Height: pt(64), Padding: edges(14, 24, 0, 24), Direction: core.Row,
		AlignItems: core.AlignStart, Background: white, Borders: edges(0, 0, 1, 0), BorderColor: rule}, Children: []core.Node{
		core.Text{ContentFunc: func() string { return navItems[d.active.Get()] }, Style: core.Style{FontSize: 20,
			FontWeight: core.FontWeightSemibold, LineHeight: 36, WhiteSpace: core.WhiteSpaceNoWrap,
			FlexGrow: 1, FlexBasis: pt(0), MinWidth: pt(0)}},
		ui.Input{Value: d.query.Get, OnChange: d.query.Set, Placeholder: searchPlaceholder, Label: "Search",
			Style: core.Style{Width: pt(280), Height: pt(36), CornerRadius: 8,
				Background: inputBG, BorderWidth: 1, BorderColor: inputBorder, FontSize: 14}},
		core.View{Style: core.Style{Margin: edges(7, 0, 0, 20)}, Children: []core.Node{
			ui.Switch{Checked: d.live.Get, OnChange: d.setLive, Label: liveLabel},
		}},
		core.View{Style: core.Style{Width: pt(24), Height: pt(24), Margin: edges(6, 0, 0, 24)},
			Children: []core.Node{core.Show{When: d.live.Get, Then: func(*core.Scope) core.Node {
				return core.View{Style: core.Style{Width: pt(24), Height: pt(24), CornerRadius: 6,
					Background: primary, Animation: core.KeyframeAnimation{Keyframes: core.KeyframesSpin}}}
			}}}},
		d.exportMenu(),
		core.View{Style: core.Style{Margin: edges(0, 0, 0, 24)}, Children: []core.Node{circle(36, userColor, userInitials, 13)}},
	}}
}

// exportMenu is the export button and its menu, 4 px below the button and lined up with its
// start, as the spec places it.
func (d *dashboard) exportMenu() core.Node {
	items := make([]core.Node, 0, len(menuItems))
	for _, name := range menuItems {
		items = append(items, ui.MenuItem{Text: name})
	}
	return ui.Menu{
		Trigger: ui.Button{Text: exportLabel, Style: core.Style{Width: pt(96), Height: pt(36),
			CornerRadius: 8, Margin: edges(0, 0, 0, 36), Shadows: shadowSmallStyle.Shadows},
			TextStyle: core.Style{FontSize: 14, FontWeight: core.FontWeightSemibold}},
		Open:         d.menu.Get,
		OnOpenChange: func(open bool, _ base.Reason) { d.menu.Set(open) },
		Placement:    core.PlaceBottom,
		Align:        core.AlignStart,
		Children:     items,
		Label:        exportLabel,
	}
}

// ---- Overview -------------------------------------------------------------------------------

func (d *dashboard) overview() core.Node {
	return core.Scroll{Style: core.Style{FlexGrow: 1}, Children: []core.Node{
		core.View{Style: core.Style{Padding: pad(24), Gap: 16}, Children: []core.Node{
			d.kpis(),
			core.View{Style: core.Style{Height: pt(320), Gap: 16, Direction: core.Row, AlignItems: core.AlignStretch},
				Children: []core.Node{d.chart(), d.filtersCard()}},
			d.ordersCard(),
		}},
	}}
}

func (d *dashboard) kpis() core.Node {
	children := make([]core.Node, 0, len(kpis))
	for k, kpi := range kpis {
		k := k
		kpi := kpi
		sparks := make([]core.Node, 0, len(kpi.Spark))
		for _, h := range kpi.Spark {
			sparks = append(sparks, core.View{Style: core.Style{Width: pt(6), Height: pt(h),
				CornerRadius: 2, Background: spark}})
		}
		children = append(children, card(core.View{Style: core.Style{FlexGrow: 1, FlexBasis: pt(0),
			MinWidth: pt(0), Padding: edges(18, 0, 0, 20), Position: core.Relative}, Children: []core.Node{
			core.Text{Content: kpi.Label, Style: core.Style{FontSize: 13, Color: muted, LineHeight: 16}},
			core.Text{ContentFunc: func() string { return kpiValue(k, d.tick.Get()) }, Style: core.Style{FontSize: 24,
				Color: textColor, FontWeight: core.FontWeightBold, LineHeight: 30, Margin: edges(6, 0, 0, 0)}},
			core.View{Style: core.Style{AlignSelf: core.AlignStart, Margin: edges(8, 0, 0, 0), Height: pt(22),
				CornerRadius: 11, Padding: edges(0, 8, 0, 8),
				Background: deltaBG(kpi.Up), JustifyContent: core.JustifyCenter}, Children: []core.Node{
				core.Text{Content: kpi.Delta, Style: core.Style{FontSize: 12, Color: deltaText(kpi.Up),
					FontWeight: core.FontWeightSemibold}}}},
			core.View{Style: core.Style{Position: core.Absolute, Right: pt(20), Top: pt(0),
				Height: pt(92), AlignItems: core.AlignEnd, Gap: 3, Direction: core.Row}, Children: sparks},
		}}))
	}
	return core.View{Style: core.Style{Height: pt(112), Gap: 16, Direction: core.Row, AlignItems: core.AlignStretch},
		Children: children}
}

// deltaBG and deltaText are the delta pill's colors.
func deltaBG(up bool) core.Color {
	if up {
		return upBG
	}
	return downBG
}

func deltaText(up bool) core.Color {
	if up {
		return upText
	}
	return downText
}

func (d *dashboard) chart() core.Node {
	lines := make([]core.Node, 0, 4)
	for _, y := range []float32{12, 66, 120, 174} {
		lines = append(lines, core.View{Style: core.Style{Position: core.Absolute, Left: pt(0),
			Right: pt(0), Top: pt(y), Height: pt(1), Background: grid}})
	}
	bars := make([]core.Node, 0, chartBars)
	for i := 0; i < chartBars; i++ {
		i := i
		current := func() float32 { return barHeight(d.segment.Get(), i) }
		bars = append(bars, core.View{Style: core.Style{Width: pt(25), Height: pt(228),
			AlignItems: core.AlignEnd, Direction: core.Row}, Children: []core.Node{
			core.Show{When: d.compare.Get, Else: func(*core.Scope) core.Node {
				return core.View{Style: core.Style{Background: bar, CornerRadii: core.Corners{TopLeft: 4, TopRight: 4},
					Margin: edges(0, 0, 0, 4), Width: pt(17), Height: pt(current())}}
			}, Then: func(*core.Scope) core.Node {
				return core.View{Style: core.Style{Direction: core.Row, AlignItems: core.AlignEnd}, Children: []core.Node{
					core.View{Style: core.Style{Margin: edges(0, 0, 0, 3), Width: pt(8),
						Height: pt(previousHeight(d.segment.Get(), i)), Background: barPrevious,
						CornerRadii: core.Corners{TopLeft: 4, TopRight: 4}}},
					core.View{Style: core.Style{Margin: edges(0, 0, 0, 2), Width: pt(8), Height: pt(current()),
						Background: bar, CornerRadii: core.Corners{TopLeft: 4, TopRight: 4}}},
				}}
			}},
		}})
	}
	return card(core.View{Style: core.Style{FlexGrow: 1, FlexBasis: pt(0), MinWidth: pt(0),
		Position: core.Relative}, Children: []core.Node{
		core.Text{Content: chartTitle, Style: core.Style{FontSize: 16, Color: textColor,
			FontWeight: core.FontWeightSemibold, LineHeight: 20, Position: core.Absolute,
			Left: pt(20), Top: pt(20)}},
		d.segments(),
		core.View{Style: core.Style{Position: core.Absolute, Left: pt(20), Top: pt(72),
			Width: pt(600), Height: pt(228)}, Children: []core.Node{
			core.View{Children: lines},
			core.View{Style: core.Style{Position: core.Absolute, Left: pt(0), Top: pt(0),
				Width: pt(600), Height: pt(228), AlignItems: core.AlignEnd, Direction: core.Row},
				Children: bars},
		}},
	}})
}

// segments is the chart's series choice: a track of three pills, the chosen one white. NSGo has
// no segmented control, so the app builds the three buttons of the spec's look.
func (d *dashboard) segments() core.Node {
	pills := make([]core.Node, 0, len(segments))
	for i, name := range segments {
		i, name := i, name
		pills = append(pills, core.View{
			OnPress: func(core.PressEvent) { d.segment.Set(i) },
			Role:    core.RoleRadio,
			StyleFunc: func() core.Style {
				s := core.Style{Width: pt(64), Height: pt(28), CornerRadius: 6,
					Direction: core.Row, AlignItems: core.AlignCenter, JustifyContent: core.JustifyCenter}
				if d.segment.Get() == i {
					s.Background = white
					s.Shadows = shadowSmallStyle.Shadows
				}
				return s
			},
			Children: []core.Node{core.Text{Content: name, StyleFunc: func() core.Style {
				c := muted
				if d.segment.Get() == i {
					c = textColor
				}
				return core.Style{FontSize: 13, Color: c, FontWeight: core.FontWeightSemibold}
			}}},
		})
	}
	return core.View{Style: core.Style{Position: core.Absolute, Right: pt(20), Top: pt(16),
		Padding: pad(2), CornerRadius: 8, Background: segmentTrack, Direction: core.Row,
		AlignItems: core.AlignCenter}, Children: pills}
}

func (d *dashboard) filtersCard() core.Node {
	checks := make([]core.Node, 0, len(statusAll))
	for k, status := range statusAll {
		k, status := k, status
		checks = append(checks, core.View{Style: core.Style{Height: pt(32)}, Children: []core.Node{
			ui.Checkbox{Checked: d.shown[k].Get, OnChange: d.shown[k].Set, Text: status.Label(), Style: core.Style{Gap: 10}},
		}})
	}
	return card(core.View{Style: core.Style{Width: pt(336), Padding: pad(20), FlexShrink: core.NoShrink},
		Children: []core.Node{
			core.Text{Content: filtersTitle, Style: core.Style{FontSize: 16, Color: textColor,
				FontWeight: core.FontWeightSemibold, LineHeight: 20}},
			core.View{Style: core.Style{Margin: edges(16, 0, 0, 0)}, Children: checks},
			core.View{Style: core.Style{Margin: edges(12, 0, 0, 0), Height: pt(28), Direction: core.Row,
				AlignItems: core.AlignCenter}, Children: []core.Node{
				core.Text{Content: compareLabel, Style: core.Style{FontSize: 14, Color: textColor, FlexGrow: 1,
					WhiteSpace: core.WhiteSpaceNoWrap}},
				ui.Switch{Checked: d.compare.Get, OnChange: d.compare.Set, Label: compareLabel},
			}},
			core.View{Style: core.Style{Margin: edges(40, 0, 0, 0), JustifyContent: core.JustifyEnd, Gap: 12,
				Direction: core.Row}, Children: []core.Node{
				ui.Button{Text: resetLabel, Variant: ui.ButtonOutline, OnPress: func() {
					for _, sh := range d.shown {
						sh.Set(true)
					}
					d.compare.Set(false)
					d.segment.Set(0)
					d.query.Set("")
				}, Style: core.Style{Width: pt(100), Height: pt(36), CornerRadius: 8},
					TextStyle: core.Style{FontSize: 14, FontWeight: core.FontWeightSemibold}},
				ui.Button{Text: applyLabel, Variant: ui.ButtonPrimary,
					Style:     core.Style{Width: pt(100), Height: pt(36), CornerRadius: 8, Shadows: shadowSmallStyle.Shadows},
					TextStyle: core.Style{FontSize: 14, FontWeight: core.FontWeightSemibold}},
			}},
		}})
}

func (d *dashboard) ordersCard() core.Node {
	return card(core.View{Style: core.Style{FlexShrink: core.NoShrink, Overflow: core.Hidden},
		Children: []core.Node{
			ordersHeader(d.sorted, 12),
			core.Each(func() []Order { return d.shownOrders.Get() }, func(o Order) uint32 { return o.Number },
				func(_ *core.Scope, item func() Order, _ func() int) core.Node {
					return orderRow(item)
				}),
		}})
}

// ---- Messages -------------------------------------------------------------------------------

func (d *dashboard) feed() core.Node {
	return core.Scroll{Style: core.Style{FlexGrow: 1}, Children: []core.Node{
		core.View{Style: core.Style{Padding: pad(24), Gap: 12}, Children: []core.Node{
			core.Each(func() []Message { return d.messages }, func(m Message) int { return m.ID },
				func(_ *core.Scope, item func() Message, _ func() int) core.Node {
					m := item()
					return card(core.View{Style: core.Style{Padding: edges(16, 20, 16, 20),
						AlignItems: core.AlignStart, Direction: core.Row, FlexShrink: core.NoShrink}, Children: []core.Node{
						circle(36, rgb(m.Avatar), m.Initials, 13),
						core.View{Style: core.Style{FlexGrow: 1, FlexBasis: pt(0), MinWidth: pt(0),
							Margin: edges(0, 0, 0, 12)}, Children: []core.Node{
							core.View{Style: core.Style{Height: pt(20), Gap: 8, Direction: core.Row}, Children: []core.Node{
								core.Text{Content: m.Author, Style: core.Style{FontSize: 14, Color: textColor,
									FontWeight: core.FontWeightSemibold, LineHeight: 20}},
								core.Text{Content: m.Time, Style: core.Style{FontSize: 13, Color: muted, LineHeight: 20}},
							}},
							core.Text{Content: m.Body, Style: core.Style{FontSize: 14, Color: textColor, LineHeight: 20}},
						}},
					}})
				}),
		}},
	}}
}
