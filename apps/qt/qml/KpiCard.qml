pragma ComponentBehavior: Bound

import QtQuick
import GuiBench

// A metric card: the label, the value (live while the live switch is on), the delta pill and
// the sparkline.
Card {
    id: card

    required property AppState app
    required property int index
    required property var modelData

    Text {
        x: 20
        y: 18
        text: card.modelData.label
        font.pixelSize: 13
        color: Colors.muted
    }
    Text {
        x: 20
        y: 40
        text: Spec.kpiValue(card.index, card.app.tick)
        font.pixelSize: 24
        font.weight: Font.Bold
        color: Colors.text
    }
    Rectangle {
        x: 20
        y: 78
        width: delta.implicitWidth + 16
        height: 22
        radius: 11
        color: card.modelData.up ? Colors.upBg : Colors.downBg

        Text {
            id: delta
            anchors.centerIn: parent
            text: card.modelData.delta
            font.pixelSize: 12
            font.weight: Font.DemiBold
            color: card.modelData.up ? Colors.upText : Colors.downText
        }
    }
    Repeater {
        model: card.modelData.spark

        Rectangle {
            required property int index
            required property int modelData

            x: card.width - 20 - 6 - (11 - index) * 9
            y: 92 - height
            width: 6
            height: modelData
            radius: 2
            color: Colors.spark
        }
    }
}
