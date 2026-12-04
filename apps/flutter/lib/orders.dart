// The order rows and the header of the orders, shared by the app and the list.

import 'package:material_ui/material_ui.dart';

import 'data.dart' as data;
import 'style.dart';

/// The header of the orders: the column titles in 12 px semibold `MUTED` capitals; a click on
/// "AMOUNT" toggles the sorting, and the title is `PRIMARY` while the orders are sorted.
class OrdersHeader extends StatelessWidget {
  const OrdersHeader({super.key, required this.sorted, this.radius = 12});
  final ValueNotifier<bool> sorted;
  final double radius;

  @override
  Widget build(BuildContext context) {
    final head = ts(12, muted, semibold);
    return Container(
      height: 44,
      padding: const EdgeInsets.symmetric(horizontal: 24),
      decoration: BoxDecoration(
        color: rgb(tableHeaderBg),
        border: Border(bottom: BorderSide(color: rgb(rule))),
        borderRadius: BorderRadius.vertical(top: Radius.circular(radius)),
      ),
      child: Row(
        children: [
          SizedBox(width: 116, child: Text(data.columns[0], style: head)),
          SizedBox(width: 300, child: Text(data.columns[1], style: head)),
          SizedBox(width: 160, child: Text(data.columns[2], style: head)),
          Expanded(child: Text(data.columns[3], style: head)),
          GestureDetector(
            behavior: HitTestBehavior.opaque,
            onTap: () => sorted.value = !sorted.value,
            child: SizedBox(
              width: 120,
              height: 43,
              child: Align(
                alignment: Alignment.centerRight,
                child: ValueListenableBuilder(
                  valueListenable: sorted,
                  builder: (context, on, _) => Text(
                    data.columns[4],
                    style: on ? ts(12, primary, semibold) : head,
                  ),
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }
}

/// One order row, 52 px tall with its 1 px rule; the pointer over it gives it `ROW_HOVER` at
/// once.
class OrderRow extends StatefulWidget {
  const OrderRow(this.order, {super.key});
  final data.Order order;

  @override
  State<OrderRow> createState() => _OrderRowState();
}

class _OrderRowState extends State<OrderRow> {
  bool _hover = false;

  @override
  Widget build(BuildContext context) {
    final o = widget.order;
    final status = o.status;
    return MouseRegion(
      onEnter: (_) => setState(() => _hover = true),
      onExit: (_) => setState(() => _hover = false),
      child: Container(
        height: 52,
        padding: const EdgeInsets.symmetric(horizontal: 24),
        decoration: BoxDecoration(
          color: _hover ? rgb(rowHover) : null,
          border: Border(bottom: BorderSide(color: rgb(rowRule))),
        ),
        child: Row(
          children: [
            SizedBox(
              width: 116,
              child: Text(o.numberText, style: ts(14, muted)),
            ),
            SizedBox(
              width: 300,
              child: Row(
                children: [
                  initialsCircle(28, o.avatar, o.initials, 11),
                  const SizedBox(width: 12),
                  Text(o.customer, style: ts(14, textColor)),
                ],
              ),
            ),
            SizedBox(
              width: 160,
              child: Align(
                alignment: Alignment.centerLeft,
                child: pill(
                  status.label,
                  status.background,
                  status.foreground,
                  22,
                  10,
                ),
              ),
            ),
            Expanded(
              child: Align(
                alignment: Alignment.centerLeft,
                child: Container(
                  width: 120,
                  height: 6,
                  alignment: Alignment.centerLeft,
                  decoration: BoxDecoration(
                    color: rgb(track),
                    borderRadius: BorderRadius.circular(3),
                  ),
                  child: Container(
                    width: 120 * o.progress / 100,
                    height: 6,
                    decoration: BoxDecoration(
                      color: rgb(primary),
                      borderRadius: BorderRadius.circular(3),
                    ),
                  ),
                ),
              ),
            ),
            SizedBox(
              width: 120,
              child: Text(
                o.amount,
                textAlign: TextAlign.right,
                style: ts(14, textColor, semibold),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
