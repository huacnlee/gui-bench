// The data of the spec (`apps/shared/dashboard.rs`), computed in TypeScript the way the Tauri
// app's `src/payload.rs` and `ui/src/order.ts` compute it. The scenario and the row count come
// from the environment (`GUI_BENCH_SCENARIO`, `GUI_BENCH_ROWS`): an NSH TSX app has no argv,
// so `run.sh` turns `--scenario` and `--rows` into those variables.

export const AVATAR_COLORS = ["#f87171", "#fb923c", "#fbbf24", "#34d399", "#22d3ee", "#60a5fa", "#a78bfa", "#f472b6"];
export const FIRST_NAMES = ["Olivia", "Liam", "Emma", "Noah", "Ava", "Elias", "Mia", "Lucas", "Sofia", "Mateo", "Clara", "Jonas", "Lea", "Felix", "Hanna", "Theo"];
export const LAST_NAMES = ["Schmidt", "Garcia", "Nguyen", "Okafor", "Rossi", "Kowalski", "Silva", "Tanaka", "Dubois", "Moreau", "Larsen", "Novak", "Petrov"];

export const texts = {
  appName: "Acme Analytics",
  userName: "Ada Lovelace",
  userRole: "Admin",
  userInitials: "AL",
  searchPlaceholder: "Search customers",
  exportLabel: "Export",
  chartTitle: "Revenue",
  filtersTitle: "Filters",
  compareLabel: "Compare to previous period",
  resetLabel: "Reset",
  applyLabel: "Apply",
  liveLabel: "Live updates",
  emptyLabel: "Nothing here yet",
};

export type Page = "overview" | "messages" | "empty";
export const NAV_ITEMS = ["Overview", "Orders", "Customers", "Products", "Analytics", "Reports", "Messages", "Settings", "Help"];
export const BADGE_ITEM = 6;
export const BADGE_COUNT = 3;
export function page(item: number): Page {
  return item === 0 ? "overview" : item === BADGE_ITEM ? "messages" : "empty";
}

export const SEGMENTS = ["Day", "Week", "Month"];
export const MENU_ITEMS = ["Export CSV", "Export PDF", "Print"];
export const COLUMNS = ["ORDER", "CUSTOMER", "STATUS", "PROGRESS", "AMOUNT"];
export const LIVE_INTERVAL_MS = 100;

export interface Kpi { label: string; value: string; delta: string; up: boolean; spark: number[] }
export const KPIS: Kpi[] = [
  { label: "Total revenue", value: "$84,254", delta: "+12.4%", up: true, spark: [14, 18, 16, 22, 20, 26, 24, 30, 28, 34, 38, 44] },
  { label: "Active users", value: "2,431", delta: "+4.1%", up: true, spark: [20, 22, 18, 24, 26, 22, 28, 30, 26, 32, 30, 34] },
  { label: "Conversion", value: "3.28%", delta: "-0.6%", up: false, spark: [36, 34, 38, 30, 32, 28, 30, 24, 26, 22, 20, 18] },
  { label: "Avg. order", value: "$94.12", delta: "+1.9%", up: true, spark: [24, 26, 22, 28, 24, 30, 28, 26, 32, 30, 34, 32] },
];

function thousands(value: number): string {
  return Math.floor(value).toString().replace(/\B(?=(\d{3})+(?!\d))/g, ",");
}
const pad2 = (n: number) => String(n).padStart(2, "0");

/** The value text of metric card `k` at live tick `tick` (0 = the startup value). */
export function kpiValue(k: number, tick: number): string {
  if (tick === 0) return KPIS[k].value;
  const step = (tick * 37 + k * 11) % 97;
  if (k === 0) return `$${thousands(84_000 + step * 13)}`;
  if (k === 1) return thousands(2_400 + step);
  if (k === 2) return `3.${pad2(step)}%`;
  return `$${90 + (step % 9)}.${pad2(step)}`;
}

