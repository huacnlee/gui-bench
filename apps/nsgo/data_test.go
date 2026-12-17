package main

// testdata/dashboard.golden is what apps/shared/dashboard.rs prints for a few inputs (a scratch
// Rust program that includes dashboard.rs and prints the lines below); the Go port must print
// the same lines.

import (
	"fmt"
	"os"
	"strings"
	"testing"
)

func golden() []string {
	var out []string
	p := func(format string, args ...any) { out = append(out, fmt.Sprintf(format, args...)) }
	for _, i := range []int{0, 1, 2, 3, 7, 63, 130, 999, 123_456} {
		o := order(i)
		p("order\t%d\t%s\t%s\t%s\t%06x\t%s\t%d\t%s", i, o.NumberText(), o.Customer, o.Initials, o.Avatar,
			o.Status.Label(), o.Progress, o.Amount())
	}
	for k := range 4 {
		for _, t := range []uint64{0, 1, 2, 57, 1000} {
			p("kpi\t%d\t%d\t%s", k, t, kpiValue(k, t))
		}
	}
	for s := range 3 {
		for _, i := range []int{0, 5, 13, 23} {
			p("bar\t%d\t%d\t%g\t%g", s, i, barHeight(s, i), previousHeight(s, i))
		}
	}
	for _, i := range []int{0, 1, 2, 17, 61} {
		m := message(i)
		p("msg\t%d\t%s\t%s\t%06x\t%s\t%s", i, m.Author, m.Initials, m.Avatar, m.Time, m.Body)
	}
	top := listOrder(1000, true)[:10]
	parts := make([]string, len(top))
	for i, v := range top {
		parts[i] = fmt.Sprint(v)
	}
	p("list\t[%s]", strings.Join(parts, ", "))
	for _, n := range []int{0, 100, 1000} {
		p("elements\t%d\t%d", n, elements(n))
	}
	return out
}

func TestDataMatchesDashboardRs(t *testing.T) {
	want, err := os.ReadFile("testdata/dashboard.golden")
	if err != nil {
		t.Fatal(err)
	}
	lines := strings.Split(strings.TrimRight(string(want), "\n"), "\n")
	got := golden()
	if len(got) != len(lines) {
		t.Fatalf("%d lines, want %d", len(got), len(lines))
	}
	for i := range lines {
		if got[i] != lines[i] {
			t.Errorf("line %d:\n got %q\nwant %q", i+1, got[i], lines[i])
		}
	}
}

func TestSortAndFilter(t *testing.T) {
	sorted := arranged(orders(200), true)
	for i := 1; i < len(sorted); i++ {
		if sorted[i-1].Cents < sorted[i].Cents {
			t.Fatal("not sorted")
		}
	}
	for i, idx := range listOrder(200, true) {
		if sorted[i].Number-10200 != idx {
			t.Fatalf("list_order differs from arranged at %d", i)
		}
	}
	o := order(1)
	all := [4]bool{true, true, true, true}
	noRefunds := [4]bool{true, true, true, false}
	if !visible(&o, &all, "") || visible(&o, &noRefunds, "") || !visible(&o, &all, "LUC") || visible(&o, &all, "zzz") {
		t.Fatal("visible")
	}
	if pageOf(0) != PageOverview || pageOf(messagesItem) != PageMessages || pageOf(3) != PageEmpty {
		t.Fatal("pages")
	}
}

func TestCommandLine(t *testing.T) {
	cases := []struct {
		args  []string
		list  bool
		count int
		ok    bool
	}{
		{nil, false, 100, true},
		{[]string{"--scenario", "list", "--rows", "10000"}, true, 10000, true},
		{[]string{"--scenario=app", "--rows=30"}, false, 30, true},
		{[]string{"--rows"}, false, 0, false},
		{[]string{"--rows", "x"}, false, 0, false},
		{[]string{"--scenario", "menu"}, false, 0, false},
		{[]string{"-v"}, false, 0, false},
	}
	for _, tc := range cases {
		s, err := parseArgs(tc.args)
		if (err == nil) != tc.ok || (tc.ok && (s.list != tc.list || s.count != tc.count)) {
			t.Errorf("%v: %+v %v", tc.args, s, err)
		}
	}
}
