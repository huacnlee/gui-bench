import QtQuick

// One order row, 52 px with its 1 px rule: the number, the customer with an avatar, the status
// pill, the progress bar and the amount, which ends 24 px from the right. The pointer over the
// row tints it at once.
Rectangle {
    id: row

    required property string number
    required property string customer
    required property string initials
    required property color avatar
    required property string statusLabel
    required property color statusBackground
    required property color statusColor
    required property int progress
    required property string amount

    height: 52
    color: hover.hovered ? Colors.rowHover : "transparent"

    HoverHandler {
        id: hover
    }

    Rectangle {
        y: 51
        width: parent.width
        height: 1
        color: Colors.rowRule
    }
    Text {
        x: 24
        y: 26 - height / 2
        text: row.number
        font.pixelSize: 14
        color: Colors.muted
    }
    Rectangle {
        x: 140
        y: 12
        width: 28
        height: 28
        radius: 14
        color: row.avatar

        Text {
            anchors.centerIn: parent
            text: row.initials
            font.pixelSize: 11
            font.weight: Font.DemiBold
            color: "#ffffff"
        }
    }
    Text {
        x: 180
        y: 26 - height / 2
        text: row.customer
        font.pixelSize: 14
        color: Colors.text
    }
    Rectangle {
        x: 440
        y: 15
        width: status.implicitWidth + 20
        height: 22
        radius: 11
        color: row.statusBackground

        Text {
            id: status
            anchors.centerIn: parent
            text: row.statusLabel
            font.pixelSize: 12
            font.weight: Font.DemiBold
            color: row.statusColor
        }
    }
    Rectangle {
        x: 600
        y: 23
        width: 120
        height: 6
        radius: 3
        color: Colors.track

        Rectangle {
            width: 120 * row.progress / 100
            height: 6
            radius: 3
            color: Colors.primary
        }
    }
    Text {
        anchors.right: parent.right
        anchors.rightMargin: 24
        y: 26 - height / 2
        text: row.amount
        font.pixelSize: 14
        font.weight: Font.DemiBold
        color: Colors.text
    }
}
