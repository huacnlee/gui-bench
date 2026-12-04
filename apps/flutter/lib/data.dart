// The data of the spec (`apps/shared/dashboard.rs`) in Dart: every text and number equals the
// Rust functions of that file. `test/data_test.dart` checks the values that the spec's own tests
// check.

const avatarColors = <int>[
  0xf87171,
  0xfb923c,
  0xfbbf24,
  0x34d399,
  0x22d3ee,
  0x60a5fa,
  0xa78bfa,
  0xf472b6, //
];
const firstNames = <String>[
  'Olivia',
  'Liam',
  'Emma',
  'Noah',
  'Ava',
  'Elias',
  'Mia',
  'Lucas',
  'Sofia',
  'Mateo',
  'Clara', //
  'Jonas', 'Lea', 'Felix', 'Hanna', 'Theo',
];
const lastNames = <String>[
  'Schmidt',
  'Garcia',
  'Nguyen',
  'Okafor',
  'Rossi',
  'Kowalski',
  'Silva',
  'Tanaka',
  'Dubois', //
  'Moreau', 'Larsen', 'Novak', 'Petrov',
];

const appName = 'Acme Analytics';
const userName = 'Ada Lovelace';
const userRole = 'Admin';
const userInitials = 'AL';
const searchPlaceholder = 'Search customers';
const exportLabel = 'Export';
const chartTitle = 'Revenue';
const filtersTitle = 'Filters';
const compareLabel = 'Compare to previous period';
const resetLabel = 'Reset';
const applyLabel = 'Apply';
const liveLabel = 'Live updates';
const emptyLabel = 'Nothing here yet';

const menuItems = <String>['Export CSV', 'Export PDF', 'Print'];
const navItems = <String>[
  'Overview',
  'Orders',
  'Customers',
  'Products',
  'Analytics',
  'Reports',
  'Messages', //
  'Settings', 'Help',
];
const segments = <String>['Day', 'Week', 'Month'];
const columns = <String>['ORDER', 'CUSTOMER', 'STATUS', 'PROGRESS', 'AMOUNT'];

const badgeItem = 6;
const badgeCount = 3;
const messagesItem = badgeItem;
const chartBars = 24;
const liveIntervalMs = 100;
const spinnerPeriodMs = 1000;

/// What the content shows; the active nav item picks it.
enum Page { overview, messages, empty }

Page page(int item) => item == 0
    ? Page.overview
    : item == messagesItem
    ? Page.messages
    : Page.empty;

class Kpi {
  const Kpi(this.label, this.value, this.delta, this.up, this.spark);
  final String label;
  final String value;
  final String delta;
  final bool up;
  final List<double> spark;
}

const kpis = <Kpi>[
  Kpi('Total revenue', r'$84,254', '+12.4%', true, [
    14,
    18,
    16,
    22,
    20,
    26,
    24,
    30,
    28,
    34,
    38,
    44,
  ]),
  Kpi('Active users', '2,431', '+4.1%', true, [
    20,
    22,
    18,
    24,
    26,
    22,
    28,
    30,
    26,
    32,
    30,
    34,
  ]),
  Kpi('Conversion', '3.28%', '-0.6%', false, [
    36,
    34,
    38,
    30,
    32,
    28,
    30,
    24,
    26,
    22,
    20,
    18,
  ]),
  Kpi('Avg. order', r'$94.12', '+1.9%', true, [
    24,
    26,
    22,
    28,
    24,
    30,
    28,
    26,
    32,
    30,
    34,
    32,
  ]),
];

String _pad2(int n) => n.toString().padLeft(2, '0');

/// Returns a number with a comma between every three digits.
String thousands(int value) {
  final text = value.toString();
  final out = StringBuffer();
  for (var i = 0; i < text.length; i++) {
    if (i > 0 && (text.length - i) % 3 == 0) out.write(',');
    out.write(text[i]);
  }
  return out.toString();
}

/// The value text of metric card `k` at live tick `tick`; tick 0 is the startup value.
String kpiValue(int k, int tick) {
  if (tick == 0) return kpis[k].value;
  final step = (tick * 37 + k * 11) % 97;
  switch (k) {
    case 0:
      return '\$${thousands(84000 + step * 13)}';
    case 1:
      return thousands(2400 + step);
    case 2:
      return '3.${_pad2(step)}%';
    default:
      return '\$${90 + step % 9}.${_pad2(step)}';
  }
}

const _wave = <int>[0, 22, 48, 70, 88, 96, 90, 74, 52, 30, 12, 4];

/// The height in px of chart bar `i` of series `series`.
double barHeight(int series, int i) {
  final base = _wave[(i + series * 3) % _wave.length];
  final jitter = (i * 37 + series * 53) % 41;
  return 40.0 + base + jitter + 20.0 * series;
}

