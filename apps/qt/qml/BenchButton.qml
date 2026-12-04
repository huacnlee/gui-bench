import QtQuick
import QtQuick.Controls.Basic

// Qt's Button in the look of the spec: a primary button (filled, with the small shadow) or a
// secondary one (white with a border), radius 8, 14 px semibold text.
Button {
    id: control

    property bool primary: true

    padding: 0
    implicitHeight: 36

    background: Rectangle {
        radius: 8
        color: control.primary ? Colors.primary : Colors.secondaryBg
        border.width: control.primary ? 0 : 1
        border.color: Colors.secondaryBorder

        Shadow { visible: control.primary; blur: 3; offsetY: 1; alpha: 25; radius: 8 }
    }
    contentItem: Text {
        text: control.text
        font.pixelSize: 14
        font.weight: Font.DemiBold
        color: control.primary ? Colors.primaryText : Colors.text
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
    }
}
