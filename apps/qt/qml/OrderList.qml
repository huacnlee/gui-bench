pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls.Basic
import GuiBench

// The `list` scenario: the header of the orders over a ListView, Qt Quick's virtual list, of
// all the order rows; only the rows in and near the window exist.
Window {
    id: window

    width: 1280
    height: 800
    visible: true
    title: "gui-bench list"
    flags: Qt.Window | Qt.FramelessWindowHint
    color: Colors.cardBg

    OrderListModel {
        id: rows
        count: Spec.rows
    }

    ListView {
        y: 44
        width: parent.width
        height: parent.height - 44
        model: rows

        delegate: OrderRow {
            width: ListView.view.width
        }

        ScrollBar.vertical: ScrollBar {}
    }

    OrdersHeader {
        width: parent.width
        rounded: false
        sorted: rows.sorted
        onSortClicked: rows.sorted = !rows.sorted
    }
}
