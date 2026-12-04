// The `app` scenario. Components follow the Solid app of the Tauri port: one per part, signals
// per value, `Each` for the rows (no virtualization: the spec wants every order as an element).
import { batch, cleanup, computed, effect, Scroll, signal, Text, View } from "nsh";
import { Button, Checkbox, Input, Menu, MenuItem, Switch } from "nsh/base";

import {
  BADGE_COUNT,
  BADGE_ITEM,
  barHeight,
  CHART_BARS,
  COLUMNS,
  GRID_LINES,
  KPIS,
  kpiValue,
  LIVE_INTERVAL_MS,
  MENU_ITEMS,
  message,
  NAV_ITEMS,
  order,
  page,
  previousHeight,
  SEGMENTS,
  STATUSES,
  texts,
  type Order,
  type Message,
} from "./data";

const C = {
  page: "#f3f4f6",
  card: "#ffffff",
  text: "#111827",
  muted: "#6b7280",
  rule: "#e5e7eb",
  sidebar: "#111827",
  sidebarText: "#d1d5db",
  sidebarMuted: "#9ca3af",
  sidebarRule: "#1f2937",
  navActive: "#1f2937",
  navHover: "#374151",
  navIcon: "#4b5563",
  navIconActive: "#818cf8",
  logo: "#6366f1",
  badge: "#ef4444",
  inputBg: "#f9fafb",
  inputBorder: "#d1d5db",
  primary: "#4f46e5",
  user: "#f59e0b",
  spark: "#c7d2fe",
  upBg: "#dcfce7",
  upText: "#166534",
  downBg: "#fee2e2",
  downText: "#991b1b",
  segmentTrack: "#f3f4f6",
  grid: "#eef0f3",
  bar: "#6366f1",
  barPrevious: "#c7d2fe",
  switchOff: "#d1d5db",
  headerBg: "#f9fafb",
  rowRule: "#f3f4f6",
  rowHover: "#eef2ff",
  track: "#e5e7eb",
  menuHover: "#f3f4f6",
};
const SHADOW_CARD = "0 4px 12px rgba(17, 24, 39, 0.10)";
const SHADOW_SMALL = "0 1px 3px rgba(17, 24, 39, 0.25)";
const card = { backgroundColor: C.card, borderRadius: 12, boxShadow: SHADOW_CARD } as const;

/** What the user changed: the filters, the search and the sorting of the orders. */
const query = signal("");
const shown = signal([true, true, true, true]);
export const sorted = signal(false);
const compare = signal(false);
const segment = signal(0);
const live = signal(false);
const tick = signal(0);

export function Dashboard(props: { count: number }) {
  const active = signal(0);
  // The spec's data, made once at startup.
  const orders = Array.from({ length: props.count }, (_, i) => order(i));
  const messages = Array.from({ length: props.count }, (_, i) => message(i));
  return (
    <View style={{ flex: 1, flexDirection: "row", backgroundColor: C.page }}>
      <Sidebar active={active()} onSelect={active.set} />
      <View style={{ flex: 1, minWidth: 0 }}>
        <Topbar title={NAV_ITEMS[active()]} />
        <If when={page(active()) === "overview"}>
          <Scroll style={{ flex: 1 }} contentStyle={{ padding: 24, gap: 16 }}>
            <Kpis />
            <View style={{ flexDirection: "row", gap: 16, height: 320 }}>
              <Chart />
              <Filters />
            </View>
            <Orders orders={orders} />
          </Scroll>
        </If>
        <If when={page(active()) === "messages"}>
          <Scroll style={{ flex: 1 }} contentStyle={{ padding: 24, gap: 12 }}>
            <Each of={messages} key={(m) => m.id}>
              {(m) => <MessageCard message={m()} />}
            </Each>
          </Scroll>
        </If>
        <If when={page(active()) === "empty"}>
          <Scroll style={{ flex: 1 }} contentStyle={{ paddingTop: 72, alignItems: "center" }}>
            <Text style={{ fontSize: 14, color: C.muted }}>{texts.emptyLabel}</Text>
          </Scroll>
        </If>
      </View>
    </View>
  );
}

