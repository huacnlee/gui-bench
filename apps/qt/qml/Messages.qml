pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls.Basic

// The messages page: one ScrollView with a card per message (a Column with a Repeater).
ScrollView {
    id: page

    required property var messages

    contentWidth: availableWidth

    Column {
        width: page.availableWidth
        padding: 24
        spacing: 12

        Repeater {
            model: page.messages

            MessageCard {
                width: page.availableWidth - 48
            }
        }
    }
}
