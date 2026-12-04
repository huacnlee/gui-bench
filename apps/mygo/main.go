// Command gui-bench.mygo is gui-bench's dashboard in MyGo's native UI (package ui): no web
// page, a view function of the app's state that MyGo lays out and draws on the GPU.
//
//	gui-bench.mygo [--scenario app|list] [--rows N]
//
// On Linux MyGo shows the view in a GtkGLArea of a GTK 3 window and draws it with OpenGL;
// GTK names the Wayland app id after the executable, so build.sh builds it as
// target/release/gui-bench.mygo and links target/release/mygo-bench to it.
package main

import (
	"errors"
	"fmt"
	"log"
	"os"
	"strconv"
	"strings"

	"github.com/egoist/mygo"
	"github.com/egoist/mygo/ui"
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
	const prog = "mygo-bench"
	s, err := parseArgs(os.Args[1:])
	if err != nil {
		fmt.Fprintf(os.Stderr, "%s: %v\nusage: %s %s\n", prog, err, prog, usage)
		os.Exit(2)
	}
	fmt.Fprintf(os.Stderr, "%s: %+v\n", prog, s)

	var view func(c *ui.Context)
	if s.list {
		view = newList(s.count).view
	} else {
		view = newDashboard(s.count).view
	}
	mygo.App.WhenReady(func() {
		mygo.NewWindow(mygo.WindowOptions{
			Title:          s.title(),
			Width:          1280,
			Height:         800,
			UseContentSize: true,
			// No title bar, so the view starts at the top of the window as the spec's
			// coordinates assume.
			Frameless: true,
			Content:   ui.View(view),
		})
	})
	if err := mygo.App.Run(); err != nil {
		log.Fatal(err)
	}
}