const WAVE = [0, 22, 48, 70, 88, 96, 90, 74, 52, 30, 12, 4];
export const CHART_BARS = 24;
export function barHeight(series: number, i: number): number {
  return 40 + WAVE[(i + series * 3) % WAVE.length] + ((i * 37 + series * 53) % 41) + 20 * series;
}
export function previousHeight(series: number, i: number): number {
  return Math.round(barHeight(series, (i + 5) % CHART_BARS) * 0.8);
}
/** The grid lines in px from the top of the plot (window y 300, 354, 408, 462 minus 288). */
export const GRID_LINES = [12, 66, 120, 174];

/** The statuses in the order of the filter checkboxes: Paid, Pending, Shipped, Refunded. */
export const STATUSES = [
  { label: "Paid", background: "#dcfce7", color: "#166534" },
  { label: "Pending", background: "#fef3c7", color: "#92400e" },
  { label: "Shipped", background: "#dbeafe", color: "#1e40af" },
  { label: "Refunded", background: "#fee2e2", color: "#991b1b" },
];
/** The filter row of order `i`'s status (Paid, Refunded, Shipped, Pending repeating). */
const ORDER_STATUS_ROWS = [0, 3, 2, 1];

export interface Order {
  id: number;
  numberText: string;
  customer: string;
  lower: string;
  initials: string;
  avatar: string;
  status: number;
  progress: number;
  cents: number;
  amount: string;
}

export function cents(i: number): number {
  return ((i * 7919) % 500_000) + 1_000;
}

export function order(i: number): Order {
  const first = FIRST_NAMES[(i * 7) % FIRST_NAMES.length];
  const last = LAST_NAMES[(i * 5 + Math.floor(i / 3)) % LAST_NAMES.length];
  const amount = cents(i);
  const customer = `${first} ${last}`;
  return {
    id: i,
    numberText: `#${10200 + i}`,
    customer,
    lower: customer.toLowerCase(),
    initials: first[0] + last[0],
    avatar: AVATAR_COLORS[(i * 5) % AVATAR_COLORS.length],
    status: ORDER_STATUS_ROWS[i % 4],
    progress: (i * 37) % 101,
    cents: amount,
    amount: `$${thousands(amount / 100)}.${pad2(amount % 100)}`,
  };
}

const SENTENCES = [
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
];

export interface Message { id: number; author: string; initials: string; avatar: string; time: string; body: string }

export function message(i: number): Message {
  const first = FIRST_NAMES[(i * 3 + 1) % FIRST_NAMES.length];
  const last = LAST_NAMES[(i * 7 + 2) % LAST_NAMES.length];
  const body: string[] = [];
  for (let k = 0; k <= i % 3; k++) body.push(SENTENCES[(i * 5 + k * 7) % SENTENCES.length]);
  return {
    id: i,
    author: `${first} ${last}`,
    initials: first[0] + last[0],
    avatar: AVATAR_COLORS[(i * 3) % AVATAR_COLORS.length],
    time: `${pad2(8 + (Math.floor(i / 6) % 10))}:${pad2((i * 7) % 60)}`,
    body: body.join(" "),
  };
}

/** Reads an environment variable the app was granted (`capabilities.process.env`). */
function readEnv(name: string): string | undefined {
  try {
    return process.env[name];
  } catch {
    return undefined;
  }
}
export const scenario: "app" | "list" = readEnv("GUI_BENCH_SCENARIO") === "list" ? "list" : "app";
export const count: number = Math.max(0, Number.parseInt(readEnv("GUI_BENCH_ROWS") ?? "", 10) || 100);

/** The indices of the list rows: by amount, largest first, when `sorted`. */
export function listOrder(n: number, sorted: boolean): number[] {
  const indices = Array.from({ length: n }, (_, i) => i);
  if (sorted) indices.sort((a, b) => cents(b) - cents(a) || a - b);
  return indices;
}
