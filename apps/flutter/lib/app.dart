// The `app` scenario: the sidebar, the top bar and the content of `apps/shared/dashboard.rs`.
//
// State follows Flutter's documented simple pattern: one `ValueNotifier` (or the search field's
// `TextEditingController`) per value, owned by the root `State`, and `ValueListenableBuilder` /
// `ListenableBuilder` around the parts that show it, so a change rebuilds only those parts
// ("localize setState", Flutter's performance best practices). The pages hold every row as a
// real widget in a `SingleChildScrollView` + `Column`: `ListView(children: ...)` would build all
// children but lay out and paint only the visible ones, which is virtualization by another name.

import 'dart:async';

import 'package:cupertino_ui/cupertino_ui.dart';
import 'package:material_ui/material_ui.dart';

import 'data.dart' as data;
import 'orders.dart';
import 'style.dart';

/// What the user changed: the page, the filters, the search, the sorting and the live timer.
class DashState {
  final active = ValueNotifier(0);
  final query = TextEditingController();
  final shown = ValueNotifier(const [true, true, true, true]);
  final sorted = ValueNotifier(false);
  final compare = ValueNotifier(false);
  final segment = ValueNotifier(0);
  final live = ValueNotifier(false);
  final tick = ValueNotifier(0);
  Timer? _timer;

  DashState() {
    live.addListener(() {
      _timer?.cancel();
      _timer = null;
      if (live.value) {
        _timer = Timer.periodic(
          const Duration(milliseconds: data.liveIntervalMs),
          (_) => tick.value++,
        );
      } else {
        tick.value = 0;
      }
    });
  }

  void reset() {
    shown.value = const [true, true, true, true];
    compare.value = false;
    segment.value = 0;
    query.clear();
  }

  void dispose() {
    _timer?.cancel();
    for (final n in [
      active,
      query,
      shown,
      sorted,
      compare,
      segment,
      live,
      tick,
    ]) {
      n.dispose();
    }
  }
}

class Dashboard extends StatefulWidget {
  const Dashboard(this.count, {super.key});
  final int count;

  @override
  State<Dashboard> createState() => _DashboardState();
}

class _DashboardState extends State<Dashboard> {
  final s = DashState();
  late final orders = data.orders(widget.count);
  late final messages = data.messages(widget.count);

  @override
  void dispose() {
    s.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Row(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Sidebar(s),
        Expanded(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              TopBar(s),
              Expanded(
                child: ValueListenableBuilder(
                  valueListenable: s.active,
                  builder: (context, active, _) => switch (data.page(active)) {
                    data.Page.overview => OverviewPage(s, orders),
                    data.Page.messages => MessagesPage(messages),
                    data.Page.empty => const EmptyPage(),
                  },
                ),
              ),
            ],
          ),
        ),
      ],
    );
  }
}

// ---- Sidebar -----------------------------------------------------------------------------------

class Sidebar extends StatelessWidget {
  const Sidebar(this.s, {super.key});
  final DashState s;

