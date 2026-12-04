import QtQuick
import GuiBench

// The header of the orders: the column titles over a 1 px rule. A tap on "AMOUNT" toggles the
// sorting. With `rounded`, the top corners take the card's radius.
Rectangle {
    id: header

    property bool rounded: true
    property bool sorted: false

    signal sortClicked

    height: 44
    radius: rounded ? 12 : 0
    color: Colors.tableHeaderBg

    // Squares the bottom corners of the rounded header.
    Rectangle {
        visible: header.rounded
        y: 22
        width: parent.width
        height: 22
        color: Colors.tableHeaderBg
    }
    Rectangle {
        y: 43
        width: parent.width
        height: 1
        color: Colors.rule
    }

    component Title: Text {
        anchors.verticalCenter: parent.verticalCenter
        font.pixelSize: 12
        font.weight: Font.DemiBold
        color: Colors.muted
    }

    Title { x: 24; text: Spec.columns[0] }
    Title { x: 140; text: Spec.columns[1] }
    Title { x: 440; text: Spec.columns[2] }
    Title { x: 600; text: Spec.columns[3] }

    Item {
        x: parent.width - 24 - width
        width: 120
        height: 44

        Title {
            anchors.right: parent.right
            text: Spec.columns[4]
            color: header.sorted ? Colors.primary : Colors.muted
        }
        TapHandler {
            onTapped: header.sortClicked()
        }
    }
}
