package main

// The colors and shared looks of the spec (apps/shared/dashboard.rs), and the theme the
// widgets take them from.

import (
	s "github.com/egoist/mygo/style"
	"github.com/egoist/mygo/ui"
)

// rgb makes a style.Color of 0xrrggbb.
func rgb(c uint32) s.Color { return s.RGB(uint8(c>>16), uint8(c>>8), uint8(c)) }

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
	secondaryLine = rgb(0xd1d5db)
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
	menuHover     = rgb(0xf3f4f6)
	// The shadow color 0x111827 at the alphas of SHADOW_CARD and SHADOW_SMALL.
	shadowCard  = s.RGBA(0x11, 0x18, 0x27, 0.10)
	shadowSmall = s.RGBA(0x11, 0x18, 0x27, 0.25)
)

const (
	semibold = s.Weight(600)
	bold     = s.Weight(700)
)

// Shared bundles of attributes.
var (
	cardStyle   = s.Of(s.Background(cardBG), s.Radius(12), s.Shadow(s.BoxShadow{Y: 4, Blur: 12, Color: shadowCard}))
	smallShadow = s.Shadow(s.BoxShadow{Y: 1, Blur: 3, Color: shadowSmall})
	centered    = s.Of(s.Align(s.Center), s.Justify(s.Center))
)

// benchTheme is the light theme in the spec's colors: the primary as the accent (switches,
// check boxes, primary buttons), its text colors and a 14 px font.
func benchTheme() *ui.Theme {
	t := ui.LightTheme().WithAccent(primary)
	t.Background = pageBG
	t.Text = textColor
	t.TextMuted = muted
	t.InactiveAccent = t.Accent
	t.FontSize = 14
	return t
}

// card gives an element the look of every card: white, radius 12 and SHADOW_CARD.
func card(e ui.Element) ui.Element { return e.Style(cardStyle) }

// label is a line of text in a size and color: a string, or a function giving one.
func label[V ui.StringValue, C s.ColorValue](v V, size float32, color C) ui.Element {
	return ui.Text(v).Style(s.FontSize(size), s.TextColor(color), s.SingleLine(true))
}

// circle is a round avatar of size d with white initials.
func circle(d float32, color s.Color, initials string, size float32) {
	ui.Row().Style(s.Width(d), s.Height(d), s.Radius(d/2), s.Background(color), centered, s.NoShrink(true)).Children(func() {
		label(initials, size, white).Style(s.FontWeight(semibold))
	})
}
