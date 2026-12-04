pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls.Basic
import GuiBench

// The sidebar: the brand, the nav items (ItemDelegates) and the user at the bottom.
Rectangle {
    id: sidebar

    required property AppState app

    color: Colors.sidebarBg

    Rectangle {
        x: 20
        y: 18
        width: 28
        height: 28
        radius: 8
        color: Colors.logo
    }
    Text {
        x: 60
        y: 32 - height / 2
        text: "Acme Analytics"
        font.pixelSize: 16
        font.weight: Font.Bold
        color: "#ffffff"
    }

    Repeater {
        model: Spec.navItems

        ItemDelegate {
            id: item

            required property int index
            required property string modelData
            readonly property bool current: sidebar.app.active === index

            x: 12
            y: 80 + 44 * index
            width: 216
            height: 40
            padding: 0
            // Hover follows the platform theme by default, and some themes turn it off.
            hoverEnabled: true
            text: modelData
            onClicked: sidebar.app.active = index

            background: Rectangle {
                radius: 8
                color: item.current ? Colors.navActive : item.hovered ? Colors.navHover : "transparent"
            }
            contentItem: Item {
                Rectangle {
                    x: 16
                    y: 12
                    width: 16
                    height: 16
                    radius: 4
                    color: item.current ? Colors.navIconActive : Colors.navIcon
                }
                Text {
                    x: 44
                    anchors.verticalCenter: parent.verticalCenter
                    text: item.text
                    font.pixelSize: 14
                    color: item.current ? "#ffffff" : Colors.sidebarText
                }
                Rectangle {
                    visible: item.index === Spec.badgeItem
                    anchors.right: parent.right
                    anchors.rightMargin: 12
                    anchors.verticalCenter: parent.verticalCenter
                    width: badge.implicitWidth + 14
                    height: 20
                    radius: 10
                    color: Colors.badgeBg

                    Text {
                        id: badge
                        anchors.centerIn: parent
                        text: Spec.badgeCount
                        font.pixelSize: 12
                        font.weight: Font.DemiBold
                        color: "#ffffff"
                    }
                }
            }
        }
    }

    // The user block, its rule 80 px above the bottom (y 720 in an 800 px window).
    Item {
        anchors.bottom: parent.bottom
        width: parent.width
        height: 80

        Rectangle {
            width: parent.width
            height: 1
            color: Colors.sidebarRule
        }
        Rectangle {
            x: 20
            y: 20
            width: 32
            height: 32
            radius: 16
            color: Colors.user

            Text {
                anchors.centerIn: parent
                text: "AL"
                font.pixelSize: 12
                font.weight: Font.DemiBold
                color: "#ffffff"
            }
        }
        Text {
            x: 64
            y: 20
            height: 18
            verticalAlignment: Text.AlignVCenter
            text: "Ada Lovelace"
            font.pixelSize: 14
            color: "#ffffff"
        }
        Text {
            x: 64
            y: 38
            height: 16
            verticalAlignment: Text.AlignVCenter
            text: "Admin"
            font.pixelSize: 12
            color: Colors.sidebarMuted
        }
    }
}