// ---- Sidebar ----------------------------------------------------------------------------------

function Sidebar(props: { active: number; onSelect: (item: number) => void }) {
  return (
    <View style={{ width: 240, backgroundColor: C.sidebar }}>
      <View style={{ height: 80, flexDirection: "row", paddingLeft: 20, paddingTop: 18, gap: 12 }}>
        <View style={{ width: 28, height: 28, borderRadius: 8, backgroundColor: C.logo }} />
        <Text style={{ fontSize: 16, lineHeight: 28, fontWeight: "700", color: "#ffffff" }}>{texts.appName}</Text>
      </View>
      <View style={{ paddingHorizontal: 12, gap: 4 }}>
        <Each of={NAV_ITEMS}>
          {(label, index) => (
            <NavItem label={label()} active={props.active === index()} badge={index() === BADGE_ITEM} onPress={() => props.onSelect(index())} />
          )}
        </Each>
      </View>
      <View style={{ flex: 1 }} />
      <View style={{ height: 80, borderTopWidth: 1, borderTopColor: C.sidebarRule, flexDirection: "row", paddingLeft: 20, paddingTop: 19, gap: 12 }}>
        <View style={{ width: 32, height: 32, borderRadius: 16, backgroundColor: C.user, alignItems: "center", justifyContent: "center" }}>
          <Text style={{ fontSize: 12, fontWeight: "600", color: "#ffffff" }}>{texts.userInitials}</Text>
        </View>
        <View>
          <Text style={{ fontSize: 14, lineHeight: 18, color: "#ffffff" }}>{texts.userName}</Text>
          <Text style={{ fontSize: 12, lineHeight: 16, color: C.sidebarMuted }}>{texts.userRole}</Text>
        </View>
      </View>
    </View>
  );
}

function NavItem(props: { label: string; active: boolean; badge: boolean; onPress: () => void }) {
  return (
    <View
      role="button"
      onPress={props.onPress}
      style={{
        height: 40,
        borderRadius: 8,
        flexDirection: "row",
        alignItems: "center",
        paddingLeft: 16,
        gap: 12,
        backgroundColor: props.active ? C.navActive : "transparent",
      }}
      hoverStyle={props.active ? undefined : { backgroundColor: C.navHover }}
    >
      <View style={{ width: 16, height: 16, borderRadius: 4, backgroundColor: props.active ? C.navIconActive : C.navIcon }} />
      <Text style={{ flex: 1, fontSize: 14, color: props.active ? "#ffffff" : C.sidebarText }}>{props.label}</Text>
      <If when={props.badge}>
        <View style={{ height: 20, borderRadius: 10, paddingHorizontal: 7, marginRight: 12, backgroundColor: C.badge, justifyContent: "center" }}>
          <Text style={{ fontSize: 12, fontWeight: "600", color: "#ffffff" }}>{String(BADGE_COUNT)}</Text>
        </View>
      </If>
    </View>
  );
}

// ---- Top bar ----------------------------------------------------------------------------------

