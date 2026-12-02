import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// A light as a chip on a room card: its glyph and name,
// tinted while on; a click toggles it.
//   entity: the light's HomeEntity
Rectangle {
    id: root

    required property var entity
    readonly property bool on: H.isOn(entity)

    implicitWidth: row.implicitWidth + 2 * Look.space.md
    implicitHeight: Look.control.sm
    radius: Look.radiusFull
    color: on ? Theme.secondaryContainer : Look.surfaceColor("highest")
    opacity: entity.available === false ? 0.5 : 1

    Rectangle {
        anchors.fill: parent
        radius: parent.radius
        color: Theme.onSurface
        opacity: hover.hovered ? Look.stateLayer.hover : 0
    }
    Row {
        id: row
        anchors.centerIn: parent
        spacing: Look.space.xs

        Icon {
            anchors.verticalCenter: parent.verticalCenter
            name: H.lightGlyph(root.entity)
            size: Look.icon.sm
            filled: root.on
            color: root.on ? HomeLook.lightColor(root.entity, H.lightRole(root.entity)) : Theme.onSurfaceVariant
        }
        Label {
            anchors.verticalCenter: parent.verticalCenter
            role: "label"
            color: root.on ? Theme.onSecondaryContainer : Theme.onSurfaceVariant
            text: root.entity.name
        }
    }
    HoverHandler {
        id: hover
    }
    MouseArea {
        anchors.fill: parent
        enabled: root.entity.available !== false
        cursorShape: Qt.PointingHandCursor
        onClicked: Home.act("toggle", root.entity.id)
    }
    Accessible.role: Accessible.CheckBox
    Accessible.name: root.entity.name
    Accessible.checked: root.on
}
