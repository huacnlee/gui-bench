// Drives the app at the window points that the runner's probes use (runner/src/dashboard.rs),
// in a 1280x800 test surface, as the Linux target platform (desktop densities and sizes).

import 'package:flutter_bench/data.dart' as data;
import 'package:flutter_bench/main.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

Future<void> pumpApp(WidgetTester tester, Scenario scenario) async {
  tester.view.physicalSize = const Size(1280, 800);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  await tester.pumpWidget(BenchApp(scenario));
  await tester.pumpAndSettle();
}

final linux = TargetPlatformVariant.only(TargetPlatform.linux);

void main() {
  testWidgets('the layout puts the parts at the spec points', (tester) async {
    await pumpApp(tester, const Scenario(false, 30));
    expect(tester.getRect(find.byType(TextField)), const Rect.fromLTWH(676, 14, 280, 36));
    expect(tester.getRect(find.byType(ElevatedButton).first), const Rect.fromLTWH(1100, 14, 96, 36));
    expect(tester.getCenter(find.byType(Switch).first), const Offset(996, 32));
    expect(tester.getCenter(find.byType(Switch).last), const Offset(1216, 426));
    expect(tester.getCenter(find.byType(Checkbox).at(3)), const Offset(949, 384));
    expect(tester.getRect(find.text('#10200')).top, greaterThan(596));
    expect(tester.getRect(find.text('#10200')).bottom, lessThan(647));
  }, variant: linux);

  testWidgets('the probes work', (tester) async {
    await pumpApp(tester, const Scenario(false, 30));

    // Refunded checkbox hides order 1.
    expect(find.text('#10201'), findsOneWidget);
    await tester.tapAt(const Offset(949, 384));
    await tester.pump();
    expect(find.text('#10201'), findsNothing);
    await tester.tapAt(const Offset(949, 384));
    await tester.pump();

    // AMOUNT sorts, largest first.
    await tester.tapAt(const Offset(264 + 848 + 90, 552 + 22));
    await tester.pump();
    final first = data.arranged(data.orders(30), true).first;
    expect(tester.getRect(find.text(first.numberText)).top, lessThan(648));

    // Compare shows the previous bars.
    await tester.tapAt(const Offset(1216, 426));
    await tester.pumpAndSettle();
    expect(tester.widget<Switch>(find.byType(Switch).last).value, isTrue);

    // Live ticks and shows the spinner.
    await tester.tapAt(const Offset(996, 32));
    await tester.pump(const Duration(milliseconds: 250));
    expect(find.text(data.kpiValue(0, 2)), findsOneWidget);
    expect(find.byType(RotationTransition), findsWidgets);
    await tester.tapAt(const Offset(996, 32));
    await tester.pumpAndSettle();
    expect(find.text(data.kpis[0].value), findsOneWidget);

    // Export opens the menu under the button; a second click closes it.
    await tester.tapAt(const Offset(1148, 32));
    await tester.pumpAndSettle();
    final menu = tester.getRect(find.byType(MenuItemButton).first);
    expect(menu.left, 1104);
    expect(menu.top, 58);
    expect(menu.size, const Size(152, 36));
    await tester.tapAt(const Offset(1148, 32));
    await tester.pumpAndSettle();
    expect(find.text('Export CSV'), findsNothing);

    // Messages page, then an empty page, then back.
    await tester.tapAt(const Offset(120, 80 + 6 * 44 + 20));
    await tester.pumpAndSettle();
    expect(find.text(data.message(0).body), findsWidgets);
    await tester.tapAt(const Offset(120, 80 + 3 * 44 + 20));
    await tester.pumpAndSettle();
    expect(find.text(data.emptyLabel), findsOneWidget);
    await tester.tapAt(const Offset(120, 100));
    await tester.pumpAndSettle();
    expect(find.text('#10200'), findsOneWidget);
  }, variant: linux);

  testWidgets('the list builds only the visible rows and sorts', (tester) async {
    await pumpApp(tester, const Scenario(true, 1000000));
    expect(find.text('#10200'), findsOneWidget);
    expect(find.text('#10300'), findsNothing);
    expect(tester.getRect(find.text('AMOUNT')).right, 1280 - 24);
    await tester.tapAt(const Offset(1280 - 24 - 30, 22));
    await tester.pump();
    expect(find.text(data.order(data.listOrder(1000000, true).first).numberText), findsOneWidget);
  });
}
