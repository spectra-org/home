pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../../../../modules/home/home.js" as H
import "../../../../modules/home/boards.js" as B
import "../.."
import "../../blocks"
import ".."

// The home overview: one content item in three places (`[overview] place`):
// the big panel (default), the app window (with a room sidebar), the
// drawer (one column). The grid: a greeting with "All lights off", the
// summary strip, the quick scenes (HA scenes in no area), a card per room
// (HomeRoomCard; the drawer: a row per room). A room: the room switch
// with a back arrow, then its controls (HomeRoomPage wide,
// HomeRoomSections in the drawer), the same components as the popout.
// A dashboard (from the window's sidebar):
// its title, a view picker when it has several, Edit in Home Assistant
// (the generated Lights page: the lights on, All on, All off), then
// HomeBoardPage (tiles) or HomeLightsPage.
// Accounts: the header's Accounts button shows the accounts page
// (HomeAccountsView) in place of the home; so does nothing connected.
// Keys: Esc back, then close; Backspace the grid; Ctrl+←/→ the rooms.
//   place: "panel" | "window" | "drawer"
//   info:  HomeInfo (default: live); room: the open room ("" = the grid);
//   board: the open dashboard ("" = none; B.LIGHTS the Lights page)
//   closeRequested()
FocusScope {
    id: root

    property string place: "panel"
    property var info: Home.info
    property string room: Home.overviewRoom
    property string board: Home.overviewBoard
    property int boardView: 0
    property date now: new Date()

    signal closeRequested

    readonly property bool narrow: place === "drawer"
    readonly property bool sidebar: place === "window"
    readonly property var rooms: H.rooms(info)
    readonly property string hereId: H.hereId(info)
    readonly property var view: H.roomView(info, room)
    readonly property real pad: Look.space.xl
    readonly property bool lightsPage: board === B.LIGHTS
    readonly property var boardData: lightsPage ? null : B.boardOf(info, board)
    readonly property bool showsBoard: lightsPage || boardData !== null
    readonly property bool showsGrid: room === "" && !showsBoard
    // The accounts page, asked for or while nothing is connected.
    property bool accounts: Home.overviewAccounts
    readonly property bool showsAccounts: accounts || info?.status !== "ok"

    onBoardChanged: boardView = 0

    function step(dir: int): void {
        if (rooms.length === 0)
            return;
        const i = rooms.findIndex(r => r.area.id === room);
        const n = i < 0 ? (dir > 0 ? 0 : rooms.length - 1) : (i + dir + rooms.length) % rooms.length;
        Home.showRoom(rooms[n].area.id);
    }

    Keys.onPressed: e => {
        if (e.key === Qt.Key_Escape && root.showsAccounts) {
            if (Home.ok && Home.overviewAccounts)
                Home.showAccounts(false);
            else
                root.closeRequested();
        } else if (e.key === Qt.Key_Escape) {
            if (root.room !== "" || root.board !== "")
                Home.showRoom("");
            else
                root.closeRequested();
        } else if (e.key === Qt.Key_Backspace) {
            Home.showRoom("");
        } else if ((e.modifiers & Qt.ControlModifier) && (e.key === Qt.Key_Left || e.key === Qt.Key_Right)) {
            root.step(e.key === Qt.Key_Right ? 1 : -1);
        } else {
            return;
        }
        e.accepted = true;
    }

    Loader {
        active: root.showsAccounts
        anchors.fill: parent
        sourceComponent: HomeAccountsView {
            place: root.place
            pad: root.pad
            onCloseRequested: root.closeRequested()
        }
    }

    HomeSidebar {
        id: side
        visible: root.sidebar && !root.showsAccounts
        width: visible ? HomeLook.sidebarWidth : 0
        height: root.height
        info: root.info
        room: root.room
        board: root.board
    }

    Item {
        id: main
        visible: !root.showsAccounts
        x: side.width
        width: root.width - side.width
        height: root.height

        // The header: the greeting (grid) or the room switch (a room).
        Item {
            id: head
            x: root.pad
            y: root.narrow ? Look.padding : root.pad
            width: main.width - 2 * root.pad
            height: Math.max(Look.control.md, roomHead.visible ? roomHead.height : 0)

            IconButton {
                id: backBtn
                visible: root.room !== ""
                anchors.verticalCenter: parent.verticalCenter
                size: "sm"
                kind: "plain"
                icon: "arrow_back"
                accessibleName: "Overview"
                onClicked: Home.showRoom("")
            }
            HomeRoomHeader {
                id: roomHead
                visible: root.room !== ""
                anchors.left: backBtn.right
                anchors.leftMargin: Look.space.sm
                anchors.right: accountsBtn.left
                anchors.rightMargin: Look.space.sm
                anchors.verticalCenter: parent.verticalCenter
                info: root.info
                room: root.room === root.hereId ? "" : root.room
                overview: false
                onRoomPicked: id => Home.showRoom(id === "" ? root.hereId : id)
            }
            Label {
                visible: root.showsGrid
                anchors.left: parent.left
                anchors.right: allOff.left
                anchors.rightMargin: Look.space.md
                anchors.verticalCenter: parent.verticalCenter
                role: root.narrow ? "headline" : "headlineLarge"
                elide: Text.ElideRight
                text: root.narrow ? "Home" : H.greeting(root.now.getHours())
            }
            // A dashboard: its title (the Lights page marked generated) …
            Row {
                visible: root.showsBoard
                anchors.left: parent.left
                anchors.right: boardTools.left
                anchors.rightMargin: Look.space.md
                anchors.verticalCenter: parent.verticalCenter
                spacing: Look.space.sm

                Label {
                    width: Math.min(implicitWidth, parent.width - (gen.visible ? gen.width + parent.spacing : 0))
                    anchors.verticalCenter: parent.verticalCenter
                    role: root.narrow ? "headline" : "headlineLarge"
                    elide: Text.ElideRight
                    text: root.lightsPage ? "Lights" : (root.boardData?.title ?? "")
                }
                Chip {
                    id: gen
                    visible: root.lightsPage
                    anchors.verticalCenter: parent.verticalCenter
                    kind: "surface"
                    text: "Generated"
                }
            }
            // … and its tools: the lights on, All on, All off; or the view
            // picker and Edit in Home Assistant.
            Row {
                id: boardTools
                visible: root.showsBoard
                anchors.right: accountsBtn.left
                anchors.rightMargin: Look.space.sm
                anchors.verticalCenter: parent.verticalCenter
                spacing: Look.space.sm

                Label {
                    visible: root.lightsPage
                    anchors.verticalCenter: parent.verticalCenter
                    role: "body"
                    color: Theme.onSurfaceVariant
                    text: B.lightsCount(root.info)
                }
                Button {
                    visible: root.lightsPage
                    size: "sm"
                    kind: "tonal"
                    icon: "lightbulb"
                    text: "All on"
                    onClicked: Home.lights("", true)
                }
                Button {
                    visible: root.lightsPage
                    size: "sm"
                    kind: "tonal"
                    icon: "light_off"
                    text: "All off"
                    onClicked: Home.lights("", false)
                }
                Segmented {
                    visible: !root.lightsPage && (root.boardData?.views ?? []).length > 1
                    anchors.verticalCenter: parent.verticalCenter
                    interactive: true
                    options: (root.boardData?.views ?? []).map((v, i) => ({
                                icon: B.glyph(v.icon, ""),
                                text: v.title ?? ("View " + (i + 1))
                            }))
                    current: root.boardView
                    onPicked: i => root.boardView = i
                }
                Button {
                    readonly property string link: ((root.boardData?.views ?? [])[root.boardView]?.link) ?? root.boardData?.link ?? ""
                    visible: !root.lightsPage && link !== ""
                    size: "sm"
                    kind: "tonal"
                    icon: "edit"
                    text: "Edit in Home Assistant"
                    onClicked: Home.openInHa({
                        link: link
                    })
                }
            }
            Button {
                id: allOff
                visible: root.showsGrid && (root.info?.house?.lights_on ?? 0) > 0
                anchors.right: accountsBtn.left
                anchors.rightMargin: Look.space.sm
                anchors.verticalCenter: parent.verticalCenter
                size: "sm"
                kind: "tonal"
                icon: "lightbulb"
                text: "All lights off"
                onClicked: Home.lights("", false)
            }
            // The accounts page.
            IconButton {
                id: accountsBtn
                anchors.right: closeBtn.left
                anchors.verticalCenter: parent.verticalCenter
                size: "sm"
                kind: "plain"
                icon: "manage_accounts"
                accessibleName: "Accounts"
                onClicked: Home.showAccounts(true)
            }
            IconButton {
                id: closeBtn
                visible: root.place !== "window"
                width: visible ? implicitWidth : 0
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                size: "sm"
                kind: "plain"
                icon: "close"
                accessibleName: "Close"
                onClicked: root.closeRequested()
            }
        }

        StyledFlickable {
            id: flick
            x: root.pad
            y: head.y + head.height + Look.space.lg
            width: main.width - 2 * root.pad
            height: main.height - y - (root.narrow ? Look.padding : root.pad)
            contentHeight: body.implicitHeight
            boundsBehavior: Flickable.StopAtBounds
            clip: true

            Column {
                id: body
                width: flick.width
                spacing: Look.space.lg

                // --- The grid ---
                HomeSummary {
                    visible: root.showsGrid && tiles.length > 0
                    width: body.width
                    info: root.info
                    perRow: root.narrow ? 2 : 4
                }
                Column {
                    visible: root.showsGrid && (root.info?.house?.scenes ?? []).length > 0
                    width: body.width
                    spacing: Look.space.sm

                    Label {
                        role: "label"
                        color: Theme.onSurfaceVariant
                        text: "Scenes"
                    }
                    HomeScenes {
                        width: body.width
                        scenes: root.info?.house?.scenes ?? []
                    }
                }
                Flow {
                    id: grid
                    readonly property int cols: Math.max(1, Math.floor((width + spacing) / (HomeLook.roomCardMin + spacing)))
                    readonly property real cardW: (width - (cols - 1) * spacing) / cols
                    visible: root.showsGrid && !root.narrow
                    width: body.width
                    spacing: Look.space.md

                    Repeater {
                        model: grid.visible ? root.rooms : []
                        HomeRoomCard {
                            required property var modelData
                            width: grid.cardW
                            room: modelData
                        }
                    }
                }
                Column {
                    visible: root.showsGrid && root.narrow
                    width: body.width
                    spacing: Look.space.sm

                    Repeater {
                        model: root.showsGrid && root.narrow ? root.rooms : []
                        HomeRoomRow {
                            required property var modelData
                            width: body.width
                            room: modelData
                        }
                    }
                }

                // --- A dashboard ---
                Loader {
                    active: root.showsBoard
                    visible: active
                    width: body.width
                    sourceComponent: root.lightsPage ? lightsComp : boardComp
                }

                // --- A room ---
                HomeFacts {
                    visible: root.room !== "" && !root.narrow && !empty
                    facts: root.view?.facts ?? ({})
                }
                Loader {
                    active: root.room !== ""
                    visible: active
                    width: body.width
                    sourceComponent: root.narrow ? sections : page
                }
            }
        }
    }

    Component {
        id: boardComp
        HomeBoardPage {
            width: body.width
            board: root.boardData
            view: root.boardView
        }
    }
    Component {
        id: lightsComp
        HomeLightsPage {
            width: body.width
            info: root.info
        }
    }
    Component {
        id: page
        HomeRoomPage {
            width: body.width
            info: root.view
        }
    }
    Component {
        id: sections
        HomeRoomSections {
            width: body.width
            info: root.view
        }
    }

    // The greeting follows the clock.
    Timer {
        interval: 60000
        repeat: true
        running: root.visible
        onTriggered: root.now = new Date()
    }
}
