// Checks the Dart port of the spec's data against the values of `apps/shared/dashboard.rs`'s
// own tests.

import 'package:flutter_bench/data.dart';
import 'package:flutter_bench/main.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('orders are stable', () {
    expect(order(1).status, Status.refunded);
    expect(order(1).numberText, '#10201');
    expect(order(0).amount, r'$10.00');
    expect(order(130).amount, r'$304.70');
    expect(order(63).amount, r'$4,998.97');
    expect(order(0).customer, 'Olivia Schmidt');
    expect(order(0).initials, 'OS');
  });

  test('filters hide and search', () {
    final o = order(1);
    expect(visible(o, [true, true, true, true], ''), isTrue);
    expect(visible(o, [true, true, true, false], ''), isFalse);
    expect(
      visible(o, [
        true,
        true,
        true,
        true,
      ], o.customer.toUpperCase().substring(0, 3)),
      isTrue,
    );
    expect(visible(o, [true, true, true, true], 'zzz'), isFalse);
  });

  test('the list sorts like the table', () {
    final sorted = arranged(orders(200), true);
    for (var i = 1; i < sorted.length; i++) {
      expect(sorted[i - 1].cents >= sorted[i].cents, isTrue);
    }
    expect(listOrder(200, true), [for (final o in sorted) o.number - 10200]);
    expect(listOrder(3, false), [0, 1, 2]);
  });

  test('bars fit the plot', () {
    for (var s = 0; s < 3; s++) {
      for (var i = 0; i < chartBars; i++) {
        expect(barHeight(s, i), inInclusiveRange(40, 228));
        expect(previousHeight(s, i) <= 228, isTrue);
      }
    }
    expect(barHeight(0, 0), 40);
    expect(
      previousHeight(0, 0),
      126,
    ); // round(bar_height(0, 5) * 0.8) = round(157 * 0.8)
  });

  test('live values start at the startup value', () {
    for (var k = 0; k < 4; k++) {
      expect(kpiValue(k, 0), kpis[k].value);
      expect(kpiValue(k, 1), isNot(kpiValue(k, 2)));
    }
    expect(kpiValue(0, 1), r'$84,481');
    expect(thousands(1234567), '1,234,567');
  });

  test('messages are stable', () {
    expect(message(2).body.split('. ').length, 3);
    expect(message(0).time, '08:00');
    expect(messages(30).length, 30);
    expect(page(messagesItem), Page.messages);
    expect(page(0), Page.overview);
    expect(page(3), Page.empty);
  });

  test('arguments parse like cli.rs', () {
    expect(parseArgs([]).toString(), 'App { count: 100 }');
    expect(
      parseArgs(['--scenario', 'list', '--rows', '10000']).toString(),
      'List { count: 10000 }',
    );
    expect(
      parseArgs(['--scenario=app', '--rows=30']).toString(),
      'App { count: 30 }',
    );
  });
}
