pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import GuiBench

// The overview page: one ScrollView with the metric cards, the chart and filter cards, and the
// orders card, whose rows are all real items (a Column with a Repeater).
ScrollView {
    id: page

    required property AppState app
    required property var orders

    signal reset

    contentWidth: availableWidth

    Column {
        width: page.availableWidth
        padding: 24
        spacing: 16

        RowLayout {
            width: parent.width - 48
            height: 112
            spacing: 16

            Repeater {
                model: Spec.kpis

                KpiCard {
                    app: page.app
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                }
            }
        }

        RowLayout {
            width: parent.width - 48
            height: 320
            spacing: 16

            ChartCard {
                app: page.app
                Layout.fillWidth: true
                Layout.fillHeight: true
            }
            FiltersCard {
                app: page.app
                Layout.preferredWidth: 336
                Layout.fillHeight: true
                onReset: page.reset()
            }
        }

        Card {
            width: parent.width - 48
            height: 44 + rows.height

            OrdersHeader {
                width: parent.width
                sorted: page.app.sorted
                onSortClicked: page.app.sorted = !page.app.sorted
            }
            Column {
                id: rows

                y: 44
                width: parent.width

                Repeater {
                    model: page.orders

                    OrderRow {
                        width: rows.width
                    }
                }
            }
        }
    }
}
