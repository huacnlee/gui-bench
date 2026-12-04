pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls.Basic
import GuiBench

// The filter card: a CheckBox per status, the compare Switch, and the Reset and Apply Buttons.
Card {
    id: card

    required property AppState app

    signal reset

    Text {
        x: 20
        y: 20
        text: "Filters"
        font.pixelSize: 16
        font.weight: Font.DemiBold
        color: Colors.text
    }

    Repeater {
        model: Spec.statuses

        CheckBox {
            id: box

            required property int index
            required property string modelData

            x: 20
            y: 56 + 32 * index
            width: 296
            height: 32
            padding: 0
            spacing: 10
            text: modelData
            checked: (card.app.shown >> index) & 1
            onToggled: card.app.shown ^= 1 << index

            indicator: Rectangle {
                x: box.leftPadding
                y: (box.height - height) / 2
                implicitWidth: 18
                implicitHeight: 18
                radius: 4
                color: box.checked ? Colors.primary : "#ffffff"
                border.width: 1
                border.color: box.checked ? Colors.primary : Colors.inputBorder

                Text {
                    visible: box.checked
                    anchors.centerIn: parent
                    text: "✓"
                    font.pixelSize: 12
                    font.weight: Font.Bold
                    color: "#ffffff"
                }
            }
            contentItem: Text {
                leftPadding: box.indicator.width + box.spacing
                text: box.text
                font.pixelSize: 14
                color: Colors.text
                verticalAlignment: Text.AlignVCenter
            }
        }
    }

    Text {
        x: 20
        y: 196
        height: 28
        verticalAlignment: Text.AlignVCenter
        text: "Compare to previous period"
        font.pixelSize: 14
        color: Colors.text
    }
    BenchSwitch {
        x: parent.width - 20 - width
        y: 199
        text: "Compare to previous period"
        checked: card.app.compare
        onToggled: card.app.compare = checked
    }

    BenchButton {
        x: parent.width - 20 - 100 - 12 - width
        y: 264
        width: 100
        primary: false
        text: "Reset"
        onClicked: card.reset()
    }
    BenchButton {
        x: parent.width - 20 - width
        y: 264
        width: 100
        text: "Apply"
    }
}
