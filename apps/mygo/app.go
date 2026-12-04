package main

// The app scenario: the dashboard of apps/shared/dashboard.rs as one view function of the
// app's state, the way MyGo's guides build a window (docs/ui/views.md). The view runs for every
// frame; every order row and message card is a real element (no virtualization).

import (
	"time"

	"github.com/egoist/mygo/ui"
)

// dashboard is the state of the app scenario.
type dashboard struct {
	theme    *ui.Theme
	orders   []Order
	messages []Message

	active  int
	query   string
	shown   [4]bool
	sorted  bool
	compare bool
	segment int
	menu    bool

	live      bool
	liveSince time.Time

	// shownOrders are the orders that pass the filters, in the order the table shows them.
	// They are computed again when a filter, the search or the sorting changes, as the guides
	// compute search results when the input reports Changed.
	shownOrders []Order
}

func newDashboard(count int) *dashboard {
	d := &dashboard{
		theme:    benchTheme(),
		orders:   orders(count),
		messages: messages(count),
		shown:    [4]bool{true, true, true, true},
	}
	d.arrange()
	return d
}

// arrange computes the orders the table shows from the filters, the search and the sorting.
func (d *dashboard) arrange() {
	passing := make([]Order, 0, len(d.orders))
	for i := range d.orders {
		if visible(&d.orders[i], &d.shown, d.query) {
			passing = append(passing, d.orders[i])
		}
	}
	d.shownOrders = arranged(passing, d.sorted)
}

// tick is the live tick: 0 while live updates are off, then one more every 100 ms.
func (d *dashboard) tick(c *ui.Context) uint64 {
	if !d.live {
		return 0
	}
	interval := liveIntervalMS * time.Millisecond
	elapsed := c.Now().Sub(d.liveSince)
	// A frame at the next tick, as a clock asks for one at its next second.
	c.After(interval - elapsed%interval)
	return uint64(elapsed/interval) + 1
}

func (d *dashboard) view(c *ui.Context) {
	c.SetTheme(d.theme)
	ui.Row(c).Fill().AlignItems(ui.Stretch).Background(pageBG).Children(func() {
		d.sidebar(c)
		ui.Column(c).Grow(1).Basis(0).MinWidth(0).Children(func() {
			d.topbar(c)
			switch pageOf(d.active) {
			case PageOverview:
				d.overview(c)
			case PageMessages:
				d.feed(c)
			default:
				ui.Scroll(c.Key("empty")).Grow(1).PaddingTop(72).AlignItems(ui.Center).Children(func() {
					label(c, emptyLabel, 14, muted)
				})
			}
		})
	})
}

// ---- Sidebar --------------------------------------------------------------------------------

func (d *dashboard) sidebar(c *ui.Context) {
	ui.Column(c).Width(240).Shrink(0).Background(sidebarBG).Children(func() {
		ui.Row(c).Height(80).PaddingLeft(20).PaddingTop(18).AlignItems(ui.Start).Gap(12).Children(func() {
			ui.Box(c).Size(28, 28).Radius(8).Background(logo)
			label(c, appName, 16, white).FontWeight(bold).FixedLineHeight(28)
		})
		ui.Column(c).PaddingX(12).Gap(4).Children(func() {
			for i, name := range navItems {
				d.navItem(c, i, name)
			}
		})
		ui.Spacer(c)
		ui.Row(c).Height(80).BorderWidth(1, 0, 0, 0).BorderColor(sidebarRule).
			PaddingLeft(20).PaddingTop(19).AlignItems(ui.Start).Gap(12).Children(func() {
			circle(c, 32, userColor, userInitials, 12)
			ui.Column(c).Children(func() {
				label(c, userName, 14, white).FixedLineHeight(18)
				label(c, userRole, 12, sidebarMuted).FixedLineHeight(16)
			})
		})
	})
}

func (d *dashboard) navItem(c *ui.Context, i int, name string) {
	active := d.active == i
	item := ui.ButtonBase(c.Key(i)).Height(40).Radius(8).PaddingLeft(16).Gap(12).FocusRing(false)
	switch {
	case active:
		item.Background(navActive)
	case item.Hovered():
		item.Background(navHover)
	}
	item.Children(func() {
		icon, text := navIcon, sidebarText
		if active {
			icon, text = navIconActive, white
		}
		ui.Box(c).Size(16, 16).Radius(4).Background(icon)
		label(c, name, 14, text).Grow(1)
		if i == badgeItem {
			ui.Row(c).Height(20).Radius(10).PaddingX(7).MarginRight(12).Background(badgeBG).Children(func() {
				label(c, "3", 12, white).FontWeight(semibold)
			})
		}
	})
	if item.Clicked() {
		d.active = i
	}
}