function Topbar(props: { title: string }) {
  // The live timer: while on, a tick every LIVE_INTERVAL_MS.
  effect(() => {
    if (!live()) {
      tick.set(0);
      return;
    }
    const id = setInterval(() => tick.update((t) => t + 1), LIVE_INTERVAL_MS);
    cleanup(() => clearInterval(id));
  });
  return (
    <View
      style={{
        height: 64,
        flexDirection: "row",
        alignItems: "flex-start",
        paddingTop: 14,
        paddingHorizontal: 24,
        borderBottomWidth: 1,
        borderBottomColor: C.rule,
        backgroundColor: "#ffffff",
      }}
    >
      <Text style={{ flex: 1, minWidth: 0, fontSize: 20, fontWeight: "600", lineHeight: 36, color: C.text }}>
        {props.title}
      </Text>
      <Input
        value={query()}
        onChange={({ value }) => query.set(value)}
        autoFocus={false}
        placeholder={texts.searchPlaceholder}
        accessibilityLabel={texts.searchPlaceholder}
        style={{
          width: 280,
          height: 36,
          paddingHorizontal: 12,
          borderWidth: 1,
          borderColor: C.inputBorder,
          borderRadius: 8,
          backgroundColor: C.inputBg,
          color: C.text,
          fontSize: 14,
        }}
        focusStyle={{ borderColor: C.primary }}
      />
      <View style={{ marginLeft: 20, marginTop: 7 }}>
        <BenchSwitch checked={live()} onChange={live.set} label={texts.liveLabel} />
      </View>
      <View style={{ width: 24, height: 24, marginLeft: 24, marginTop: 6 }}>
        <If when={live()}>
          <View
            style={{
              width: 24,
              height: 24,
              borderRadius: 6,
              backgroundColor: C.primary,
              animationName: "spin",
              animationDuration: 1000,
              animationTimingFunction: "linear",
              animationIterationCount: "infinite",
            }}
          />
        </If>
      </View>
      <View style={{ marginLeft: 36, marginRight: 24 }}>
        <ExportMenu />
      </View>
      <View style={{ width: 36, height: 36, borderRadius: 18, backgroundColor: C.user, alignItems: "center", justifyContent: "center" }}>
        <Text style={{ fontSize: 13, fontWeight: "600", color: "#ffffff" }}>{texts.userInitials}</Text>
      </View>
    </View>
  );
}

function ExportMenu() {
  const open = signal(false);
  return (
    <Menu
      open={open()}
      onOpenChange={({ open: o }) => open.set(o)}
      placement="bottom"
      align="start"
      offset={4}
      popupStyle={{
        width: 160,
        padding: 4,
        backgroundColor: C.card,
        borderRadius: 8,
        borderWidth: 1,
        borderColor: C.rule,
        boxShadow: SHADOW_CARD,
      }}
      trigger={
        <View
          role="button"
          style={{ width: 96, height: 36, borderRadius: 8, backgroundColor: C.primary, boxShadow: SHADOW_SMALL, alignItems: "center", justifyContent: "center" }}
        >
          <Text style={{ fontSize: 14, fontWeight: "600", color: "#ffffff" }}>{texts.exportLabel}</Text>
        </View>
      }
    >
      <Each of={MENU_ITEMS}>
        {(label) => (
          <MenuItem
            onSelect={() => open.set(false)}
            style={{ height: 36, paddingLeft: 12, borderRadius: 6, justifyContent: "center" }}
            hoverStyle={{ backgroundColor: C.menuHover }}
            focusStyle={{ backgroundColor: C.menuHover }}
          >
            <Text style={{ fontSize: 14, color: C.text }}>{label()}</Text>
          </MenuItem>
        )}
      </Each>
    </Menu>
  );
}

/** NSH's `Switch`, styled to the spec: 40x22, radius 11, an 18 px knob. */
function BenchSwitch(props: { checked: boolean; onChange: (on: boolean) => void; label: string }) {
  return (
    <Switch
      checked={props.checked}
      onChange={({ checked }) => props.onChange(checked)}
      accessibilityLabel={props.label}
      trackStyle={{ width: 40, height: 22, borderRadius: 11, padding: 2, backgroundColor: props.checked ? C.primary : C.switchOff }}
      thumbStyle={{
        width: 18,
        height: 18,
        borderRadius: 9,
        backgroundColor: "#ffffff",
        boxShadow: SHADOW_SMALL,
        transform: [{ translateX: props.checked ? 18 : 0 }],
      }}
    />
  );
}

