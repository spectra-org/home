import QtQuick
import "../../../../core"
import "../.."
import "../../blocks"
import ".."

// A headline number of the room: a pill with a glyph and the value
// ("21.4°", "48 %", "182 W").
//   icon, text, tint (the glyph's colour; default onSurfaceVariant)
Rectangle {
    id: root

    property string icon: ""
    property string text: ""
    property color tint: Theme.onSurfaceVariant

    implicitWidth: row.implicitWidth + 2 * Look.space.md
    implicitHeight: Look.control.sm
    radius: Look.radiusFull
    color: HomeLook.card

    Row {
        id: row
        anchors.centerIn: parent
        spacing: Look.space.xs

        Icon {
            anchors.verticalCenter: parent.verticalCenter
            name: root.icon
            size: Look.icon.sm
            filled: true
            color: root.tint
        }
        Label {
            anchors.verticalCenter: parent.verticalCenter
            role: "label"
            tabular: true
            text: root.text
        }
    }
}
