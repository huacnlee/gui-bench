// The `list` scenario: the orders header over the full width, then NSGo's virtual `List` of
// `count` rows. A row's order is made from its index when the row comes into view, as
// `list_order` and `order` of the spec do.
import { computed, List, View } from "nsgo";

import { OrderRow, OrdersHead, sorted } from "./Dashboard";
import { listOrder, order } from "./data";

export function OrderList(props: { count: number }) {
  const indices = computed(() => listOrder(props.count, sorted()));
  return (
    <View style={{ flex: 1, backgroundColor: "#ffffff" }}>
      <OrdersHead radius={0} />
      <List each={indices()} keyExtractor={(i) => String(i)} estimatedItemSize={52} style={{ flex: 1 }}>
        {(i) => <OrderRow order={order(i())} />}
      </List>
    </View>
  );
}
