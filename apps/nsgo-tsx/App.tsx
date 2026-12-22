// gui-bench in NSGo TSX: the `app` scenario (sidebar, top bar, metric cards, chart, filters,
// orders, messages) and the `list` scenario (the orders in NSGo's virtual `List`). The layout and
// colors follow `apps/shared/dashboard.rs`; the structure follows the Tauri/Solid app.
import { mount, View } from "nsgo";

import { Dashboard } from "./src/Dashboard";
import { OrderList } from "./src/OrderList";
import { count, scenario } from "./src/data";

function App() {
  return (
    <View style={{ flex: 1, backgroundColor: "#f3f4f6" }}>
      <If when={scenario === "list"} else={<Dashboard count={count} />}>
        <OrderList count={count} />
      </If>
    </View>
  );
}


mount(App);
