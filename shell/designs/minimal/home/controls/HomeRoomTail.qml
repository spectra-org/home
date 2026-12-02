pragma ComponentBehavior: Bound

import QtQuick
import "../../../../modules/home/home.js" as H
import "../.."
import ".."

// The end of a room's controls (the widget's bodies, the overview's room):
// its selects, scenes and switches; hidden while it has none. Set the width.
//   info: the room looked at (H.roomView)
Column {
    id: root

    required property var info

    readonly property var selects: H.ofKind(info, "select")
    readonly property var scenes: H.ofKind(info, "scene")
    readonly property var toggles: H.toggles(info)

    visible: selects.length + scenes.length + toggles.length > 0
    spacing: Look.spacing

    Repeater {
        model: root.selects
        HomeSelect {
            required property var modelData
            width: root.width
            entity: modelData
        }
    }

    HomeScenes {
        visible: root.scenes.length > 0
        width: root.width
        scenes: root.scenes
    }

    Repeater {
        model: root.toggles
        HomeToggleRow {
            required property var modelData
            width: root.width
            entity: modelData
        }
    }
}
