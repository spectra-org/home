pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// The room switch: the room's name as a
// pill that opens a menu of the rooms with something to show (the
// computer's first, marked; each with its ° and lights on); away from the
// computer's room a tonal chip with its name leads back. Then the
// overview button (grid_view) and the open-in-HA link. The menu opens
// over the card when a HomeMenuLayer is there (the widget), else inline
// under the header (the popout). One room only: the name alone.
//   info:     HomeInfo (the live one: every room)
//   room:     the room looked at ("" = the computer's)
//   overview: show the overview button
//   link:     show the open-in-HA button (the room's page)
//   picked(id): a room was chosen ("" = back to the computer's)
Column {
    id: root

    required property var info
    property string room: ""
    property bool overview: true
    property bool link: true

    signal roomPicked(string id)

    readonly property var rooms: H.rooms(info)
    readonly property string hereId: H.hereId(info)
    readonly property bool away: room !== "" && room !== hereId
    readonly property var shown: away ? H.roomOf(info, room) : null
    readonly property string name: shown?.area?.name ?? info?.area?.name ?? "Home"
    readonly property string linkUrl: (away ? shown?.link : info?.link) ?? ""

    // What a HomeMenuLayer reads off its field.
    readonly property var options: rooms.map(r => ({
                value: r.here ? "" : r.area.id,
                text: r.area.name,
                icon: H.roomGlyph(r.area),
                mark: r.here ? "computer" : "",
                detail: H.roomSummary(r)
            }))
    readonly property string current: away ? room : ""
    readonly property real pillHeight: bar.height
    // The menu's width (a HomeMenuLayer reads it; inline: the header's).
    property real menuWidth: width
    property bool open: false
    property Item menuLayer: null
    readonly property bool expanded: open || (menuLayer !== null && menuLayer.field === root)

    signal picked(string option)
    onPicked: option => root.roomPicked(option)

    spacing: Look.space.xs

    function findLayer(): Item {
        for (let p = parent; p; p = p.parent) {
            if (p.homeMenuLayer !== undefined && p.homeMenuLayer !== null)
                return p.homeMenuLayer;
        }
        return null;
    }
    function toggle(): void {
        menuLayer = findLayer();
        if (menuLayer !== null)
            menuLayer.toggle(root);
        else
            open = !open;
    }

    Item {
        id: bar
        width: root.width
        height: Look.control.sm

        readonly property bool many: root.rooms.length > 1
        // Widths without loops: the buttons, then the back chip (at most
        // half of what is left), then the name pill.
        readonly property real free: width - buttons.width - Look.space.sm
        readonly property real padL: many ? Look.space.md : Look.space.xs
        readonly property real padR: many ? Look.space.sm : 0
        readonly property real chevW: many ? Look.icon.md + Look.space.xs : 0
        readonly property real pillNatural: title.implicitWidth + padL + padR + chevW
        // The back chip with the name when both fit, else the glyph alone.
        readonly property bool backNamed: pillNatural + Look.space.sm + back.natural <= free
        readonly property real backW: root.away ? (backNamed ? back.natural : Look.control.sm) : 0
        readonly property real pillW: Math.min(pillNatural, free - (root.away ? backW + Look.space.sm : 0))

        Rectangle {
            id: pill
            x: bar.many ? -Look.space.xs : 0
            anchors.verticalCenter: parent.verticalCenter
            width: bar.pillW
            height: Look.control.sm
            radius: Look.radiusFull
            color: bar.many ? Look.surfaceColor("high") : "transparent"

            Rectangle {
                anchors.fill: parent
                radius: parent.radius
                color: Theme.onSurface
                opacity: bar.many && hover.hovered ? Look.stateLayer.hover : 0
            }
            Label {
                id: title
                x: bar.padL
                width: Math.max(0, pill.width - bar.padL - bar.padR - bar.chevW)
                anchors.verticalCenter: parent.verticalCenter
                role: "title"
                elide: Text.ElideRight
                text: root.name
            }
            Icon {
                visible: bar.many
                anchors.right: parent.right
                anchors.rightMargin: bar.padR
                anchors.verticalCenter: parent.verticalCenter
                name: root.expanded ? "expand_less" : "expand_more"
                size: Look.icon.md
                color: Theme.onSurfaceVariant
            }
            HoverHandler {
                id: hover
                enabled: bar.many
            }
            MouseArea {
                anchors.fill: parent
                enabled: bar.many
                cursorShape: Qt.PointingHandCursor
                onClicked: root.toggle()
            }
            Accessible.role: Accessible.ComboBox
            Accessible.name: "Room: " + root.name
        }

        // Back to the computer's room: its own place after the name, never
        // over it; a long name elides.
        Rectangle {
            id: back
            readonly property string text: root.info?.area?.name ?? ""
            readonly property real natural: Look.space.sm + backIcon.width + Look.space.xs + backLabel.implicitWidth + Look.space.md
            visible: root.away
            x: pill.x + pill.width + Look.space.sm
            anchors.verticalCenter: parent.verticalCenter
            width: bar.backW
            height: Look.control.sm
            radius: Look.radiusFull
            color: Theme.secondaryContainer

            Row {
                id: backRow
                x: bar.backNamed ? Look.space.sm : (back.width - backIcon.width) / 2
                anchors.verticalCenter: parent.verticalCenter
                spacing: Look.space.xs

                Icon {
                    id: backIcon
                    anchors.verticalCenter: parent.verticalCenter
                    name: "computer"
                    size: Look.icon.sm
                    filled: true
                    color: Theme.onSecondaryContainer
                }
                Label {
                    id: backLabel
                    visible: bar.backNamed
                    anchors.verticalCenter: parent.verticalCenter
                    width: Math.max(0, back.width - backRow.x - backIcon.width - Look.space.xs - Look.space.md)
                    role: "label"
                    elide: Text.ElideRight
                    color: Theme.onSecondaryContainer
                    text: back.text
                }
            }

            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: root.roomPicked("")
            }
            Accessible.role: Accessible.Button
            Accessible.name: "Back to " + back.text
        }
        Row {
            id: buttons
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter

            IconButton {
                visible: root.overview
                size: "sm"
                kind: "plain"
                icon: "grid_view"
                accessibleName: "Home overview"
                onClicked: Home.openOverview("")
            }
            IconButton {
                visible: root.link && root.linkUrl !== ""
                size: "sm"
                kind: "plain"
                icon: "open_in_new"
                accessibleName: "Open in Home Assistant"
                onClicked: Home.openInHa({
                    link: root.linkUrl
                })
            }
        }
    }

    HomeMenu {
        visible: root.open
        width: root.width
        options: root.options
        current: root.current
        onPicked: option => {
            root.open = false;
            root.picked(option);
        }
    }
}
