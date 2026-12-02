pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// Six colour swatches from the scheme palette and the palette
// button that opens the colour picker. The light's colour, when near a
// swatch, carries a ring.
//   current: the light's "#rrggbb" (or null)
//   picking: the picker is open (the palette button lit)
//   picked(hex), pickerToggled()
Item {
    id: root

    property var current: null
    property bool picking: false

    signal picked(string hex)
    signal pickerToggled

    implicitHeight: Look.control.sm

    Row {
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.sm

        Repeater {
            model: HomeLook.swatches

            Item {
                id: sw
                required property color modelData
                readonly property string hex: modelData.toString()
                readonly property bool chosen: H.near(sw.hex, root.current)

                width: HomeLook.swatch
                height: HomeLook.swatch

                Rectangle {
                    visible: sw.chosen
                    anchors.centerIn: parent
                    width: parent.width + 2 * (Look.stroke.ring + Look.stroke.ring)
                    height: width
                    radius: width / 2
                    color: "transparent"
                    border.width: Look.stroke.ring
                    border.color: Theme.onSurface
                }
                Rectangle {
                    anchors.fill: parent
                    radius: width / 2
                    color: sw.modelData
                }
                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.picked(sw.hex)
                }
                Accessible.role: Accessible.Button
                Accessible.name: "Colour " + sw.hex
            }
        }
    }

    IconButton {
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        size: "sm"
        kind: root.picking ? "tonal" : "plain"
        icon: "palette"
        accessibleName: "Pick a colour"
        onClicked: root.pickerToggled()
    }
}
