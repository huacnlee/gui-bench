package main

// The app scenario: the dashboard of apps/shared/dashboard.rs as a view of the app's state in
// signals, the way MyGo's guides build a window (docs/ui/views.md). The view runs once; what
// shows follows the signals it binds. Every order row and message card is a real element (no
// virtualization).

import (
	"time"

	s "github.com/egoist/mygo/style"
	"github.com/egoist/mygo/ui"
)

// filterState is what decides the orders the table shows.
type filterState struct {
	shown  [4]bool
	query  string
	sorted bool
}

// dashboard is the state of the app scenario.
type dashboard struct {
	theme    *ui.Theme
	orders   []Order
	messages []Message

	active  *ui.Signal[int]
	query   *ui.Signal[string]
	shown   [4]*ui.Signal[bool]
	sorted  *ui.Signal[bool]
	compare *ui.Signal[bool]
	segment *ui.Signal[int]
	menu    *ui.Signal[bool]

	live      *ui.Signal[bool]
	liveSince time.Time
	// tick is the live tick: 0 while live updates are off, then one more every 100 ms.
	tick       *ui.Signal[uint64]
	cancelTick func()

	// shownOrders are the orders that pass the filters, in the order the table shows them.
	// They are computed again when a filter, the search or the sorting changes.
	shownOrders *ui.Signal[[]Order]
}

