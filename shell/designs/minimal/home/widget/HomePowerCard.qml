import QtQuick
import "../../../../core"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// Power now: the bolt in peach, the watts, the sensor's name
// with "now" and, when HA has an energy sensor, the kWh after it.
//   power: the power HomeEntity; energy: an energy HomeEntity or null
Rectangle {
    id: root

    required property var power
    property var energy: null

    implicitHeight: col.implicitHeight + 2 * HomeLook.cardPadY + Look.space.xs
    radius: HomeLook.cardRadius
    color: HomeLook.card

    Icon {
        id: glyph
        x: HomeLook.cardPadX
        anchors.verticalCenter: parent.verticalCenter
        name: "bolt"
        size: Look.icon.md
        filled: true
        color: Theme.peach
    }
    Column {
        id: col
        anchors.left: glyph.right
        anchors.leftMargin: Look.space.md
        anchors.right: parent.right
        anchors.rightMargin: HomeLook.cardPadX
        anchors.verticalCenter: parent.verticalCenter

        Label {
            role: "title"
            tabular: true
            text: H.power(root.power.value, root.power.unit)
        }
        Label {
            width: parent.width
            role: "caption"
            color: Theme.onSurfaceVariant
            elide: Text.ElideRight
            text: root.power.name + " now" + (root.energy !== null && root.energy.value !== null ? " · " + H.power(root.energy.value, root.energy.unit) + " today" : "")
        }
    }
}
