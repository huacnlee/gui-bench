import QtQuick

// One message card: the avatar, the author and the time on one line, and the body, which wraps
// at the right padding; the card is as tall as its body.
Card {
    id: card

    required property string author
    required property string initials
    required property color avatar
    required property string time
    required property string body

    height: 16 + 20 + bodyText.height + 16

    Rectangle {
        x: 20
        y: 16
        width: 36
        height: 36
        radius: 18
        color: card.avatar

        Text {
            anchors.centerIn: parent
            text: card.initials
            font.pixelSize: 13
            font.weight: Font.DemiBold
            color: "#ffffff"
        }
    }
    Row {
        x: 68
        y: 16
        height: 20
        spacing: 8

        Text {
            height: 20
            verticalAlignment: Text.AlignVCenter
            text: card.author
            font.pixelSize: 14
            font.weight: Font.DemiBold
            color: Colors.text
        }
        Text {
            height: 20
            verticalAlignment: Text.AlignVCenter
            text: card.time
            font.pixelSize: 13
            color: Colors.muted
        }
    }
    Text {
        id: bodyText

        x: 68
        y: 36
        width: card.width - 68 - 20
        wrapMode: Text.Wrap
        lineHeightMode: Text.FixedHeight
        lineHeight: 20
        text: card.body
        font.pixelSize: 14
        color: Colors.text
    }
}