  @override
  Widget build(BuildContext context) {
    return Container(
      width: 240,
      color: rgb(sidebarBg),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          SizedBox(
            height: 80,
            child: Padding(
              padding: const EdgeInsets.only(left: 20, top: 18),
              child: Row(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Container(
                    width: 28,
                    height: 28,
                    decoration: BoxDecoration(
                      color: rgb(logo),
                      borderRadius: BorderRadius.circular(8),
                    ),
                  ),
                  const SizedBox(width: 12),
                  Flexible(
                    child: SizedBox(
                      height: 28,
                      child: Center(
                        widthFactor: 1,
                        child: Text(data.appName, style: ts(16, 0xffffff, bold)),
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 12),
            child: Column(
              spacing: 4,
              children: [
                for (var i = 0; i < data.navItems.length; i++) NavItem(s, i),
              ],
            ),
          ),
          const Spacer(),
          Container(
            height: 80,
            padding: const EdgeInsets.only(left: 20, top: 19),
            decoration: BoxDecoration(
              border: Border(top: BorderSide(color: rgb(sidebarRule))),
            ),
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                initialsCircle(32, userColor, data.userInitials, 12),
                const SizedBox(width: 12),
                Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      data.userName,
                      style: ts(14, 0xffffff, FontWeight.w400, 18),
                    ),
                    Text(
                      data.userRole,
                      style: ts(12, sidebarMuted, FontWeight.w400, 16),
                    ),
                  ],
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

/// A nav item: an `InkWell` on a `Material`, `NAV_ACTIVE` while active and `NAV_HOVER` under the
/// pointer otherwise.
class NavItem extends StatelessWidget {
  const NavItem(this.s, this.index, {super.key});
  final DashState s;
  final int index;

  @override
  Widget build(BuildContext context) {
    return ValueListenableBuilder(
      valueListenable: s.active,
      builder: (context, active, _) {
        final on = active == index;
        final radius = BorderRadius.circular(8);
        return Material(
          color: on ? rgb(navActive) : Colors.transparent,
          borderRadius: radius,
          child: InkWell(
            borderRadius: radius,
            onTap: () => s.active.value = index,
            hoverColor: on ? Colors.transparent : rgb(navHover),
            highlightColor: Colors.transparent,
            splashFactory: NoSplash.splashFactory,
            child: SizedBox(
              height: 40,
              child: Row(
                children: [
                  const SizedBox(width: 16),
                  Container(
                    width: 16,
                    height: 16,
                    decoration: BoxDecoration(
                      color: rgb(on ? navIconActive : navIcon),
                      borderRadius: BorderRadius.circular(4),
                    ),
                  ),
                  const SizedBox(width: 12),
                  Expanded(
                    child: Text(
                      data.navItems[index],
                      style: ts(14, on ? 0xffffff : sidebarText),
                    ),
                  ),
                  if (index == data.badgeItem)
                    Padding(
                      padding: const EdgeInsets.only(right: 12),
                      child: pill(
                        '${data.badgeCount}',
                        badgeBg,
                        0xffffff,
                        20,
                        7,
                      ),
                    ),
                ],
              ),
            ),
          ),
        );
      },
    );
  }
}

// ---- Top bar -----------------------------------------------------------------------------------

class TopBar extends StatelessWidget {
  const TopBar(this.s, {super.key});
  final DashState s;

  @override
  Widget build(BuildContext context) {
    return Container(
      height: 64,
      padding: const EdgeInsets.only(left: 24, right: 24, top: 14),
      decoration: BoxDecoration(
        color: Colors.white,
        border: Border(bottom: BorderSide(color: rgb(rule))),
      ),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Expanded(
            child: SizedBox(
              height: 36,
              child: Align(
                alignment: Alignment.centerLeft,
                child: ValueListenableBuilder(
                  valueListenable: s.active,
                  builder: (context, active, _) => Text(
                    data.navItems[active],
                    style: ts(20, textColor, semibold),
                  ),
                ),
              ),
            ),
          ),
          SizedBox(width: 280, height: 36, child: SearchField(s.query)),
          const SizedBox(width: 20),
          Padding(
            padding: const EdgeInsets.only(top: 7),
            child: BenchSwitch(s.live),
          ),
          const SizedBox(width: 24),
          Padding(
            padding: const EdgeInsets.only(top: 6),
            child: SizedBox(
              width: 24,
              height: 24,
              child: ValueListenableBuilder(
                valueListenable: s.live,
                builder: (context, on, _) =>
                    on ? const Spinner() : const SizedBox.shrink(),
              ),
            ),
          ),
          const SizedBox(width: 36),
          const ExportMenu(),
          const SizedBox(width: 24),
          initialsCircle(36, userColor, data.userInitials, 13),
        ],
      ),
    );
  }
}

/// The search input: Material's `TextField`, outlined, radius 8.
class SearchField extends StatelessWidget {
  const SearchField(this.controller, {super.key});
  final TextEditingController controller;

  @override
  Widget build(BuildContext context) {
    OutlineInputBorder border(int color) => OutlineInputBorder(
      borderRadius: BorderRadius.circular(8),
      borderSide: BorderSide(color: rgb(color)),
    );
    return TextField(
      controller: controller,
      // Lines of 20 px and 8 px above and below make the 36 px of the spec.
      style: ts(14, textColor, FontWeight.w400, 20),
      decoration: InputDecoration(
        hintText: data.searchPlaceholder,
        hintStyle: ts(14, muted, FontWeight.w400, 20),
        filled: true,
        fillColor: rgb(inputBg),
        isDense: true,
        contentPadding: const EdgeInsets.symmetric(
          horizontal: 12,
          vertical: 12,
        ),
        enabledBorder: border(inputBorder),
        focusedBorder: border(primary),
      ),
    );
  }
}

/// The spinner: a `PRIMARY` rounded square that a `RotationTransition` turns once a second.
class Spinner extends StatefulWidget {
  const Spinner({super.key});

  @override
  State<Spinner> createState() => _SpinnerState();
}

class _SpinnerState extends State<Spinner> with SingleTickerProviderStateMixin {
  late final _turns = AnimationController(
    vsync: this,
    duration: const Duration(milliseconds: data.spinnerPeriodMs),
  )..repeat();

  @override
  void dispose() {
    _turns.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return RotationTransition(
      turns: _turns,
      child: Container(
        width: 24,
        height: 24,
        decoration: BoxDecoration(
          color: rgb(primary),
          borderRadius: BorderRadius.circular(6),
        ),
      ),
    );
  }
}

/// The export button and its menu: Material's `MenuAnchor`, which shows the menu in the
/// window's `Overlay`, 4 px under the button.
class ExportMenu extends StatelessWidget {
  const ExportMenu({super.key});

  @override
  Widget build(BuildContext context) {
    return MenuAnchor(
      alignmentOffset: const Offset(0, 4),
      style: MenuStyle(
        backgroundColor: WidgetStatePropertyAll(rgb(cardBg)),
        surfaceTintColor: const WidgetStatePropertyAll(Colors.transparent),
        shadowColor: WidgetStatePropertyAll(rgb(shadow)),
        elevation: const WidgetStatePropertyAll(4),
        padding: const WidgetStatePropertyAll(EdgeInsets.all(4)),
        side: WidgetStatePropertyAll(BorderSide(color: rgb(rule))),
        shape: WidgetStatePropertyAll(
          RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
        ),
      ),
      menuChildren: [
        for (final label in data.menuItems)
          MenuItemButton(
            onPressed: () {},
            style: ButtonStyle(
              fixedSize: const WidgetStatePropertyAll(Size(152, 36)),
              minimumSize: const WidgetStatePropertyAll(Size(152, 36)),
              padding: const WidgetStatePropertyAll(EdgeInsets.only(left: 12)),
              shape: WidgetStatePropertyAll(
                RoundedRectangleBorder(borderRadius: BorderRadius.circular(6)),
              ),
              backgroundColor: WidgetStateProperty.resolveWith(
                (states) =>
                    states.contains(WidgetState.hovered) ||
                        states.contains(WidgetState.focused)
                    ? rgb(menuHover)
                    : Colors.transparent,
              ),
              overlayColor: const WidgetStatePropertyAll(Colors.transparent),
            ),
            child: Text(label, style: ts(14, textColor)),
          ),
      ],
      builder: (context, controller, _) => ElevatedButton(
        style: primaryButton(const Size(96, 36)),
        onPressed: () =>
            controller.isOpen ? controller.close() : controller.open(),
        child: const Text(data.exportLabel),
      ),
    );
  }
}

// ---- Overview ----------------------------------------------------------------------------------

class OverviewPage extends StatelessWidget {
  const OverviewPage(this.s, this.orders, {super.key});
  final DashState s;
  final List<data.Order> orders;

  @override
  Widget build(BuildContext context) {
    return SingleChildScrollView(
      padding: const EdgeInsets.all(24),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: 16,
        children: [
          SizedBox(
            height: 112,
            child: Row(
              spacing: 16,
              children: [
                for (var k = 0; k < data.kpis.length; k++)
                  Expanded(child: KpiCard(s, k)),
              ],
            ),
          ),
          SizedBox(
            height: 320,
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              spacing: 16,
              children: [
                Expanded(child: ChartCard(s)),
                FiltersCard(s),
              ],
            ),
          ),
          OrdersCard(s, orders),
        ],
      ),
    );
  }
}

class KpiCard extends StatelessWidget {
  const KpiCard(this.s, this.k, {super.key});
  final DashState s;
  final int k;

  @override
  Widget build(BuildContext context) {
    final kpi = data.kpis[k];
    return Container(
      decoration: cardDecoration,
      clipBehavior: Clip.hardEdge,
      child: Stack(
        children: [
          Positioned(
            left: 20,
            top: 18,
            child: Text(kpi.label, style: ts(13, muted, FontWeight.w400, 16)),
          ),
          Positioned(
            left: 20,
            top: 40,
            child: ValueListenableBuilder(
              valueListenable: s.tick,
              builder: (context, tick, _) => Text(
                data.kpiValue(k, tick),
                style: ts(24, textColor, bold, 30),
              ),
            ),
          ),
          Positioned(
            left: 20,
            top: 78,
            child: pill(
              kpi.delta,
              kpi.up ? upBg : downBg,
              kpi.up ? upText : downText,
              22,
              8,
            ),
          ),
          Positioned(
            right: 20,
            top: 0,
            height: 92,
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.end,
              spacing: 3,
              children: [
                for (final h in kpi.spark)
                  Container(
                    width: 6,
                    height: h,
                    decoration: BoxDecoration(
                      color: rgb(spark),
                      borderRadius: BorderRadius.circular(2),
                    ),
                  ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

class ChartCard extends StatelessWidget {
  const ChartCard(this.s, {super.key});
  final DashState s;

  @override
  Widget build(BuildContext context) {
    return Container(
      decoration: cardDecoration,
      clipBehavior: Clip.hardEdge,
      child: Stack(
        children: [
          Positioned(
            left: 20,
            top: 20,
            child: Text(
              data.chartTitle,
              style: ts(16, textColor, semibold, 20),
            ),
          ),
          Positioned(right: 20, top: 16, child: SegmentControl(s.segment)),
          Positioned(
            left: 20,
            top: 72,
            width: 600,
            height: 228,
            child: Stack(
              children: [
                for (final y in const [12.0, 66.0, 120.0, 174.0])
                  Positioned(
                    left: 0,
                    right: 0,
                    top: y,
                    height: 1,
                    child: ColoredBox(color: rgb(grid)),
                  ),
                Positioned.fill(
                  child: ListenableBuilder(
                    listenable: Listenable.merge([s.segment, s.compare]),
                    builder: (context, _) => Row(
                      crossAxisAlignment: CrossAxisAlignment.end,
                      children: [
                        for (var i = 0; i < data.chartBars; i++)
                          _slot(s.segment.value, i, s.compare.value),
                      ],
                    ),
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _bar(double width, double height, int color) => Container(
    width: width,
    height: height,
    decoration: BoxDecoration(
      color: rgb(color),
      borderRadius: const BorderRadius.vertical(top: Radius.circular(4)),
    ),
  );

  Widget _slot(int series, int i, bool compare) => SizedBox(
    width: 25,
    child: Row(
      crossAxisAlignment: CrossAxisAlignment.end,
      children: compare
          ? [
              const SizedBox(width: 3),
              _bar(8, data.previousHeight(series, i), barPrevious),
              const SizedBox(width: 2),
              _bar(8, data.barHeight(series, i), bar),
            ]
          : [
              const SizedBox(width: 4),
              _bar(17, data.barHeight(series, i), bar),
            ],
    ),
  );
}

/// The segmented control: Flutter's `CupertinoSlidingSegmentedControl`, the built-in control of
/// this look (a gray track with a white, shadowed thumb). Material's `SegmentedButton` is an
/// outlined button group.
class SegmentControl extends StatelessWidget {
  const SegmentControl(this.segment, {super.key});
  final ValueNotifier<int> segment;

  @override
  Widget build(BuildContext context) {
    return ValueListenableBuilder(
      valueListenable: segment,
      builder: (context, selected, _) => CupertinoSlidingSegmentedControl<int>(
        groupValue: selected,
        backgroundColor: rgb(segmentTrack),
        thumbColor: Colors.white,
        padding: const EdgeInsets.all(2),
        onValueChanged: (v) => segment.value = v ?? 0,
        children: {
          for (var i = 0; i < data.segments.length; i++)
            // The control adds 3 px across and 2 px down around a child: 58x24 gives 64x28.
            i: SizedBox(
              width: 58,
              height: 24,
              child: Center(
                child: Text(
                  data.segments[i],
                  style: ts(13, i == selected ? textColor : muted, semibold),
                ),
              ),
            ),
        },
      ),
    );
  }
}

class FiltersCard extends StatelessWidget {
  const FiltersCard(this.s, {super.key});
  final DashState s;

  @override
  Widget build(BuildContext context) {
    return Container(
      width: 336,
      padding: const EdgeInsets.all(20),
      decoration: cardDecoration,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          SizedBox(
            height: 20,
            child: Text(
              data.filtersTitle,
              style: ts(16, textColor, semibold, 20),
            ),
          ),
          const SizedBox(height: 16),
          for (final status in data.Status.values)
            SizedBox(
              height: 32,
              child: Row(
                children: [
                  // Material's `Checkbox` draws its 18 px box in the middle of a larger tap
                  // target; the box sits in an 18 px slot at x 940 and the target overflows it.
                  SizedBox(
                    width: 18,
                    height: 18,
                    child: OverflowBox(
                      maxWidth: 40,
                      maxHeight: 40,
                      child: ValueListenableBuilder(
                        valueListenable: s.shown,
                        builder: (context, shown, _) => Checkbox(
                          value: shown[status.filterRow],
                          activeColor: rgb(primary),
                          materialTapTargetSize:
                              MaterialTapTargetSize.shrinkWrap,
                          onChanged: (on) {
                            final next = [...s.shown.value];
                            next[status.filterRow] = on ?? false;
                            s.shown.value = next;
                          },
                        ),
                      ),
                    ),
                  ),
                  const SizedBox(width: 10),
                  Text(status.label, style: ts(14, textColor)),
                ],
              ),
            ),
          const SizedBox(height: 12),
          SizedBox(
            height: 28,
            child: Row(
              children: [
                Expanded(
                  child: Text(data.compareLabel, style: ts(14, textColor)),
                ),
                BenchSwitch(s.compare),
              ],
            ),
          ),
          const SizedBox(height: 40),
          Row(
            mainAxisAlignment: MainAxisAlignment.end,
            spacing: 12,
            children: [
              OutlinedButton(
                onPressed: s.reset,
                style: OutlinedButton.styleFrom(
                  fixedSize: const Size(100, 36),
                  minimumSize: const Size(100, 36),
                  padding: EdgeInsets.zero,
                  backgroundColor: Colors.white,
                  foregroundColor: rgb(textColor),
                  side: BorderSide(color: rgb(secondaryBorder)),
                  shape: RoundedRectangleBorder(
                    borderRadius: BorderRadius.circular(8),
                  ),
                  textStyle: ts(14, textColor, semibold),
                ),
                child: const Text(data.resetLabel),
              ),
              ElevatedButton(
                onPressed: () {},
                style: primaryButton(const Size(100, 36)),
                child: const Text(data.applyLabel),
              ),
            ],
          ),
        ],
      ),
    );
  }
}

/// The orders card: the header and every order that passes the filters, all real widgets.
class OrdersCard extends StatelessWidget {
  const OrdersCard(this.s, this.orders, {super.key});
  final DashState s;
  final List<data.Order> orders;

  @override
  Widget build(BuildContext context) {
    return Container(
      decoration: cardDecoration,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          OrdersHeader(sorted: s.sorted),
          ListenableBuilder(
            listenable: Listenable.merge([s.query, s.shown, s.sorted]),
            builder: (context, _) {
              final query = s.query.text;
              final shown = s.shown.value;
              final rows = data.arranged([
                for (final o in orders)
                  if (data.visible(o, shown, query)) o,
              ], s.sorted.value);
              return Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  for (final o in rows) OrderRow(o, key: ValueKey(o.number)),
                ],
              );
            },
          ),
        ],
      ),
    );
  }
}

// ---- Messages and empty pages ------------------------------------------------------------------

class MessagesPage extends StatelessWidget {
  const MessagesPage(this.messages, {super.key});
  final List<data.Message> messages;

  @override
  Widget build(BuildContext context) {
    return SingleChildScrollView(
      padding: const EdgeInsets.all(24),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: 12,
        children: [for (final m in messages) MessageCard(m)],
      ),
    );
  }
}

class MessageCard extends StatelessWidget {
  const MessageCard(this.m, {super.key});
  final data.Message m;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(vertical: 16, horizontal: 20),
      decoration: cardDecoration,
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          initialsCircle(36, m.avatar, m.initials, 13),
          const SizedBox(width: 12),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                SizedBox(
                  height: 20,
                  child: Row(
                    spacing: 8,
                    children: [
                      Text(m.author, style: ts(14, textColor, semibold, 20)),
                      Text(m.time, style: ts(13, muted, FontWeight.w400, 20)),
                    ],
                  ),
                ),
                Text(m.body, style: ts(14, textColor, FontWeight.w400, 20)),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

class EmptyPage extends StatelessWidget {
  const EmptyPage({super.key});

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.only(top: 72),
      child: Align(
        alignment: Alignment.topCenter,
        child: Text(data.emptyLabel, style: ts(14, muted)),
      ),
    );
  }
}
