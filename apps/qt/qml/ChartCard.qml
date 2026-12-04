pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls.Basic
import GuiBench

// The chart card: the title, the segmented control (three Buttons) and the bars of the selected
// series, with the previous period beside them while compare is on.
Card {
    id: card

    required property AppState app

    Text {
        x: 20
        y: 20
        text: "Revenue"
        font.pixelSize: 16
        font.weight: Font.DemiBold
        color: Colors.text
    }

    Rectangle {
        anchors.right: parent.right
        anchors.rightMargin: 20
        y: 16
        width: 196
        height: 32
        radius: 8
        color: Colors.segmentTrack

        Row {
            x: 2
            y: 2

            Repeater {
                model: Spec.segments

                Button {
                    id: segment

                    required property int index
                    required property string modelData
                    readonly property bool selected: card.app.segment === index

                    width: 64
                    height: 28
                    padding: 0
                    text: modelData
                    onClicked: card.app.segment = index

                    background: Rectangle {
                        radius: 6
                        color: segment.selected ? "#ffffff" : "transparent"

                        Shadow { visible: segment.selected; blur: 3; offsetY: 1; alpha: 25; radius: 6 }
                    }
                    contentItem: Text {
                        text: segment.text
                        font.pixelSize: 13
                        font.weight: Font.DemiBold
                        color: segment.selected ? Colors.text : Colors.muted
                        horizontalAlignment: Text.AlignHCenter
                        verticalAlignment: Text.AlignVCenter
                    }
                }
            }
        }
    }

    // The plot, 600x228, its baseline at the bottom.
    Item {
        x: 20
        y: 72
        width: 600
        height: 228

        Repeater {
            model: [12, 66, 120, 174]

            Rectangle {
                required property int modelData

                y: modelData
                width: 600
                height: 1
                color: Colors.grid
            }
        }

        Repeater {
            model: Spec.chartBars

            Item {
                id: slot

                required property int index

                x: index * 25
                width: 25
                height: 228

                Rectangle {
                    visible: card.app.compare
                    x: 3
                    width: 8
                    height: Spec.previousHeight(card.app.segment, slot.index)
                    y: 228 - height
                    radius: 4
                    color: Colors.barPrevious
                }
                Rectangle {
                    x: card.app.compare ? 13 : 4
                    width: card.app.compare ? 8 : 17
                    height: Spec.barHeight(card.app.segment, slot.index)
                    y: 228 - height
                    radius: 4
                    color: Colors.bar
                }
            }
        }
    }
}
