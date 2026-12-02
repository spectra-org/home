pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../../../../modules/home/home.js" as H
import "../../../../modules/home/boards.js" as B
import "../.."
import "../../blocks"
import ".."

// The app window's sidebar: Overview, then the rooms
// (the computer's marked, ° when a thermometer exists), then the Dashboards
// (the generated Lights page, then HA's
// dashboards with something to show), HA's host at the bottom (a click
// opens HA). The list scrolls when it is longer than the window.
//   info: HomeInfo; room: the open room ("" = the overview); board: the
//   open dashboard ("" = none)
Rectangle {
    id: root

    required property var info
    property string room: ""
    property string board: ""
    readonly property var boards: B.boards(info)
    readonly property bool lightsPage: B.lightRooms(info).length > 0

    color: Look.surfaceColor("low")

    component NavRow: Item {
        id: row
        property string icon: ""
        property string text: ""
        property string detail: ""
        property bool mark: false
        property bool current: false
        signal clicked

        width: nav.width
        height: Look.control.md

        Rectangle {
            anchors.fill: parent
            radius: Look.menuRowRadius
            color: row.current ? Theme.secondaryContainer : Theme.onSurface
            opacity: row.current ? 1 : hover.hovered ? Look.stateLayer.hover : 0
        }
        Icon {
            id: lead
            x: Look.space.md
            anchors.verticalCenter: parent.verticalCenter
            name: row.icon
            size: Look.icon.md
            filled: row.current
            color: row.current ? Theme.primary : Theme.onSurfaceVariant
        }
        Row {
            anchors.left: lead.right
            anchors.leftMargin: Look.space.md
            anchors.right: det.left
            anchors.rightMargin: Look.space.sm
            anchors.verticalCenter: parent.verticalCenter
            spacing: Look.space.xs

            Label {
                width: Math.min(implicitWidth, parent.width - (m.visible ? m.width + parent.spacing : 0))
                role: "body"
                elide: Text.ElideRight
                text: row.text
            }
            Icon {
                id: m
                visible: row.mark
                anchors.verticalCenter: parent.verticalCenter
                name: "computer"
                size: Look.icon.sm
                color: Theme.primary
            }
        }
        Label {
            id: det
            anchors.right: parent.right
            anchors.rightMargin: Look.space.md
            anchors.verticalCenter: parent.verticalCenter
            role: "caption"
            tabular: true
            color: Theme.onSurfaceVariant
            text: row.detail
        }
        HoverHandler {
            id: hover
        }
        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.PointingHandCursor
            onClicked: row.clicked()
        }
    }

    StyledFlickable {
        id: scroller
        x: Look.space.md
        y: Look.padding
        width: root.width - 2 * Look.space.md
        height: (host.visible ? host.y - Look.space.sm : root.height - Look.padding) - y
        contentHeight: nav.implicitHeight
        boundsBehavior: Flickable.StopAtBounds
        clip: true

        Column {
            id: nav
            width: scroller.width
            spacing: Look.space.xs

            Row {
                height: Look.control.md
                leftPadding: Look.space.md
                spacing: Look.space.md

                Icon {
                    anchors.verticalCenter: parent.verticalCenter
                    name: "home"
                    size: Look.icon.lg
                    filled: true
                    color: Theme.primary
                }
                Label {
                    anchors.verticalCenter: parent.verticalCenter
                    role: "headline"
                    text: "Home"
                }
            }
            NavRow {
                icon: "grid_view"
                text: "Overview"
                current: root.room === "" && root.board === ""
                onClicked: Home.showRoom("")
            }
            Label {
                leftPadding: Look.space.md
                topPadding: Look.space.md
                bottomPadding: Look.space.xs
                role: "label"
                color: Theme.onSurfaceVariant
                text: "Rooms"
            }
            Repeater {
                model: H.rooms(root.info)
                NavRow {
                    required property var modelData
                    icon: H.roomGlyph(modelData.area)
                    text: modelData.area.name
                    mark: modelData.here
                    detail: modelData.facts?.temperature ? H.degrees(modelData.facts.temperature.value, true) : ""
                    current: root.room === modelData.area.id
                    onClicked: Home.showRoom(modelData.area.id)
                }
            }
            Label {
                visible: root.lightsPage || root.boards.length > 0
                leftPadding: Look.space.md
                topPadding: Look.space.md
                bottomPadding: Look.space.xs
                role: "label"
                color: Theme.onSurfaceVariant
                text: "Dashboards"
            }
            NavRow {
                visible: root.lightsPage
                icon: "lightbulb"
                text: "Lights"
                detail: (root.info?.house?.lights_on ?? 0) > 0 ? root.info.house.lights_on + " on" : ""
                current: root.board === B.LIGHTS
                onClicked: Home.showBoard(B.LIGHTS)
            }
            Repeater {
                model: root.boards
                NavRow {
                    required property var modelData
                    icon: B.boardGlyph(modelData)
                    text: modelData.title
                    current: root.board === modelData.id
                    onClicked: Home.showBoard(modelData.id)
                }
            }
        }
    }

    NavRow {
        id: host
        anchors.bottom: parent.bottom
        anchors.bottomMargin: Look.padding
        x: Look.space.md
        visible: (root.info?.host ?? "") !== ""
        icon: "cloud_done"
        text: root.info?.host ?? ""
        detail: ""
        onClicked: {
            const l = root.info?.link ?? "";
            if (l !== "")
                Home.openInHa({
                    link: l.replace(/\/config\/areas\/area\/.*$/, "/")
                });
        }
    }
}