// ---- Top bar --------------------------------------------------------------------------------

func (d *dashboard) topbar(c *ui.Context) {
	ui.Row(c).Height(64).Shrink(0).PaddingX(24).PaddingTop(14).AlignItems(ui.Start).
		Background(white).BorderWidth(0, 0, 1, 0).BorderColor(rule).Children(func() {
		ui.Text(c, navItems[d.active]).FontSize(20).FontWeight(semibold).FixedLineHeight(36).
			SingleLine().Grow(1).Basis(0).MinWidth(0)
		if ui.TextInput(c.Key("search"), &d.query).Placeholder(searchPlaceholder).Label("Search").
			Size(280, 36).Radius(8).Background(inputBG).Border(1, inputBorder).Changed() {
			d.arrange()
		}
		if ui.Switch(c.Key("live"), &d.live).Label(liveLabel).Size(40, 22).Radius(11).
			MarginLeft(20).MarginTop(7).Changed() && d.live {
			d.liveSince = c.Now()
		}
		ui.Box(c).Size(24, 24).MarginLeft(24).MarginTop(6).Children(func() {
			if d.live {
				spinner := ui.Box(c).Size(24, 24).Radius(6).Background(primary)
				spinner.Rotate(spinner.Loop("spin", time.Second, ui.Linear) * 360)
			}
		})
		d.exportMenu(c)
		ui.Row(c).MarginLeft(24).Children(func() { circle(c, 36, userColor, userInitials, 13) })
	})
}

// exportMenu is the export button and its menu, MyGo's menu without a look (MenuBase), in the
// spec's look: it opens below the button, lined up with its start.
func (d *dashboard) exportMenu(c *ui.Context) {
	m := ui.MenuBase(c.Key("export"), &d.menu)
	m.Trigger.MarginLeft(36).Size(96, 36).Radius(8).Background(primary).Shadow(0, 1, 3, 0, shadowSmall).
		Center().Children(func() {
		label(c, exportLabel, 14, white).FontWeight(semibold)
	})
	m.Popup(func(panel ui.Element) {
		panel.MarginTop(4).Width(160).Padding(4).Radius(8).Background(cardBG).Border(1, rule).
			Shadow(0, 4, 12, 0, shadowCard)
		for _, name := range menuItems {
			item := m.Item().Height(36).PaddingLeft(12).Radius(6)
			if item.Highlighted() {
				item.Background(menuHover)
			}
			item.Children(func() { label(c, name, 14, textColor) })
		}
	})
}

// ---- Overview -------------------------------------------------------------------------------

func (d *dashboard) overview(c *ui.Context) {
	ui.Scroll(c.Key("overview")).Grow(1).Padding(24).Gap(16).Children(func() {
		d.kpis(c)
		ui.Row(c).Height(320).Shrink(0).Gap(16).AlignItems(ui.Stretch).Children(func() {
			d.chart(c)
			d.filters(c)
		})
		d.ordersCard(c)
	})
}

func (d *dashboard) kpis(c *ui.Context) {
	tick := d.tick(c)
	ui.Row(c).Height(112).Shrink(0).Gap(16).AlignItems(ui.Stretch).Children(func() {
		for k, kpi := range kpis {
			card(ui.Column(c)).Grow(1).Basis(0).MinWidth(0).PaddingLeft(20).PaddingTop(18).Children(func() {
				label(c, kpi.Label, 13, muted).FixedLineHeight(16)
				label(c, kpiValue(k, tick), 24, textColor).FontWeight(bold).FixedLineHeight(30).MarginTop(6)
				bg, fg := upBG, upText
				if !kpi.Up {
					bg, fg = downBG, downText
				}
				ui.Row(c).AlignSelf(ui.Start).MarginTop(8).Height(22).Radius(11).PaddingX(8).Background(bg).Children(func() {
					label(c, kpi.Delta, 12, fg).FontWeight(semibold)
				})
				ui.Row(c).Absolute().Right(20).Top(0).Height(92).AlignItems(ui.End).Gap(3).Children(func() {
					for _, h := range kpi.Spark {
						ui.Box(c).Size(6, h).Radius(2).Background(spark)
					}
				})
			})
		}
	})
}

