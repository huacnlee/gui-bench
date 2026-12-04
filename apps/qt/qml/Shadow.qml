import QtQuick

// The drop shadow of its parent, drawn under it: `SHADOW_CARD` unless set otherwise. The image
// comes from the shadow provider (`src/shadow.cpp`): a nine-patch for any box of `radius`, or with
// `exact`, the shadow of one box of the parent's size.
BorderImage {
    property real blur: 12
    property real offsetY: 4
    property int alpha: 10
    property real radius: 12
    property bool exact: false
    readonly property int margin: Math.ceil(blur * 1.5)
    readonly property int edge: exact ? 0 : 2 * margin + Math.ceil(radius)

    z: -1
    x: -margin
    y: -margin + offsetY
    width: parent.width + 2 * margin
    height: parent.height + 2 * margin
    source: "image://shadow/" + blur + "/" + radius + "/" + alpha
            + (exact ? "/" + parent.width + "/" + parent.height : "")
    border { left: edge; right: edge; top: edge; bottom: edge }
}