func newDashboard(count int) *dashboard {
	d := &dashboard{
		theme:    benchTheme(),
		orders:   orders(count),
		messages: messages(count),
		active:   ui.NewSignal(0),
		query:    ui.NewSignal(""),
		sorted:   ui.NewSignal(false),
		compare:  ui.NewSignal(false),
		segment:  ui.NewSignal(0),
		menu:     ui.NewSignal(false),
		live:     ui.NewSignal(false),
		tick:     ui.NewSignal(uint64(0)),
	}
	for k := range d.shown {
		d.shown[k] = ui.NewSignal(true)
	}
	d.shownOrders = ui.NewSignalFunc(d.arranged(d.filters()), nil)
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

// setLive turns live updates on or off: on, the tick is 1 and one more at every 100 ms after.
func (d *dashboard) setLive(on bool) {
	c := ui.Current()
	if d.cancelTick != nil {
		d.cancelTick()
		d.cancelTick = nil
	}
	if !on {
		d.tick.Set(0)
		return
	}
	d.liveSince = c.Now()
	interval := liveIntervalMS * time.Millisecond
	var step func()
	step = func() {
		elapsed := c.Now().Sub(d.liveSince)
		d.tick.Set(uint64(elapsed/interval) + 1)
		// The next tick, as a clock waits for its next second.
		d.cancelTick = c.After(interval-elapsed%interval, step)
	}
	step()
}

func (d *dashboard) view() {
	ui.Current().SetTheme(d.theme)
	ui.Watch(d.filters, func(f, _ filterState) { d.shownOrders.Set(d.arranged(f)) })
	ui.Row().Style(s.Width(s.Fill), s.Height(s.Fill), s.Align(s.Stretch), s.Background(pageBG)).Children(func() {
		d.sidebar()
		ui.Column().Style(s.Grow(1), s.Basis(0), s.MinWidth(0)).Children(func() {
			d.topbar()
			ui.DynamicOn(func() Page { return pageOf(d.active.Get()) }, func(p Page) {
				switch p {
				case PageOverview:
					d.overview()
				case PageMessages:
					d.feed()
				default:
					ui.ScrollView().Key("empty").Style(s.Grow(1), s.Padding(72, 0, 0, 0), s.Align(s.Center)).Children(func() {
						label(emptyLabel, 14, muted)
					})
				}
			})
		})
	})
}

// ---- Sidebar --------------------------------------------------------------------------------

func (d *dashboard) sidebar() {
	ui.Column().Style(s.Width(240), s.NoShrink(true), s.Background(sidebarBG)).Children(func() {
		ui.Row().Style(s.Height(80), s.Padding(18, 0, 0, 20), s.Align(s.Start), s.Gap(12)).Children(func() {
			ui.Box().Style(s.Width(28), s.Height(28), s.Radius(8), s.Background(logo))
			label(appName, 16, white).Style(s.FontWeight(bold), s.FixedLineHeight(28))
		})
		ui.Column().Style(s.Padding(0, 12, 0, 12), s.Gap(4)).Children(func() {
			for i, name := range navItems {
				d.navItem(i, name)
			}
		})
		ui.Spacer()
		ui.Row().Style(s.Height(80), s.BorderWidth(1, 0, 0, 0), s.BorderColor(sidebarRule),
			s.Padding(19, 0, 0, 20), s.Align(s.Start), s.Gap(12)).Children(func() {
			circle(32, userColor, userInitials, 12)
			ui.Column().Children(func() {
				label(userName, 14, white).Style(s.FixedLineHeight(18))
				label(userRole, 12, sidebarMuted).Style(s.FixedLineHeight(16))
			})
		})
	})
}

var (
	navItemStyle   = s.Of(s.Height(40), s.Radius(8), s.Padding(0, 0, 0, 16), s.Gap(12), s.Hover(s.Background(navHover)))
	navActiveStyle = s.Of(s.Background(navActive), s.Hover(s.Background(navActive)))
)

func (d *dashboard) navItem(i int, name string) {
	active := func() bool { return d.active.Get() == i }
	ui.ButtonBase().Key(i).FocusRing(false).OnClick(func() { d.active.Set(i) }).
		Style(navItemStyle, s.When(active, navActiveStyle)).Children(func() {
		ui.Box().Style(s.Width(16), s.Height(16), s.Radius(4), s.Background(func() s.Color {
			if active() {
				return navIconActive
			}
			return navIcon
		}))
		label(name, 14, func() s.Color {
			if active() {
				return white
			}
			return sidebarText
		}).Style(s.Grow(1))
		if i == badgeItem {
			ui.Row().Style(s.Height(20), s.Radius(10), s.Padding(0, 7, 0, 7), s.Margin(0, 12, 0, 0), s.Background(badgeBG)).Children(func() {
				label("3", 12, white).Style(s.FontWeight(semibold))
			})
		}
	})
}

// ---- Top bar --------------------------------------------------------------------------------

func (d *dashboard) topbar() {
	ui.Row().Style(s.Height(64), s.NoShrink(true), s.Padding(14, 24, 0, 24), s.Align(s.Start),
		s.Background(white), s.BorderWidth(0, 0, 1, 0), s.BorderColor(rule)).Children(func() {
		ui.Text(func() string { return navItems[d.active.Get()] }).Style(s.FontSize(20), s.FontWeight(semibold),
			s.FixedLineHeight(36), s.SingleLine(true), s.Grow(1), s.Basis(0), s.MinWidth(0))
		ui.TextInput(d.query).Placeholder(searchPlaceholder).Key("search").Label("Search").
			Style(s.Width(280), s.Height(36), s.Radius(8), s.Background(inputBG), s.BorderWidth(1), s.BorderColor(inputBorder))
		// No visible label: the switch's text is its accessible name, as before.
		ui.Switch(d.live, "").Key("live").Label(liveLabel).
			OnChange(func() { d.setLive(d.live.Peek()) }).
			Style(s.Width(40), s.Height(22), s.Radius(11), s.Margin(7, 0, 0, 20))
		ui.Box().Style(s.Width(24), s.Height(24), s.Margin(6, 0, 0, 24)).Children(func() {
			ui.Show(d.live, func() {
				spin := ui.Loop(time.Second, ui.Linear)
				ui.Box().Style(s.Width(24), s.Height(24), s.Radius(6), s.Background(primary),
					s.Rotate(func() float32 { return spin.Get() * 360 }))
			})
		})
		d.exportMenu()
		ui.Row().Style(s.Margin(0, 0, 0, 24)).Children(func() { circle(36, userColor, userInitials, 13) })
	})
}

var (
	menuPanelStyle = s.Of(s.Width(160), s.Padding(4), s.Radius(8), s.Background(cardBG), s.BorderWidth(1), s.BorderColor(rule),
		s.Shadow(s.BoxShadow{Y: 4, Blur: 12, Color: shadowCard}))
	menuItemStyle = s.Of(s.Height(36), s.Padding(0, 0, 0, 12), s.Radius(6), s.Focused(s.Background(menuHover)))
)

// exportMenu is the export button and its menu, MyGo's menu without a look (MenuBase), in the
// spec's look: it opens 4 px below the button, lined up with its start.
func (d *dashboard) exportMenu() {
	m := ui.MenuBase(d.menu)
	m.Trigger.Key("export").Style(s.Margin(0, 0, 0, 36), s.Width(96), s.Height(36), s.Radius(8), s.Background(primary),
		smallShadow, centered).Children(func() {
		label(exportLabel, 14, white).Style(s.FontWeight(semibold))
	})
	m.Popup(func(panel ui.Element) {
		panel.Style(menuPanelStyle)
		for _, name := range menuItems {
			m.Item().Style(menuItemStyle).Children(func() { label(name, 14, textColor) })
		}
	}, ui.Placement{Side: ui.SideBottom, Align: s.Start, Offset: 4})
}

// ---- Overview -------------------------------------------------------------------------------

func (d *dashboard) overview() {
	ui.ScrollView().Key("overview").Style(s.Grow(1), s.Padding(24), s.Gap(16)).Children(func() {
		d.kpis()
		ui.Row().Style(s.Height(320), s.NoShrink(true), s.Gap(16), s.Align(s.Stretch)).Children(func() {
			d.chart()
			d.filtersCard()
		})
		d.ordersCard()
	})
}

func (d *dashboard) kpis() {
	ui.Row().Style(s.Height(112), s.NoShrink(true), s.Gap(16), s.Align(s.Stretch)).Children(func() {
		for k, kpi := range kpis {
			card(ui.Column()).Style(s.Grow(1), s.Basis(0), s.MinWidth(0), s.Padding(18, 0, 0, 20)).Children(func() {
				label(kpi.Label, 13, muted).Style(s.FixedLineHeight(16))
				label(func() string { return kpiValue(k, d.tick.Get()) }, 24, textColor).
					Style(s.FontWeight(bold), s.FixedLineHeight(30), s.Margin(6, 0, 0, 0))
				bg, fg := upBG, upText
				if !kpi.Up {
					bg, fg = downBG, downText
				}
				ui.Row().Style(s.AlignSelf(s.Start), s.Margin(8, 0, 0, 0), s.Height(22), s.Radius(11), s.Padding(0, 8, 0, 8), s.Background(bg)).Children(func() {
					label(kpi.Delta, 12, fg).Style(s.FontWeight(semibold))
				})
				ui.Row().Style(s.Position(s.Absolute), s.Right(20), s.Top(0), s.Height(92), s.Align(s.End), s.Gap(3)).Children(func() {
					for _, h := range kpi.Spark {
						ui.Box().Style(s.Width(6), s.Height(h), s.Radius(2), s.Background(spark))
					}
				})
			})
		}
	})
}

var (
	segmentStyle = s.Of(s.Width(64), s.Height(28), s.Radius(6), centered, s.Checked(s.Background(white), smallShadow))
	barStyle     = s.Of(s.Background(bar), s.Radius(4, 4, 0, 0))
)

func (d *dashboard) chart() {
	card(ui.Box()).Style(s.Grow(1), s.Basis(0), s.MinWidth(0)).Children(func() {
		label(chartTitle, 16, textColor).Style(s.FontWeight(semibold), s.FixedLineHeight(20), s.Position(s.Absolute), s.Left(20), s.Top(20))
		seg := ui.SegmentedBase(d.segment)
		seg.Group.Key("series").Label("Series").Style(s.Position(s.Absolute), s.Right(20), s.Top(16), s.Padding(2), s.Radius(8),
			s.Background(segmentTrack)).Children(func() {
			for i, name := range segments {
				seg.Segment().Style(segmentStyle).Children(func() {
					label(name, 13, func() s.Color {
						if d.segment.Get() == i {
							return textColor
						}
						return muted
					}).Style(s.FontWeight(semibold))
				})
			}
		})
		ui.Box().Style(s.Position(s.Absolute), s.Left(20), s.Top(72), s.Width(600), s.Height(228)).Children(func() {
			for _, y := range []float32{12, 66, 120, 174} {
				ui.Box().Style(s.Position(s.Absolute), s.Left(0), s.Right(0), s.Top(y), s.Height(1), s.Background(grid))
			}
			ui.Row().Style(s.Position(s.Absolute), s.Left(0), s.Top(0), s.Width(600), s.Height(228), s.Align(s.End)).Children(func() {
				for i := range chartBars {
					current := func() float32 { return barHeight(d.segment.Get(), i) }
					ui.Row().Style(s.Width(25), s.Height(228), s.Align(s.End)).Children(func() {
						ui.Show(d.compare, func() {
							ui.Box().Style(s.Margin(0, 0, 0, 3), s.Width(8), s.Height(func() float32 { return previousHeight(d.segment.Get(), i) }),
								s.Background(barPrevious), s.Radius(4, 4, 0, 0))
							ui.Box().Style(barStyle, s.Margin(0, 0, 0, 2), s.Width(8), s.Height(current))
						}, func() {
							ui.Box().Style(barStyle, s.Margin(0, 0, 0, 4), s.Width(17), s.Height(current))
						})
					})
				}
			})
		})
	})
}

func (d *dashboard) filtersCard() {
	card(ui.Column()).Style(s.Width(336), s.NoShrink(true), s.Padding(20)).Children(func() {
		label(filtersTitle, 16, textColor).Style(s.FontWeight(semibold), s.FixedLineHeight(20))
		ui.Column().Style(s.Margin(16, 0, 0, 0)).Children(func() {
			for k, status := range statusAll {
				ui.Row().Style(s.Height(32)).Children(func() {
					ui.Checkbox(d.shown[k], status.Label()).Key(status).Style(s.Gap(12))
				})
			}
		})
		ui.Row().Style(s.Margin(12, 0, 0, 0), s.Height(28)).Children(func() {
			label(compareLabel, 14, textColor).Style(s.Grow(1))
			ui.Switch(d.compare, "").Key("compare").Label(compareLabel).Style(s.Width(40), s.Height(22), s.Radius(11))
		})
		ui.Row().Style(s.Margin(40, 0, 0, 0), s.Justify(s.End), s.Gap(12)).Children(func() {
			ui.Button("").Key("reset").OnClick(func() {
				// A handler's writes are one batch.
				for _, sh := range d.shown {
					sh.Set(true)
				}
				d.compare.Set(false)
				d.segment.Set(0)
				d.query.Set("")
			}).Style(s.Width(100), s.Height(36), s.Radius(8), s.Background(white), s.BorderWidth(1), s.BorderColor(secondaryLine), centered).Children(func() {
				label(resetLabel, 14, textColor).Style(s.FontWeight(semibold))
			})
			ui.PrimaryButton("").Key("apply").Style(s.Width(100), s.Height(36), s.Radius(8), smallShadow, centered).Children(func() {
				label(applyLabel, 14, white).Style(s.FontWeight(semibold))
			})
		})
	})
}

func (d *dashboard) ordersCard() {
	card(ui.Column()).Style(s.NoShrink(true), s.Overflow(s.Clip)).Children(func() {
		ordersHeader(d.sorted, 12)
		ui.For(d.shownOrders, func(o Order) uint32 { return o.Number }, func(o Order) {
			ui.Column().Children(func() { orderRow(&o) })
		})
	})
}

// ---- Messages -------------------------------------------------------------------------------

func (d *dashboard) feed() {
	ui.ScrollView().Key("messages").Style(s.Grow(1), s.Padding(24), s.Gap(12)).Children(func() {
		for i := range d.messages {
			m := &d.messages[i]
			card(ui.Row()).Style(s.Padding(16, 20), s.Align(s.Start), s.NoShrink(true)).Children(func() {
				circle(36, rgb(m.Avatar), m.Initials, 13)
				ui.Column().Style(s.Grow(1), s.Basis(0), s.MinWidth(0), s.Margin(0, 0, 0, 12)).Children(func() {
					ui.Row().Style(s.Height(20), s.Gap(8)).Children(func() {
						label(m.Author, 14, textColor).Style(s.FontWeight(semibold), s.FixedLineHeight(20))
						label(m.Time, 13, muted).Style(s.FixedLineHeight(20))
					})
					ui.Text(m.Body).Style(s.FontSize(14), s.TextColor(textColor), s.FixedLineHeight(20))
				})
			})
		}
	})
}
