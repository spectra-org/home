pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../.."
import "../../blocks"
import ".."

// HA scenes as chips: a click turns the scene on.
//   scenes: [HomeEntity] of kind scene
Flow {
    id: root

    property var scenes: []

    spacing: Look.space.sm

    Repeater {
        model: root.scenes

        Chip {
            id: chip
            required property var modelData
            kind: "tonal"
            icon: "theaters"
            text: modelData.name

            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: Home.act("turn_on", chip.modelData.id)
            }
            Accessible.role: Accessible.Button
            Accessible.name: chip.text
        }
    }
}
