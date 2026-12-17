package main

// The parts of the orders that the app's table and the list scenario share: the header with its
// sorting title, and a row.

import "github.com/nsgo-dev/nsgo/core"

// ordersHeader builds the header of the orders, 44 px with its bottom rule: the column titles
// and the AMOUNT title, a press that toggles sorted. radius rounds its top corners.
func ordersHeader(sorted *core.Signal[bool], radius core.Points) core.Node {
	head := func(str string, width float32) core.Node {
		return core.Text{Content: str, Style: core.Style{FontSize: 12, Color: muted, Width: pt(width),
			FontWeight: core.FontWeightSemibold, WhiteSpace: core.WhiteSpaceNoWrap}}
	}
	return core.View{Style: core.Style{Height: pt(44), Padding: edges(0, 24, 0, 24),
		Background: tableHeaderBG, Borders: edges(0, 0, 1, 0), BorderColor: rule,
		CornerRadii: core.Corners{TopLeft: radius, TopRight: radius}, Direction: core.Row,
		AlignItems: core.AlignCenter}, Children: []core.Node{
		head(columns[0], 116),
		head(columns[1], 300),
		head(columns[2], 160),
		core.Text{Content: columns[3], Style: core.Style{FlexGrow: 1, FontSize: 12, Color: muted,
			FontWeight: core.FontWeightSemibold, WhiteSpace: core.WhiteSpaceNoWrap}},
		core.View{OnPress: func(core.PressEvent) { sorted.Set(!sorted.Get()) }, Role: core.RoleButton,
			Style: core.Style{Width: pt(120), Height: core.Pct(100), JustifyContent: core.JustifyEnd,
				AlignItems: core.AlignCenter, Direction: core.Row}, Children: []core.Node{
				core.Text{Content: columns[4], Style: core.Style{FontSize: 12,
					FontWeight: core.FontWeightSemibold, WhiteSpace: core.WhiteSpaceNoWrap},
					StyleFunc: func() core.Style {
						c := muted
						if sorted.Get() {
							c = primary
						}
						return core.Style{Color: c}
					}},
			}},
	}}
}

var orderRowStyle = core.Style{Height: pt(52), Padding: edges(0, 24, 0, 24), Borders: edges(0, 0, 1, 0),
	BorderColor: rowRule, Background: cardBG, Direction: core.Row, AlignItems: core.AlignCenter,
	Hover: &core.Style{Background: rowHover}}

// orderRow builds the row of an order: 52 px with its bottom rule, ROW_HOVER under the pointer.
// item reads the order again wherever the row shows it, so a cell of a virtual list shows the
// order at its index after the list scrolls or sorts.
func orderRow(item func() Order) core.Node {
	status := func() Status { return item().Status }
	pillBG := func() core.Color { bg, _ := status().Colors(); return rgb(bg) }
	pillText := func() core.Color { _, fg := status().Colors(); return rgb(fg) }
	return core.View{Style: orderRowStyle, Children: []core.Node{
		core.Text{ContentFunc: func() string { o := item(); return o.NumberText() },
			Style: core.Style{FontSize: 14, Color: muted, Width: pt(116), WhiteSpace: core.WhiteSpaceNoWrap}},
		core.View{Style: core.Style{Width: pt(300), Gap: 12, Direction: core.Row, AlignItems: core.AlignCenter},
			Children: []core.Node{
				avatar(func() (core.Color, string) { o := item(); return rgb(o.Avatar), o.Initials }, 28, 11),
				core.Text{ContentFunc: func() string { return item().Customer }, Style: core.Style{FontSize: 14,
					Color: textColor, WhiteSpace: core.WhiteSpaceNoWrap}},
			}},
		core.View{Style: core.Style{Width: pt(160), Direction: core.Row, AlignItems: core.AlignCenter},
			Children: []core.Node{
				core.View{Style: core.Style{Height: pt(22), CornerRadius: 11,
					Padding: edges(0, 10, 0, 10), JustifyContent: core.JustifyCenter},
					StyleFunc: func() core.Style { return core.Style{Background: pillBG()} },
					Children: []core.Node{
						core.Text{ContentFunc: func() string { return status().Label() },
							Style:     core.Style{FontSize: 12, FontWeight: core.FontWeightSemibold},
							StyleFunc: func() core.Style { return core.Style{Color: pillText()} }},
					}},
			}},
		core.View{Style: core.Style{FlexGrow: 1, FlexBasis: pt(0), MinWidth: pt(0), Direction: core.Row,
			AlignItems: core.AlignCenter}, Children: []core.Node{
			core.View{Style: core.Style{Width: pt(120), Height: pt(6), CornerRadius: 3,
				Background: track}, Children: []core.Node{
				core.View{StyleFunc: func() core.Style {
					return core.Style{Width: pt(120 * float32(item().Progress) / 100), Height: pt(6),
						CornerRadius: 3, Background: primary}
				}},
			}},
		}},
		core.Text{ContentFunc: func() string { o := item(); return o.Amount() }, Style: core.Style{FontSize: 14,
			Color: textColor, FontWeight: core.FontWeightSemibold, Width: pt(120),
			TextAlign: core.TextAlignEnd, WhiteSpace: core.WhiteSpaceNoWrap}},
	}}
}

// avatar is a round avatar of size d with white initials, both from the order it shows.
func avatar(get func() (core.Color, string), d float32, size core.Points) core.Node {
	return core.View{Style: core.Style{Width: pt(d), Height: pt(d), CornerRadius: pts(d / 2),
		FlexShrink: core.NoShrink, AlignItems: core.AlignCenter, JustifyContent: core.JustifyCenter},
		StyleFunc: func() core.Style { c, _ := get(); return core.Style{Background: c} },
		Children: []core.Node{
			core.Text{ContentFunc: func() string { _, initials := get(); return initials },
				Style: core.Style{FontSize: size, Color: white, FontWeight: core.FontWeightSemibold}},
		}}
}
