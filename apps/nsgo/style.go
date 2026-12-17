package main

// The colors and shared looks of the spec (apps/shared/dashboard.rs), as NSGo styles.

import "github.com/nsgo-dev/nsgo/core"

// rgb makes a color of 0xrrggbb.
func rgb(c uint32) core.Color { return core.RGB(c) }

var (
	pageBG        = rgb(0xf3f4f6)
	cardBG        = rgb(0xffffff)
	textColor     = rgb(0x111827)
	muted         = rgb(0x6b7280)
	rule          = rgb(0xe5e7eb)
	sidebarBG     = rgb(0x111827)
	sidebarText   = rgb(0xd1d5db)
	sidebarMuted  = rgb(0x9ca3af)
	sidebarRule   = rgb(0x1f2937)
	navActive     = rgb(0x1f2937)
	navHover      = rgb(0x374151)
	navIcon       = rgb(0x4b5563)
	navIconActive = rgb(0x818cf8)
	logo          = rgb(0x6366f1)
	badgeBG       = rgb(0xef4444)
	inputBG       = rgb(0xf9fafb)
	inputBorder   = rgb(0xd1d5db)
	primary       = rgb(0x4f46e5)
	white         = rgb(0xffffff)
	userColor     = rgb(0xf59e0b)
	spark         = rgb(0xc7d2fe)
	upBG          = rgb(0xdcfce7)
	upText        = rgb(0x166534)
	downBG        = rgb(0xfee2e2)
	downText      = rgb(0x991b1b)
	segmentTrack  = rgb(0xf3f4f6)
	grid          = rgb(0xeef0f3)
	bar           = rgb(0x6366f1)
	barPrevious   = rgb(0xc7d2fe)
	tableHeaderBG = rgb(0xf9fafb)
	rowRule       = rgb(0xf3f4f6)
	rowHover      = rgb(0xeef2ff)
	track         = rgb(0xe5e7eb)
	// The shadow color 0x111827 at the alphas of SHADOW_CARD and SHADOW_SMALL.
	shadowCard  = core.RGBA(0x111827, 0.10)
	shadowSmall = core.RGBA(0x111827, 0.25)
)

// pt is a length in points.
func pt(v float32) core.Length { return core.Pt(core.Points(v)) }

// edges is CSS's padding and margin shorthand.
func edges(top, right, bottom, left float32) core.Edges {
	return core.Edges{Top: core.Points(top), Right: core.Points(right), Bottom: core.Points(bottom), Left: core.Points(left)}
}

// pad is a padding of n points on every side.
func pad(n float32) core.Edges { return core.All(core.Points(n)) }

// Shared bundles of attributes.
var (
	cardStyle = core.Style{Background: cardBG, CornerRadius: 12, Shadows: []core.BoxShadow{
		{Offset: core.Point{Y: 4}, Blur: 12, Color: shadowCard}}}
	shadowSmallStyle = core.Style{Shadows: []core.BoxShadow{
		{Offset: core.Point{Y: 1}, Blur: 3, Color: shadowSmall}}}
	centered = core.Style{AlignItems: core.AlignCenter, JustifyContent: core.JustifyCenter}
)

// benchTheme is NSGo's theme in the spec's colors: the primary as the accent (switches, check
// marks, primary buttons), its text colors and an 8 px radius.
func benchTheme() *core.Theme {
	t := core.DefaultTheme()
	t.Radius = 8
	for _, p := range []*core.Palette{&t.Light, &t.Dark} {
		p.Accent = primary
		p.AccentHover = primary
		p.AccentPressed = primary
		p.AccentText = white
		p.Text = textColor
		p.TextMuted = muted
		p.Border = inputBorder
		p.SetColor("accentFill", primary)
		p.SetColor("track", inputBorder)
		p.SetColor("knob", white)
	}
	t.Light.Background = pageBG
	t.Light.Surface = cardBG
	return t
}

// card gives a view the look of every card: white, radius 12 and SHADOW_CARD.
func card(v core.View) core.View {
	v.Style = cardStyle.Merge(v.Style)
	return v
}

// pts is a size in points.
func pts(v float32) core.Points { return core.Points(v) }

// label is a line of text in a size and color, cut to one line.
func label(content string, size core.Points, c core.Color) core.Text {
	return core.Text{Content: content, Style: core.Style{FontSize: size, Color: c, WhiteSpace: core.WhiteSpaceNoWrap, NumberOfLines: 1}}
}

// circle is a round avatar of size d with white initials.
func circle(d float32, c core.Color, initials string, size core.Points) core.Node {
	return core.View{Style: core.Style{Width: pt(d), Height: pt(d), CornerRadius: pts(d / 2),
		Background: c, FlexShrink: core.NoShrink}.Merge(centered), Children: []core.Node{
		core.Text{Content: initials, Style: core.Style{FontSize: size, Color: white, FontWeight: core.FontWeightSemibold}},
	}}
}
