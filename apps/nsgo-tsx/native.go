package main

// The Go side of the TSX app: the command line's values, which a TSX app has no arguments for,
// and the spec's colors over NSGo's theme.

import (
	"github.com/nsgo-dev/nsgo-tsx/pkg/tsx"
	"github.com/nsgo-dev/nsgo/core"
)

// args is the command line main read.
var args = scenario{count: 100}

// setArgs hands the command line to the TSX.
func setArgs(s scenario) { args = s }

func init() {
	tsx.RegisterFunctions("guibench/native", map[string]any{
		"scenario": func() string {
			if args.list {
				return "list"
			}
			return "app"
		},
		"rows": func() int { return args.count },
	})
}

// rgb makes a color of 0xrrggbb.
func rgb(c uint32) core.Color { return core.RGB(c) }

var (
	textColor   = rgb(0x111827)
	muted       = rgb(0x6b7280)
	inputBorder = rgb(0xd1d5db)
	primary     = rgb(0x4f46e5)
	white       = rgb(0xffffff)
	pageBG      = rgb(0xf3f4f6)
	cardBG      = rgb(0xffffff)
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
