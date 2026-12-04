import QtQuick
import QtQuick.Controls.Basic

// Qt's Switch in the look of the spec: a 40x22 track, radius 11, with an 18 px knob 2 px inside.
Switch {
    id: control

    padding: 0
    implicitWidth: 40
    implicitHeight: 22

    indicator: Rectangle {
        x: control.leftPadding
        y: control.topPadding + (control.availableHeight - height) / 2
        implicitWidth: 40
        implicitHeight: 22
        radius: 11
        color: control.checked ? Colors.primary : Colors.switchOff

        Rectangle {
            x: control.checked ? 20 : 2
            y: 2
            width: 18
            height: 18
            radius: 9
            color: "#ffffff"

            Shadow { blur: 3; offsetY: 1; alpha: 25; radius: 9; exact: true }
        }
    }
    // The text names the switch for accessibility; the spec shows no label beside it.
    contentItem: Item {}
}