// ---- Metric cards -----------------------------------------------------------------------------

function Kpis() {
  return (
    <View style={{ flexDirection: "row", gap: 16, height: 112 }}>
      <Each of={KPIS}>
        {(kpi, k) => (
          <View style={{ ...card, flex: 1, minWidth: 0, paddingLeft: 20, paddingTop: 18 }}>
            <Text style={{ fontSize: 13, lineHeight: 16, color: C.muted }}>{kpi().label}</Text>
            <Text style={{ marginTop: 6, fontSize: 24, lineHeight: 30, fontWeight: "700", color: C.text }}>{kpiValue(k(), tick())}</Text>
            <View
              style={{
                marginTop: 8,
                alignSelf: "flex-start",
                height: 22,
                borderRadius: 11,
                paddingHorizontal: 8,
                justifyContent: "center",
                backgroundColor: kpi().up ? C.upBg : C.downBg,
              }}
            >
              <Text style={{ fontSize: 12, fontWeight: "600", color: kpi().up ? C.upText : C.downText }}>{kpi().delta}</Text>
            </View>
            <View style={{ position: "absolute", right: 20, top: 0, height: 92, flexDirection: "row", alignItems: "flex-end", gap: 3 }}>
              <Each of={kpi().spark}>
                {(h) => <View style={{ width: 6, height: h(), borderRadius: 2, backgroundColor: C.spark }} />}
              </Each>
            </View>
          </View>
        )}
      </Each>
    </View>
  );
}

// ---- Chart ------------------------------------------------------------------------------------

const SLOTS = Array.from({ length: CHART_BARS }, (_, i) => i);

function Chart() {
  return (
    <View style={{ ...card, flex: 1, minWidth: 0 }}>
      <Text style={{ position: "absolute", left: 20, top: 20, fontSize: 16, lineHeight: 20, fontWeight: "600", color: C.text }}>{texts.chartTitle}</Text>
      <View style={{ position: "absolute", right: 20, top: 16, flexDirection: "row", padding: 2, borderRadius: 8, backgroundColor: C.segmentTrack }}>
        <Each of={SEGMENTS}>
          {(label, s) => (
            <Button
              selected={segment() === s()}
              onPress={() => segment.set(s())}
              style={{ width: 64, height: 28, borderRadius: 6, alignItems: "center", justifyContent: "center" }}
              selectedStyle={{ backgroundColor: "#ffffff", boxShadow: SHADOW_SMALL }}
            >
              <Text style={{ fontSize: 13, fontWeight: "600", color: segment() === s() ? C.text : C.muted }}>{label()}</Text>
            </Button>
          )}
        </Each>
      </View>
      <View style={{ position: "absolute", left: 20, top: 72, width: 600, height: 228 }}>
        <Each of={GRID_LINES}>
          {(y) => <View style={{ position: "absolute", left: 0, right: 0, top: y(), height: 1, backgroundColor: C.grid }} />}
        </Each>
        <View style={{ flexDirection: "row", height: 228, alignItems: "flex-end" }}>
          <Each of={SLOTS}>
            {(i) => (
              <View style={{ width: 25, height: 228, flexDirection: "row", alignItems: "flex-end" }}>
                <If
                  when={compare()}
                  else={
                    <View style={{ marginLeft: 4, width: 17, height: barHeight(segment(), i()), borderTopLeftRadius: 4, borderTopRightRadius: 4, backgroundColor: C.bar }} />
                  }
                >
                  <View style={{ marginLeft: 3, width: 8, height: previousHeight(segment(), i()), borderTopLeftRadius: 4, borderTopRightRadius: 4, backgroundColor: C.barPrevious }} />
                  <View style={{ marginLeft: 2, width: 8, height: barHeight(segment(), i()), borderTopLeftRadius: 4, borderTopRightRadius: 4, backgroundColor: C.bar }} />
                </If>
              </View>
            )}
          </Each>
        </View>
      </View>
    </View>
  );
}

