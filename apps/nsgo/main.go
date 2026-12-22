// Command gui-bench.nsgo is gui-bench's dashboard in NSGo: an app of signals whose elements
// NSGo lays out and draws with GTK 4 on Linux.
//
//	gui-bench.nsgo [--scenario app|list] [--rows N]
//
// GTK names the Wayland app id after the executable, so build.sh builds it as
// target/release/gui-bench.nsgo and links target/release/nsgo-bench to it.
package main

import (
	"errors"
	"fmt"
	"os"
	"strconv"
	"strings"

	"github.com/nsgo-dev/nsgo"
	"github.com/nsgo-dev/nsgo/core"
	"github.com/nsgo-dev/nsgo/desktop"
)

const usage = "[--scenario app|list] [--rows N]"

// scenario is the command line: the list scenario or the app, and the row count.
type scenario struct {
	list  bool
	count int
}

func (s scenario) title() string {
	if s.list {
		return "gui-bench list"
	}
	return "gui-bench app"
}

// parseArgs reads the arguments after the program name as apps/shared/cli.rs does.
func parseArgs(args []string) (scenario, error) {
	name, count := "app", 100
	for i := 0; i < len(args); i++ {
		arg := args[i]
		option, inline, hasInline := strings.Cut(arg, "=")
		value := func() (string, error) {
			if hasInline {
				return inline, nil
			}
			if i+1 >= len(args) {
				return "", fmt.Errorf("%s needs a value", option)
			}
			i++
			return args[i], nil
		}
		switch option {
		case "--scenario":
			v, err := value()
			if err != nil {
				return scenario{}, err
			}
			name = v
		case "--rows":
			v, err := value()
			if err != nil {
				return scenario{}, err
			}
			n, err := strconv.ParseUint(v, 10, 63)
			if err != nil {
				return scenario{}, fmt.Errorf("--rows takes a whole number, got `%s`", v)
			}
			count = int(n)
		default:
			return scenario{}, fmt.Errorf("unknown argument `%s`", arg)
		}
	}
	switch name {
	case "app":
		return scenario{count: count}, nil
	case "list":
		return scenario{list: true, count: count}, nil
	}
	return scenario{}, errors.New("unknown scenario `" + name + "`")
}

func main() {
	const prog = "nsgo-bench"
	s, err := parseArgs(os.Args[1:])
	if err != nil {
		fmt.Fprintf(os.Stderr, "%s: %v\nusage: %s %s\n", prog, err, prog, usage)
		os.Exit(2)
	}
	fmt.Fprintf(os.Stderr, "%s: %+v\n", prog, s)

	var app func(cx *core.Scope) core.Node
	if s.list {
		l := newList
		app = func(cx *core.Scope) core.Node { return l(cx, s.count).view() }
	} else {
		app = func(cx *core.Scope) core.Node { return newDashboard(cx, s.count).view() }
	}
	root := func(cx *core.Scope) core.Node {
		cx.SetTheme(benchTheme())
		desktop.SetTitle(cx, s.title())
		// The spec draws the whole window, its top bar included, so no system window control sits
		// over the top right corner where the orders' sorting title of the list scenario is.
		desktop.SetWindowControls(cx, desktop.WindowControls{Hidden: true})
		return app(cx)
	}
	// The window has no frame, so the content starts at the top of the window as the spec's
	// coordinates assume, and the app is light as the spec's colors are.
	nsgo.Run(root, nsgo.WindowSize(1280, 800), nsgo.WindowTitleBar(core.TitleBarHidden, 0),
		nsgo.Appearance(core.AppearanceLight))
}
