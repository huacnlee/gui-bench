import QtQuick

// What the user changed in the app: the page, the filters, the sorting and the live ticks. The
// pages are made and dropped as the nav switches them, so their state lives here.
QtObject {
    property int active: 0
    property int tick: 0
    /// Bit k is set while the status of filter row k is shown.
    property int shown: 15
    property bool compare: false
    property int segment: 0
    property bool sorted: false
}