// ---- Filters ----------------------------------------------------------------------------------

function Filters() {
  const reset = () =>
    batch(() => {
      shown.set([true, true, true, true]);
      compare.set(false);
      segment.set(0);
      query.set("");
    });
  return (
    <View style={{ ...card, width: 336, padding: 20 }}>
      <Text style={{ fontSize: 16, lineHeight: 20, fontWeight: "600", color: C.text }}>{texts.filtersTitle}</Text>
      <View style={{ marginTop: 16 }}>
        <Each of={STATUSES}>
          {(status, k) => (
            <View style={{ height: 32, flexDirection: "row", alignItems: "center", gap: 10 }}>
              <Checkbox
                checked={shown()[k()]}
                onChange={({ checked }) => shown.update((s) => s.map((v, j) => (j === k() ? checked : v)))}
                accessibilityLabel={status().label}
                style={{ width: 18, height: 18, borderRadius: 4, borderWidth: 1, borderColor: C.inputBorder, backgroundColor: "#ffffff", alignItems: "center", justifyContent: "center" }}
                checkedStyle={{ backgroundColor: C.primary, borderColor: C.primary }}
                indicator={<Text style={{ fontSize: 12, lineHeight: 14, fontWeight: "700", color: "#ffffff" }}>✓</Text>}
              />
              <Text style={{ fontSize: 14, color: C.text }}>{status().label}</Text>
            </View>
          )}
        </Each>
      </View>
      <View style={{ marginTop: 12, height: 28, flexDirection: "row", alignItems: "center" }}>
        <Text style={{ flex: 1, fontSize: 14, color: C.text }}>{texts.compareLabel}</Text>
        <BenchSwitch checked={compare()} onChange={compare.set} label={texts.compareLabel} />
      </View>
      <View style={{ marginTop: 40, flexDirection: "row", justifyContent: "flex-end", gap: 12 }}>
        <Button
          onPress={reset}
          style={{ width: 100, height: 36, borderRadius: 8, borderWidth: 1, borderColor: C.inputBorder, backgroundColor: "#ffffff", alignItems: "center", justifyContent: "center" }}
        >
          <Text style={{ fontSize: 14, fontWeight: "600", color: C.text }}>{texts.resetLabel}</Text>
        </Button>
        <Button
          onPress={() => {}}
          style={{ width: 100, height: 36, borderRadius: 8, backgroundColor: C.primary, boxShadow: SHADOW_SMALL, alignItems: "center", justifyContent: "center" }}
        >
          <Text style={{ fontSize: 14, fontWeight: "600", color: "#ffffff" }}>{texts.applyLabel}</Text>
        </Button>
      </View>
    </View>
  );
}

// ---- Orders -----------------------------------------------------------------------------------

export function OrdersHead(props: { radius: number; endPadding?: number }) {
  return (
    <View
      style={{
        height: 44,
        flexDirection: "row",
        alignItems: "center",
        paddingLeft: 24,
        paddingRight: props.endPadding ?? 24,
        backgroundColor: C.headerBg,
        borderBottomWidth: 1,
        borderBottomColor: C.rule,
        borderTopLeftRadius: props.radius,
        borderTopRightRadius: props.radius,
      }}
    >
      <Text style={{ ...head, width: 116 }}>{COLUMNS[0]}</Text>
      <Text style={{ ...head, width: 300 }}>{COLUMNS[1]}</Text>
      <Text style={{ ...head, width: 160 }}>{COLUMNS[2]}</Text>
      <Text style={{ ...head, flex: 1 }}>{COLUMNS[3]}</Text>
      <View role="button" onPress={() => sorted.update((s) => !s)} style={{ width: 120, alignSelf: "stretch", alignItems: "flex-end", justifyContent: "center" }}>
        <Text style={{ ...head, color: sorted() ? C.primary : C.muted }}>{COLUMNS[4]}</Text>
      </View>
    </View>
  );
}
const head = { fontSize: 12, fontWeight: "600", color: C.muted } as const;

