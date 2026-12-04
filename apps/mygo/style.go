package main

// The colors and shared looks of the spec (apps/shared/dashboard.rs), and the theme the
// widgets take them from.

import "github.com/egoist/mygo/ui"

// rgb makes a ui.Color of 0xrrggbb.
func rgb(c uint32) ui.Color { return ui.RGB(uint8(c>>16), uint8(c>>8), uint8(c)) }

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
	shadowCard  = ui.RGBA(0x11, 0x18, 0x27, 0.10)
	shadowSmall = ui.RGBA(0x11, 0x18, 0x27, 0.25)
)

const (
	semibold = 600
	bold     = 700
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
func card(e ui.Element) ui.Element {
	return e.Background(cardBG).Radius(12).Shadow(0, 4, 12, 0, shadowCard)
}

// label is a line of text in a size and color.
func label(c *ui.Context, s string, size float32, color ui.Color) ui.Element {
	return ui.Text(c, s).FontSize(size).TextColor(color).SingleLine()
}

// circle is a round avatar of size d with white initials.
func circle(c *ui.Context, d float32, color ui.Color, initials string, size float32) {
	ui.Row(c).Size(d, d).Radius(d / 2).Background(color).Center().Shrink(0).Children(func() {
		label(c, initials, size, white).FontWeight(semibold)
	})
}
