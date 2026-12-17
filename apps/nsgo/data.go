package main

// The data of the spec (apps/shared/dashboard.rs), ported to Go: every text and number equals
// what dashboard.rs computes (see data_test.go). Colors are 0xrrggbb.

import (
	"fmt"
	"math"
	"sort"
	"strconv"
	"strings"
)

const (
	appName           = "Acme Analytics"
	userName          = "Ada Lovelace"
	userRole          = "Admin"
	userInitials      = "AL"
	searchPlaceholder = "Search customers"
	exportLabel       = "Export"
	chartTitle        = "Revenue"
	filtersTitle      = "Filters"
	compareLabel      = "Compare to previous period"
	resetLabel        = "Reset"
	applyLabel        = "Apply"
	liveLabel         = "Live updates"
	emptyLabel        = "Nothing here yet"

	badgeItem      = 6
	messagesItem   = badgeItem
	chartBars      = 24
	liveIntervalMS = 100
)

var (
	menuItems = [3]string{"Export CSV", "Export PDF", "Print"}
	navItems  = [9]string{"Overview", "Orders", "Customers", "Products", "Analytics", "Reports",
		"Messages", "Settings", "Help"}
	segments     = [3]string{"Day", "Week", "Month"}
	columns      = [5]string{"ORDER", "CUSTOMER", "STATUS", "PROGRESS", "AMOUNT"}
	avatarColors = [8]uint32{0xf87171, 0xfb923c, 0xfbbf24, 0x34d399, 0x22d3ee, 0x60a5fa, 0xa78bfa, 0xf472b6}
	firstNames   = [16]string{"Olivia", "Liam", "Emma", "Noah", "Ava", "Elias", "Mia", "Lucas", "Sofia",
		"Mateo", "Clara", "Jonas", "Lea", "Felix", "Hanna", "Theo"}
	lastNames = [13]string{"Schmidt", "Garcia", "Nguyen", "Okafor", "Rossi", "Kowalski", "Silva",
		"Tanaka", "Dubois", "Moreau", "Larsen", "Novak", "Petrov"}
)

// Page is what the content shows; the active nav item picks it.
type Page int

const (
	PageOverview Page = iota
	PageMessages
	PageEmpty
)

// pageOf returns the page of nav item item.
func pageOf(item int) Page {
	switch item {
	case 0:
		return PageOverview
	case messagesItem:
		return PageMessages
	}
	return PageEmpty
}

// Kpi is one metric card.
type Kpi struct {
	Label, Value, Delta string
	Up                  bool
	Spark               [12]float32
}

var kpis = [4]Kpi{
	{"Total revenue", "$84,254", "+12.4%", true, [12]float32{14, 18, 16, 22, 20, 26, 24, 30, 28, 34, 38, 44}},
	{"Active users", "2,431", "+4.1%", true, [12]float32{20, 22, 18, 24, 26, 22, 28, 30, 26, 32, 30, 34}},
	{"Conversion", "3.28%", "-0.6%", false, [12]float32{36, 34, 38, 30, 32, 28, 30, 24, 26, 22, 20, 18}},
	{"Avg. order", "$94.12", "+1.9%", true, [12]float32{24, 26, 22, 28, 24, 30, 28, 26, 32, 30, 34, 32}},
}

// kpiValue returns the value text of metric card k at live tick tick (0 = the startup value).
func kpiValue(k int, tick uint64) string {
	if tick == 0 {
		return kpis[k].Value
	}
	step := (tick*37 + uint64(k)*11) % 97
	switch k {
	case 0:
		return "$" + thousands(84_000+step*13)
	case 1:
		return thousands(2_400 + step)
	case 2:
		return fmt.Sprintf("%d.%02d%%", 3, step)
	}
	return fmt.Sprintf("$%d.%02d", 90+step%9, step)
}

// thousands returns a number with a comma between every three digits.
func thousands(value uint64) string {
	text := strconv.FormatUint(value, 10)
	for at := len(text) - 3; at > 0; at -= 3 {
		text = text[:at] + "," + text[at:]
	}
	return text
}

var wave = [12]int{0, 22, 48, 70, 88, 96, 90, 74, 52, 30, 12, 4}

// barHeight is the height in px of chart bar i (0..24) of series (0..3): between 40 and 216.
func barHeight(series, i int) float32 {
	base := float32(wave[(i+series*3)%len(wave)])
	jitter := float32((i*37 + series*53) % 41)
	return 40 + base + jitter + 20*float32(series)
}

// previousHeight is the height in px of chart bar i of the previous period of series.
func previousHeight(series, i int) float32 {
	return float32(math.Round(float64(barHeight(series, (i+5)%chartBars) * 0.8)))
}

// Status is the status of an order.
type Status int

const (
	Paid Status = iota
	Refunded
	Shipped
	Pending
)

// statusAll is every status in the order of the filter checkboxes.
var statusAll = [4]Status{Paid, Pending, Shipped, Refunded}

func (s Status) Label() string {
	return [...]string{"Paid", "Refunded", "Shipped", "Pending"}[s]
}

