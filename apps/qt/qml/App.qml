pragma ComponentBehavior: Bound

import QtQuick
import GuiBench

// The `app` scenario: the sidebar, the top bar and the page of the active nav item.
Window {
    id: window

    width: 1280
    height: 800
    visible: true
    title: "gui-bench app"
    flags: Qt.Window | Qt.FramelessWindowHint
    color: Colors.pageBg

    AppState {
        id: appState
    }

    OrdersModel {
        id: orders
        count: Spec.rows
    }
    OrderFilter {
        id: arranged
        sourceModel: orders
        search: topBar.search
        shown: appState.shown
        sorted: appState.sorted
    }
    MessagesModel {
        id: messageModel
        count: Spec.rows
    }

    // The live ticks: one every 100 ms while the live switch is on, back to 0 when it goes off.
    Timer {
        interval: Spec.liveIntervalMs
        repeat: true
        running: topBar.live
        onTriggered: appState.tick += 1
        onRunningChanged: if (!running) appState.tick = 0
    }

    Sidebar {
        width: 240
        height: parent.height
        app: appState
    }

    Loader {
        x: 240
        y: 64
        width: parent.width - 240
        height: parent.height - 64
        sourceComponent: {
            const page = Spec.page(appState.active);
            return page === "overview" ? overview : page === "messages" ? feed : empty;
        }
    }

    TopBar {
        id: topBar

        x: 240
        width: parent.width - 240
        height: 64
        app: appState
    }

    Component {
        id: overview

        Overview {
            app: appState
            orders: arranged
            onReset: {
                appState.shown = 15;
                appState.compare = false;
                appState.segment = 0;
                topBar.clearSearch();
            }
        }
    }
    Component {
        id: feed

        Messages {
            messages: messageModel
        }
    }
    Component {
        id: empty

        Item {
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                y: 72
                text: "Nothing here yet"
                font.pixelSize: 14
                color: Colors.muted
            }
        }
    }
}
