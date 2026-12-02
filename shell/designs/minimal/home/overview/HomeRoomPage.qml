pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// A room in the overview, wide: the popout's
// controls in columns: climate and switches | lights and selects | scenes
// and sensors; a column with nothing is left out, the others share the
// width. The narrow places use HomeRoomSections instead.
//   info: a room view of HomeInfo (H.roomView)
Item {
    id: root

    required property var info

    readonly property var climates: H.ofKind(info, "climate")
    readonly property var lights: H.ofKind(info, "light")
    readonly property var selects: H.ofKind(info, "select")
    readonly property var scenes: H.ofKind(info, "scene")
    readonly property var toggles: H.toggles(info)
    readonly property var sensors: H.sensors(info)

    readonly property bool hasA: climates.length + toggles.length > 0
    readonly property bool hasB: lights.length + selects.length > 0
    readonly property bool hasC: scenes.length + sensors.length > 0
    readonly property int cols: Math.max(1, (hasA ? 1 : 0) + (hasB ? 1 : 0) + (hasC ? 1 : 0))
    readonly property real colW: (width - (cols - 1) * Look.space.xl) / cols

    implicitHeight: Math.max(a.implicitHeight, b.implicitHeight, c.implicitHeight)

    Row {
        spacing: Look.space.xl

        Column {
            id: a
            visible: root.hasA
            width: root.colW
            spacing: Look.spacing

            Label {
                visible: root.climates.length > 0
                role: "label"
                color: Theme.onSurfaceVariant
                text: "Climate"
            }
            Repeater {
                model: root.climates
                HomeClimateCard {
                    required property var modelData
                    width: a.width
                    entity: modelData
                }
            }
            Label {
                visible: root.toggles.length > 0
                role: "label"
                color: Theme.onSurfaceVariant
                text: "Switches"
            }
            Repeater {
                model: root.toggles
                HomeToggleRow {
                    required property var modelData
                    width: a.width
                    entity: modelData
                }
            }
        }

        Column {
            id: b
            visible: root.hasB
            width: root.colW
            spacing: Look.spacing

            Label {
                visible: root.lights.length > 0
                role: "label"
                color: Theme.onSurfaceVariant
                text: "Lights · " + H.lightsOn(root.info)
            }
            Repeater {
                model: root.lights
                HomeLightCard {
                    required property var modelData
                    width: b.width
                    entity: modelData
                }
            }
            Repeater {
                model: root.selects
                HomeSelect {
                    required property var modelData
                    width: b.width
                    entity: modelData
                }
            }
        }

        Column {
            id: c
            visible: root.hasC
            width: root.colW
            spacing: Look.spacing

            Label {
                visible: root.scenes.length > 0
                role: "label"
                color: Theme.onSurfaceVariant
                text: "Scenes"
            }
            HomeScenes {
                visible: root.scenes.length > 0
                width: c.width
                scenes: root.scenes
            }
            Label {
                visible: root.sensors.length > 0
                role: "label"
                color: Theme.onSurfaceVariant
                text: "Sensors"
            }
            Repeater {
                model: root.sensors
                HomeSensorRow {
                    required property var modelData
                    width: c.width
                    entity: modelData
                }
            }
        }
    }
}