// Colors returns the pill background and text colors.
func (s Status) Colors() (uint32, uint32) {
	switch s {
	case Paid:
		return 0xdcfce7, 0x166534
	case Refunded:
		return 0xfee2e2, 0x991b1b
	case Shipped:
		return 0xdbeafe, 0x1e40af
	}
	return 0xfef3c7, 0x92400e
}

// FilterRow returns the index of the status in statusAll, which is its checkbox row.
func (s Status) FilterRow() int {
	for k, other := range statusAll {
		if other == s {
			return k
		}
	}
	return 0
}

// Order is one order of the table.
type Order struct {
	Number   uint32
	Customer string
	Initials string
	Avatar   uint32
	Status   Status
	Progress uint32
	Cents    uint64
}

// Amount returns the amount as $1,234.56.
func (o *Order) Amount() string {
	return fmt.Sprintf("$%s.%02d", thousands(o.Cents/100), o.Cents%100)
}

// NumberText returns the order number as #10200.
func (o *Order) NumberText() string { return "#" + strconv.FormatUint(uint64(o.Number), 10) }

// order returns order i of the table.
func order(i int) Order {
	first := firstNames[(i*7)%len(firstNames)]
	last := lastNames[(i*5+i/3)%len(lastNames)]
	return Order{
		Number:   10200 + uint32(i),
		Customer: first + " " + last,
		Initials: first[:1] + last[:1],
		Avatar:   avatarColors[(i*5)%len(avatarColors)],
		Status:   [4]Status{Paid, Refunded, Shipped, Pending}[i%4],
		Progress: uint32((i * 37) % 101),
		Cents:    cents(i),
	}
}

// cents returns the amount of order i in cents.
func cents(i int) uint64 { return (uint64(i)*7919)%500_000 + 1_000 }

// listOrder returns the indices of the orders of the list in the order of its rows: by
// amount, largest first, when sorted, and 0..count otherwise. Equal amounts keep their order.
func listOrder(count int, sorted bool) []uint32 {
	indices := make([]uint32, count)
	for i := range indices {
		indices[i] = uint32(i)
	}
	if sorted {
		sort.SliceStable(indices, func(a, b int) bool {
			return cents(int(indices[a])) > cents(int(indices[b]))
		})
	}
	return indices
}

// orders returns the orders of a table of count rows.
func orders(count int) []Order {
	out := make([]Order, count)
	for i := range out {
		out[i] = order(i)
	}
	return out
}

// visible reports whether an order passes the status filter (shown[k] for statusAll[k]) and
// the search text, which matches the customer name without regard to case.
func visible(o *Order, shown *[4]bool, search string) bool {
	return shown[o.Status.FilterRow()] &&
		(search == "" || strings.Contains(strings.ToLower(o.Customer), strings.ToLower(search)))
}

// arranged returns the orders in the order the table shows them: by amount, largest first,
// when sorted. Equal amounts keep their order.
func arranged(list []Order, sorted bool) []Order {
	if sorted {
		sort.SliceStable(list, func(a, b int) bool { return list[a].Cents > list[b].Cents })
	}
	return list
}

var sentences = [12]string{
	"The export for last quarter is ready and I attached the summary to the ticket.",
	"Could you take another look at the numbers for the northern region before the call?",
	"We shipped the fix this morning.",
	"Refunds are up a little this week, mostly from one campaign that ran with the wrong price.",
	"Thanks, that works for me.",
	"I moved the review to Thursday so that everyone from the warehouse team can join us.",
	"The new dashboard loads much faster on the old laptops, which the support team noticed at once.",
	"Please confirm the address.",
	"Two orders are still waiting for the customs papers and should go out early next week.",
	"Let me know if anything is missing.",
	"Conversion went down after the redesign of the checkout, so we are testing the old layout again.",
	"Great work on the launch!",
}

// Message is one message of the feed.
type Message struct {
	ID               int
	Author, Initials string
	Avatar           uint32
	Time, Body       string
}

// message returns message i of the feed.
func message(i int) Message {
	first := firstNames[(i*3+1)%len(firstNames)]
	last := lastNames[(i*7+2)%len(lastNames)]
	parts := make([]string, 0, 3)
	for k := 0; k <= i%3; k++ {
		parts = append(parts, sentences[(i*5+k*7)%len(sentences)])
	}
	return Message{
		ID:       i,
		Author:   first + " " + last,
		Initials: first[:1] + last[:1],
		Avatar:   avatarColors[(i*3)%len(avatarColors)],
		Time:     fmt.Sprintf("%02d:%02d", 8+(i/6)%10, (i*7)%60),
		Body:     strings.Join(parts, " "),
	}
}

// messages returns the messages of a feed of count cards.
func messages(count int) []Message {
	out := make([]Message, count)
	for i := range out {
		out[i] = message(i)
	}
	return out
}

const (
	chromeElements = 228
	orderElements  = 11
)

// elements is the number of elements the overview holds with count orders, as the spec counts.
func elements(count int) int { return chromeElements + orderElements*count }
