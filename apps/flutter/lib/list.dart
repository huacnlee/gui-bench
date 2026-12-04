// The `list` scenario: the header of the orders over the full width, and below it Flutter's
// virtual list, `ListView.builder`, which builds only the rows in and near the viewport.

import 'package:material_ui/material_ui.dart';

import 'data.dart' as data;
import 'orders.dart';

class OrderList extends StatefulWidget {
  const OrderList(this.count, {super.key});
  final int count;

  @override
  State<OrderList> createState() => _OrderListState();
}

class _OrderListState extends State<OrderList> {
  final _sorted = ValueNotifier(false);
  late List<int> _rows = data.listOrder(widget.count, false);

  @override
  void initState() {
    super.initState();
    _sorted.addListener(
      () => setState(() => _rows = data.listOrder(widget.count, _sorted.value)),
    );
  }

  @override
  void dispose() {
    _sorted.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return ColoredBox(
      color: Colors.white,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          OrdersHeader(sorted: _sorted, radius: 0),
          Expanded(
            child: ListView.builder(
              itemCount: _rows.length,
              itemBuilder: (context, r) => OrderRow(data.order(_rows[r])),
            ),
          ),
        ],
      ),
    );
  }
}
