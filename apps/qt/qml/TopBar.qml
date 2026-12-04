import QtQuick
import QtQuick.Controls.Basic
import GuiBench

// The top bar: the page title, and from the right edge the avatar, the export button with its
// menu, the spinner (BusyIndicator), the live switch and the search input (TextField).
Rectangle {
    id: bar

    required property AppState app
    readonly property alias live: liveSwitch.checked
    readonly property alias search: field.text

    function clearSearch() {
        field.clear();
    }

    color: Colors.topbarBg

    Rectangle {
        anchors.bottom: parent.bottom
        width: parent.width
        height: 1
        color: Colors.rule
    }

    Text {
        x: 24
        y: 32 - height / 2
        width: field.x - 24 - 16
        elide: Text.ElideRight
        text: Spec.navItems[bar.app.active]
        font.pixelSize: 20
        font.weight: Font.DemiBold
        color: Colors.text
    }

    TextField {
        id: field

        x: liveSwitch.x - 20 - width
        y: 14
        width: 280
        height: 36
        leftPadding: 12
        rightPadding: 12
        topPadding: 0
        bottomPadding: 0
        verticalAlignment: TextInput.AlignVCenter
        placeholderText: "Search customers"
        placeholderTextColor: Colors.sidebarMuted
        color: Colors.text
        font.pixelSize: 14
        background: Rectangle {
            radius: 8
            color: Colors.inputBg
            border.width: 1
            border.color: field.activeFocus ? Colors.primary : Colors.inputBorder
        }
    }

    BenchSwitch {
        id: liveSwitch

        x: spinner.x - 24 - width
        y: 21
        text: "Live updates"
    }

    BusyIndicator {
        id: spinner

        x: exportButton.x - 36 - width
        y: 20
        padding: 0
        implicitWidth: 24
        implicitHeight: 24
        running: liveSwitch.checked

        contentItem: Item {
            visible: spinner.running

            Rectangle {
                anchors.fill: parent
                radius: 6
                color: Colors.primary

                RotationAnimator on rotation {
                    from: 0
                    to: 360
                    duration: 1000
                    loops: Animation.Infinite
                    running: spinner.running
                }
            }
        }
    }

    BenchButton {
        id: exportButton

        x: avatar.x - 24 - width
        y: 14
        width: 96
        text: "Export"
        onClicked: menu.visible ? menu.close() : menu.open()

        Menu {
            id: menu

            y: exportButton.height + 4
            width: 160
            padding: 4
            // A press on the button toggles the menu through `onClicked`; any other press closes it.
            closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutsideParent

            background: Rectangle {
                implicitWidth: 160
                color: Colors.cardBg
                radius: 8
                border.width: 1
                border.color: Colors.rule

                Shadow { radius: 8 }
            }

            ExportItem { text: Spec.menuItems[0] }
            ExportItem { text: Spec.menuItems[1] }
            ExportItem { text: Spec.menuItems[2] }
        }
    }

    Rectangle {
        id: avatar

        x: parent.width - 24 - width
        y: 14
        width: 36
        height: 36
        radius: 18
        color: Colors.user

        Text {
            anchors.centerIn: parent
            text: "AL"
            font.pixelSize: 13
            font.weight: Font.DemiBold
            color: "#ffffff"
        }
    }

    component ExportItem: MenuItem {
        id: item

        implicitHeight: 36
        padding: 0
        hoverEnabled: true
        contentItem: Text {
            leftPadding: 12
            text: item.text
            font.pixelSize: 14
            color: Colors.text
            verticalAlignment: Text.AlignVCenter
        }
        background: Rectangle {
            radius: 6
            color: item.hovered ? Colors.menuHover : "transparent"
        }
    }
}