function Orders(props: { orders: Order[] }) {
  const arranged = computed(() => {
    const q = query().toLowerCase();
    const s = shown();
    const passing = props.orders.filter((o) => s[o.status] && (q === "" || o.lower.includes(q)));
    return sorted() ? passing.sort((a, b) => b.cents - a.cents) : passing;
  });
  return (
    <View style={{ ...card }}>
      <OrdersHead radius={12} />
      <Each of={arranged()} key={(o) => o.id}>
        {(o) => <OrderRow order={o()} />}
      </Each>
    </View>
  );
}

/** One order row: number, customer with avatar, status pill, progress bar, amount. */
export function OrderRow(props: { order: Order; endPadding?: number }) {
  const status = () => STATUSES[props.order.status];
  return (
    <View
      style={{
        height: 52,
        flexDirection: "row",
        alignItems: "center",
        paddingLeft: 24,
        paddingRight: props.endPadding ?? 24,
        borderBottomWidth: 1,
        borderBottomColor: C.rowRule,
        backgroundColor: C.card,
      }}
      hoverStyle={{ backgroundColor: C.rowHover }}
    >
      <Text style={{ width: 116, fontSize: 14, color: C.muted }}>{props.order.numberText}</Text>
      <View style={{ width: 300, flexDirection: "row", alignItems: "center", gap: 12 }}>
        <View style={{ width: 28, height: 28, borderRadius: 14, backgroundColor: props.order.avatar, alignItems: "center", justifyContent: "center" }}>
          <Text style={{ fontSize: 11, fontWeight: "600", color: "#ffffff" }}>{props.order.initials}</Text>
        </View>
        <Text style={{ fontSize: 14, color: C.text }}>{props.order.customer}</Text>
      </View>
      <View style={{ width: 160, flexDirection: "row" }}>
        <View style={{ height: 22, borderRadius: 11, paddingHorizontal: 10, justifyContent: "center", backgroundColor: status().background }}>
          <Text style={{ fontSize: 12, fontWeight: "600", color: status().color }}>{status().label}</Text>
        </View>
      </View>
      <View style={{ flex: 1, minWidth: 0 }}>
        <View style={{ width: 120, height: 6, borderRadius: 3, backgroundColor: C.track }}>
          <View style={{ width: `${props.order.progress}%`, height: 6, borderRadius: 3, backgroundColor: C.primary }} />
        </View>
      </View>
      <Text style={{ width: 120, textAlign: "right", fontSize: 14, fontWeight: "600", color: C.text }}>{props.order.amount}</Text>
    </View>
  );
}

// ---- Messages ---------------------------------------------------------------------------------

function MessageCard(props: { message: Message }) {
  return (
    <View style={{ ...card, flexDirection: "row", paddingVertical: 16, paddingHorizontal: 20 }}>
      <View style={{ width: 36, height: 36, borderRadius: 18, backgroundColor: props.message.avatar, alignItems: "center", justifyContent: "center" }}>
        <Text style={{ fontSize: 13, fontWeight: "600", color: "#ffffff" }}>{props.message.initials}</Text>
      </View>
      <View style={{ flex: 1, minWidth: 0, marginLeft: 12 }}>
        <View style={{ flexDirection: "row", gap: 8, height: 20, alignItems: "center" }}>
          <Text style={{ fontSize: 14, lineHeight: 20, fontWeight: "600", color: C.text }}>{props.message.author}</Text>
          <Text style={{ fontSize: 13, lineHeight: 20, color: C.muted }}>{props.message.time}</Text>
        </View>
        <Text style={{ fontSize: 14, lineHeight: 20, color: C.text }}>{props.message.body}</Text>
      </View>
    </View>
  );
}