/// The height in px of chart bar `i` of the previous period of series `series`.
double previousHeight(int series, int i) =>
    // Rust's f32::round rounds half away from zero; the heights are positive, so this matches.
    (barHeight(series, (i + 5) % chartBars) * 0.8).roundToDouble();

/// The status of an order, in the order of the filter checkboxes.
enum Status {
  paid('Paid', 0xdcfce7, 0x166534),
  pending('Pending', 0xfef3c7, 0x92400e),
  shipped('Shipped', 0xdbeafe, 0x1e40af),
  refunded('Refunded', 0xfee2e2, 0x991b1b);

  const Status(this.label, this.background, this.foreground);
  final String label;
  final int background;
  final int foreground;

  /// The checkbox row of the status.
  int get filterRow => index;
}

/// The statuses of the orders, repeating: Paid, Refunded, Shipped, Pending.
const _orderStatuses = <Status>[
  Status.paid, Status.refunded, Status.shipped, Status.pending, //
];

class Order {
  Order({
    required this.number,
    required this.customer,
    required this.initials,
    required this.avatar,
    required this.status,
    required this.progress,
    required this.cents,
  });
  final int number;
  final String customer;
  final String initials;
  final int avatar;
  final Status status;
  final int progress;
  final int cents;

  /// The amount as `$1,234.56`.
  String get amount => '\$${thousands(cents ~/ 100)}.${_pad2(cents % 100)}';

  /// The order number as `#10200`.
  String get numberText => '#$number';
}

/// The amount of order `i` in cents.
int cents(int i) => (i * 7919) % 500000 + 1000;

/// Order `i` of the table.
Order order(int i) {
  final first = firstNames[(i * 7) % firstNames.length];
  final last = lastNames[(i * 5 + i ~/ 3) % lastNames.length];
  return Order(
    number: 10200 + i,
    customer: '$first $last',
    initials: '${first[0]}${last[0]}',
    avatar: avatarColors[(i * 5) % avatarColors.length],
    status: _orderStatuses[i % 4],
    progress: (i * 37) % 101,
    cents: cents(i),
  );
}

List<Order> orders(int count) => List.generate(count, order);

/// The indices of the list rows: by amount, largest first (stable), when `sorted`.
List<int> listOrder(int count, bool sorted) {
  final indices = List<int>.generate(count, (i) => i);
  // List.sort is not stable; the index breaks ties the way a stable sort keeps them.
  if (sorted) {
    indices.sort((a, b) => cents(b) != cents(a) ? cents(b) - cents(a) : a - b);
  }
  return indices;
}

/// True when an order passes the status filter and the search text, without regard to case.
bool visible(Order order, List<bool> shown, String search) =>
    shown[order.status.filterRow] &&
    (search.isEmpty ||
        order.customer.toLowerCase().contains(search.toLowerCase()));

/// The orders in the order the table shows them: by amount, largest first, when `sorted`.
List<Order> arranged(List<Order> orders, bool sorted) {
  if (!sorted) return orders;
  final indexed = List<int>.generate(orders.length, (i) => i);
  indexed.sort((a, b) {
    final c = orders[b].cents.compareTo(orders[a].cents);
    return c != 0 ? c : a - b;
  });
  return [for (final i in indexed) orders[i]];
}

const sentences = <String>[
  'The export for last quarter is ready and I attached the summary to the ticket.',
  'Could you take another look at the numbers for the northern region before the call?',
  'We shipped the fix this morning.',
  'Refunds are up a little this week, mostly from one campaign that ran with the wrong price.',
  'Thanks, that works for me.',
  'I moved the review to Thursday so that everyone from the warehouse team can join us.',
  'The new dashboard loads much faster on the old laptops, which the support team noticed at once.',
  'Please confirm the address.',
  'Two orders are still waiting for the customs papers and should go out early next week.',
  'Let me know if anything is missing.',
  'Conversion went down after the redesign of the checkout, so we are testing the old layout again.',
  'Great work on the launch!',
];

class Message {
  const Message(this.author, this.initials, this.avatar, this.time, this.body);
  final String author;
  final String initials;
  final int avatar;
  final String time;
  final String body;
}

/// Message `i` of the feed.
Message message(int i) {
  final first = firstNames[(i * 3 + 1) % firstNames.length];
  final last = lastNames[(i * 7 + 2) % lastNames.length];
  final body = [
    for (var k = 0; k <= i % 3; k++)
      sentences[(i * 5 + k * 7) % sentences.length],
  ].join(' ');
  return Message(
    '$first $last',
    '${first[0]}${last[0]}',
    avatarColors[(i * 3) % avatarColors.length],
    '${_pad2(8 + (i ~/ 6) % 10)}:${_pad2((i * 7) % 60)}',
    body,
  );
}

List<Message> messages(int count) => List.generate(count, message);
