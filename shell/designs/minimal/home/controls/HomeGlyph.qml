import QtQuick
import "../../../../core"
import "../.."
import "../../blocks"
import ".."

// The round glyph before a device's name: on, a disc in the
// device's colour with the glyph in onPrimary; off, a quiet disc with the
// glyph outlined in onSurfaceVariant.
//   icon, on, tint (the disc's colour while on)
Rectangle {
    id: root

    property string icon: "lightbulb"
    property bool on: false
    property color tint: Theme.primary

    implicitWidth: HomeLook.glyph
    implicitHeight: HomeLook.glyph
    radius: Look.radiusFull
    color: on ? tint : HomeLook.card

    Icon {
        anchors.centerIn: parent
        name: root.icon
        size: Look.icon.md
        filled: root.on
        color: root.on ? HomeLook.onGlyph : Theme.onSurfaceVariant
    }
}
