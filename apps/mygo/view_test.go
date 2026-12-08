package main

// The views in MyGo's headless tester (ui.NewTester, docs/ui/testing.md): what the spec's
// interactions do, and where some parts land. With MYGO_BENCH_SNAPSHOTS=dir the tests also
// write PNGs of the frames to dir.

import (
	"image/png"
	"math"
	"os"
	"path/filepath"
	"testing"
	"time"

	"github.com/egoist/mygo/ui"
)

func snapshot(t *testing.T, tt *ui.Tester, name string) {
	dir := os.Getenv("MYGO_BENCH_SNAPSHOTS")
	if dir == "" {
		return
	}
	f, err := os.Create(filepath.Join(dir, name+".png"))
	if err != nil {
		t.Fatal(err)
	}
	defer f.Close()
	if err := png.Encode(f, tt.Image()); err != nil {
		t.Fatal(err)
	}
}

func near(t *testing.T, what string, got, want float32) {
	t.Helper()
	if math.Abs(float64(got-want)) > 1.5 {
		t.Errorf("%s at %g, want %g", what, got, want)
	}
}

func TestDashboard(t *testing.T) {
	d := newDashboard(100)
	tt := ui.NewTester(d.view, 1280, 800)
	snapshot(t, tt, "overview")

	// Positions of the spec.
	if r, ok := tt.Find("Export"); ok {
		near(t, "Export center x", r.X+r.W/2, 1148)
		near(t, "Export center y", r.Y+r.H/2, 32)
	} else {
		t.Error("no Export")
	}
	if r, ok := tt.Find("Revenue"); ok {
		near(t, "Revenue x", r.X, 284)
	}
	if r, ok := tt.Find("#10200"); ok {
		near(t, "first row center y", r.Y+r.H/2, 596+26)
		near(t, "order x", r.X, 288)
	} else {
		t.Error("no first row")
	}
	if r, ok := tt.Find("Paid"); ok {
		// 1.0 finds the check box labeled Paid: its 16 px box, the gap of 12, then the label.
		near(t, "Paid checkbox label x", r.X+16+12, 968)
		near(t, "Paid row center y", r.Y+r.H/2, 288)
	}

	// The search filters the orders.
	if err := tt.Click("Search"); err != nil {
		t.Fatal(err)
	}
	tt.Type("olivia")
	if !tt.HasText("Olivia Schmidt") || tt.HasText("Lucas Kowalski") {
		t.Error("search does not filter")
	}
	snapshot(t, tt, "search")

	// Reset clears it; a checkbox hides a status.
	if err := tt.Click(resetLabel); err != nil {
		t.Fatal(err)
	}
	if d.query.Peek() != "" || !tt.HasText("Lucas Kowalski") {
		t.Error("reset")
	}
	if err := tt.Click("Refunded"); err != nil {
		t.Fatal(err)
	}
	if d.shown[3].Peek() || tt.HasText("#10201") {
		t.Error("the Refunded checkbox does not filter")
	}
	tt.Click("Refunded")

	// Sorting by amount.
	if err := tt.Click("Sort by amount"); err != nil {
		t.Fatal(err)
	}
	if !d.sorted.Peek() || d.shownOrders.Peek()[0].Cents < d.shownOrders.Peek()[1].Cents {
		t.Error("sort")
	}
	tt.Click("Sort by amount")

	// Segments and compare.
	if err := tt.Click("Week"); err != nil || d.segment.Peek() != 1 {
		t.Error("segment", err)
	}
	tt.ClickAt(ui.Point{X: 1216, Y: 426}) // the switch of the compare row
	if !d.compare.Peek() {
		t.Error("compare")
	}
	snapshot(t, tt, "compare")
	tt.Click(resetLabel)
	if d.segment.Peek() != 0 || d.compare.Peek() {
		t.Error("reset of segment and compare")
	}

	// Live updates tick every 100 ms and stop when off.
	if err := tt.Click(liveLabel); err != nil || !d.live.Peek() {
		t.Fatal("live", err)
	}
	tt.Advance(250 * time.Millisecond)
	if !tt.HasText(kpiValue(0, 3)) {
		t.Errorf("live tick: %q", tt.Texts()[:20])
	}
	snapshot(t, tt, "live")
	tt.Click(liveLabel)
	if !tt.HasText(kpis[0].Value) {
		t.Error("live off does not reset")
	}

	// The export menu.
	if err := tt.Click(exportLabel); err != nil || !d.menu.Peek() {
		t.Fatal("menu", err)
	}
	if r, ok := tt.Find(menuItems[0]); ok {
		near(t, "menu item x", r.X, 1116)
		near(t, "first item center y", r.Y+r.H/2, 54+4+18)
		tt.MoveTo(ui.Point{X: r.X + 20, Y: 54 + 4 + 36 + 18})
	} else {
		t.Error("menu shows no items")
	}
	snapshot(t, tt, "menu")
	if err := tt.Click(menuItems[1]); err != nil || d.menu.Peek() {
		t.Error("choosing an item closes the menu", err)
	}

	// Pages.
	if err := tt.Click(navItems[messagesItem]); err != nil || d.active.Peek() != messagesItem {
		t.Fatal("messages", err)
	}
	if !tt.HasText(message(0).Body) {
		t.Error("messages page")
	}
	snapshot(t, tt, "messages")
	tt.Click(navItems[2])
	if !tt.HasText(emptyLabel) {
		t.Error("empty page")
	}
	if r, ok := tt.Find(emptyLabel); ok {
		near(t, "empty text center x", r.X+r.W/2, 760)
		near(t, "empty text top", r.Y, 136)
	}
	snapshot(t, tt, "empty")
}

func TestList(t *testing.T) {
	l := newList(10000)
	tt := ui.NewTester(l.view, 1280, 800)
	if r, ok := tt.Find("#10200"); !ok {
		t.Fatal("no first row")
	} else {
		near(t, "first row center y", r.Y+r.H/2, 44+26)
	}
	if tt.HasText("#10300") {
		t.Error("the list builds rows off screen")
	}
	snapshot(t, tt, "list")
	if err := tt.Click("Sort by amount"); err != nil {
		t.Fatal(err)
	}
	if first := order(int(listOrder(10000, true)[0])); !tt.HasText(first.NumberText()) {
		t.Error("sorted list")
	}
	snapshot(t, tt, "list-sorted")
}
