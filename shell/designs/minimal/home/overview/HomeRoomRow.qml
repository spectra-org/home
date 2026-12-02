import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// A room as a row (the drawer's): glyph, name (the
// computer's room marked) over its summary ("21.8° · 2 of 3 lights on ·
// heating to 22°"), a switch for all its lights, a chevron; a click opens
// the room.
//   room: a HomeRoom
Rectangle {
    id: root

    required property var room
    readonly property var climate: (room.entities ?? []).find(e => e.kind === "climate") ?? null
    readonly property string line: {
        const parts = [];
        if (room.facts?.temperature)
            parts.push(H.degrees(room.facts.temperature.value, true));
        if (room.facts?.humidity && !room.lights)
            parts.push(H.percent(room.facts.humidity.value) + " humidity");
        if (room.lights > 0)
            parts.push(H.lightsLine(room));
        if (climate !== null && climate.state !== "off")
            parts.push(H.climateTo(climate).toLowerCase() + " " + H.degrees(climate.target, true));
        return parts.length > 0 ? parts.join(" · ") : (H.hasControls(room) ? "" : "No controls");
    }

    implicitHeight: Look.control.lg + Look.space.sm
    radius: Look.radiusNormal
    color: Look.surfaceColor("high")

    Rectangle {
        anchors.fill: parent
        radius: parent.radius
        color: Theme.onSurface
        opacity: hover.hovered ? Look.stateLayer.hover : 0
    }
    HoverHandler {
        id: hover
    }
    MouseArea {
        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        onClicked: Home.showRoom(root.room.area.id)
    }

    HomeGlyph {
        id: glyph
        x: Look.space.md
        anchors.verticalCenter: parent.verticalCenter
        icon: H.roomGlyph(root.room.area)
        on: root.room.lights_on > 0
        tint: Theme.primary
    }
    Column {
        anchors.left: glyph.right
        anchors.leftMargin: Look.space.md
        anchors.right: sw.visible ? sw.left : chev.left
        anchors.rightMargin: Look.space.sm
        anchors.verticalCenter: parent.verticalCenter

        Row {
            width: parent.width
            spacing: Look.space.xs

            Label {
                width: Math.min(implicitWidth, parent.width - (mark.visible ? mark.width + parent.spacing : 0))
                role: "bodyStrong"
                elide: Text.ElideRight
                text: root.room.area.name
            }
            Icon {
                id: mark
                visible: root.room.here
                anchors.verticalCenter: parent.verticalCenter
                name: "computer"
                size: Look.icon.sm
                color: Theme.primary
            }
        }
        Label {
            visible: text !== ""
            width: parent.width
            role: "caption"
            color: Theme.onSurfaceVariant
            elide: Text.ElideRight
            text: root.line
        }
    }
    Switch {
        id: sw
        visible: root.room.lights > 0
        anchors.right: chev.left
        anchors.rightMargin: Look.space.sm
        anchors.verticalCenter: parent.verticalCenter
        checked: root.room.lights_on > 0
        accessibleName: "Lights in " + root.room.area.name
        onToggled: Home.lights(root.room.area.id, root.room.lights_on === 0)
    }
    Icon {
        id: chev
        anchors.right: parent.right
        anchors.rightMargin: Look.space.md
        anchors.verticalCenter: parent.verticalCenter
        name: "chevron_right"
        size: Look.icon.md
        color: Theme.onSurfaceVariant
    }
}