func (d *dashboard) chart(c *ui.Context) {
	card(ui.Box(c)).Grow(1).Basis(0).MinWidth(0).Children(func() {
		label(c, chartTitle, 16, textColor).FontWeight(semibold).FixedLineHeight(20).Absolute().Left(20).Top(20)
		seg := ui.SegmentedBase(c.Key("series"), &d.segment, len(segments))
		seg.Track.Absolute().Right(20).Top(16).Padding(2).Radius(8).Background(segmentTrack).Label("Series").Children(func() {
			for i, name := range segments {
				s := seg.Segment(i).Size(64, 28).Radius(6).Center()
				color := muted
				if i == d.segment {
					s.Background(white).Shadow(0, 1, 3, 0, shadowSmall)
					color = textColor
				}
				s.Children(func() { label(c, name, 13, color).FontWeight(semibold) })
			}
		})
		ui.Box(c).Absolute().Left(20).Top(72).Size(600, 228).Children(func() {
			for _, y := range []float32{12, 66, 120, 174} {
				ui.Box(c).Absolute().Left(0).Right(0).Top(y).Height(1).Background(grid)
			}
			ui.Row(c).Absolute().Left(0).Top(0).Size(600, 228).AlignItems(ui.End).Children(func() {
				for i := range chartBars {
					ui.Row(c).Size(25, 228).AlignItems(ui.End).Children(func() {
						if d.compare {
							ui.Box(c).MarginLeft(3).Size(8, previousHeight(d.segment, i)).Radius(4, 4, 0, 0).Background(barPrevious)
							ui.Box(c).MarginLeft(2).Size(8, barHeight(d.segment, i)).Radius(4, 4, 0, 0).Background(bar)
						} else {
							ui.Box(c).MarginLeft(4).Size(17, barHeight(d.segment, i)).Radius(4, 4, 0, 0).Background(bar)
						}
					})
				}
			})
		})
	})
}

func (d *dashboard) filters(c *ui.Context) {
	card(ui.Column(c)).Width(336).Shrink(0).Padding(20).Children(func() {
		label(c, filtersTitle, 16, textColor).FontWeight(semibold).FixedLineHeight(20)
		ui.Column(c).MarginTop(16).Children(func() {
			for k, status := range statusAll {
				ui.Row(c).Height(32).Children(func() {
					if ui.Checkbox(c.Key(status), &d.shown[k], status.Label()).Gap(12).Changed() {
						d.arrange()
					}
				})
			}
		})
		ui.Row(c).MarginTop(12).Height(28).Children(func() {
			label(c, compareLabel, 14, textColor).Grow(1)
			ui.Switch(c.Key("compare"), &d.compare).Label(compareLabel).Size(40, 22).Radius(11)
		})
		ui.Row(c).MarginTop(40).Justify(ui.End).Gap(12).Children(func() {
			reset := ui.Button(c.Key("reset"), "").Size(100, 36).Radius(8).Background(white).
				Border(1, secondaryLine).Center().Children(func() {
				label(c, resetLabel, 14, textColor).FontWeight(semibold)
			})
			if reset.Clicked() {
				d.shown = [4]bool{true, true, true, true}
				d.compare = false
				d.segment = 0
				d.query = ""
				d.arrange()
			}
			ui.PrimaryButton(c.Key("apply"), "").Size(100, 36).Radius(8).Shadow(0, 1, 3, 0, shadowSmall).
				Center().Children(func() {
				label(c, applyLabel, 14, white).FontWeight(semibold)
			})
		})
	})
}

func (d *dashboard) ordersCard(c *ui.Context) {
	card(ui.Column(c)).Shrink(0).Clip().Children(func() {
		sorted := d.sorted
		ordersHeader(c, &d.sorted, 12)
		if d.sorted != sorted {
			d.arrange()
		}
		for i := range d.shownOrders {
			o := &d.shownOrders[i]
			ui.Column(c.Key(o.Number)).Children(func() { orderRow(c, o) })
		}
	})
}

// ---- Messages -------------------------------------------------------------------------------

func (d *dashboard) feed(c *ui.Context) {
	ui.Scroll(c.Key("messages")).Grow(1).Padding(24).Gap(12).Children(func() {
		for i := range d.messages {
			m := &d.messages[i]
			card(ui.Row(c)).Padding(16, 20).AlignItems(ui.Start).Shrink(0).Children(func() {
				circle(c, 36, rgb(m.Avatar), m.Initials, 13)
				ui.Column(c).Grow(1).Basis(0).MinWidth(0).MarginLeft(12).Children(func() {
					ui.Row(c).Height(20).Gap(8).Children(func() {
						label(c, m.Author, 14, textColor).FontWeight(semibold).FixedLineHeight(20)
						label(c, m.Time, 13, muted).FixedLineHeight(20)
					})
					ui.Text(c, m.Body).FontSize(14).TextColor(textColor).FixedLineHeight(20)
				})
			})
		}
	})
}
