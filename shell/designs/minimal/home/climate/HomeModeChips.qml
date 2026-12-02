pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// A climate's HVAC modes as chips: the current one in primary; a
// click sets that mode.
//   entity: the climate HomeEntity (options: its modes; state: the mode)
Flow {
    id: root

    required property var entity

    spacing: Look.space.sm

    Repeater {
        model: root.entity.options ?? []

        Chip {
            id: chip
            required property string modelData
            kind: modelData === root.entity.state ? "accent" : "tonal"
            icon: H.hvacGlyph(modelData)
            text: H.hvacWord(modelData)

            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: Home.act("hvac", root.entity.id, chip.modelData)
            }
            Accessible.role: Accessible.Button
            Accessible.name: chip.text
        }
    }
}
