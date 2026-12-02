pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// A room on the overview's grid: its glyph and name
// (the computer's room marked), the lights on with a switch for all of
// them, the facts, the thermostat line, the other key states (switches,
// fans, covers; at most three), a chip per light. A room of sensors only
// says so and has no switch. A click on the card (not a control) opens
// the room.
//   room: a HomeRoom
Rectangle {
    id: root

    required property var room
    readonly property var lights: (room.entities ?? []).filter(e => e.kind === "light")
    readonly property var climates: (room.entities ?? []).filter(e => e.kind === "climate")
    readonly property var others: (room.entities ?? []).filter(e => ["switch", "fan", "cover"].includes(e.kind)).slice(0, 3)
    readonly property bool controls: H.hasControls(room)

    implicitHeight: col.implicitHeight + 2 * Look.padding
    radius: Look.radiusNormal
    color: Look.surfaceColor("high")

    Rectangle {
        anchors.fill: parent
        radius: parent.radius
        color: Theme.onSurface
        opacity: hover.hovered ? Look.stateLayer.hover / 2 : 0
    }
    HoverHandler {
        id: hover
    }
    // Under the controls: a click on the card opens the room.
    MouseArea {
        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        onClicked: Home.showRoom(root.room.area.id)
    }

    Column {
        id: col
        x: Look.padding
        y: Look.padding
        width: root.width - 2 * Look.padding
        spacing: Look.space.md

        Item {
            width: col.width
            height: Look.control.sm

            HomeGlyph {
                id: glyph
                anchors.verticalCenter: parent.verticalCenter
                icon: H.roomGlyph(root.room.area)
                on: root.room.lights_on > 0
                tint: Theme.primary
            }
            Column {
                anchors.left: glyph.right
                anchors.leftMargin: Look.space.md
                anchors.right: sw.left
                anchors.rightMargin: Look.space.sm
                anchors.verticalCenter: parent.verticalCenter

                Row {
                    width: parent.width
                    spacing: Look.space.xs

                    Label {
                        width: Math.min(implicitWidth, parent.width - (mark.visible ? mark.width + parent.spacing : 0))
                        role: "title"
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
                    width: parent.width
                    role: "caption"
                    color: Theme.onSurfaceVariant
                    elide: Text.ElideRight
                    text: root.controls ? (H.lightsLine(root.room) || " ") : "No controls"
                }
            }
            Switch {
                id: sw
                visible: root.lights.length > 0
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                checked: root.room.lights_on > 0
                accessibleName: "Lights in " + root.room.area.name
                onToggled: Home.lights(root.room.area.id, root.room.lights_on === 0)
            }
        }

        HomeFacts {
            visible: !empty
            facts: root.room.facts ?? ({})
        }

        Repeater {
            model: root.climates
            HomeClimateLine {
                required property var modelData
                width: col.width
                entity: modelData
            }
        }

        Repeater {
            model: root.others
            HomeToggleRow {
                required property var modelData
                width: col.width
                entity: modelData
            }
        }

        Flow {
            visible: root.lights.length > 0
            width: col.width
            spacing: Look.space.sm

            Repeater {
                model: root.lights
                HomeLightChip {
                    required property var modelData
                    entity: modelData
                }
            }
        }
    }
}
