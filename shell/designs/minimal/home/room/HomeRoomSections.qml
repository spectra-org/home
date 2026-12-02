pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// A room's sections in one column: the facts row, a card per
// thermostat, a card per light, the selects as dropdowns, the scenes
// as chips, a row per switch, fan and cover. A section shows only when HA
// has something of its kind in the room. The popout's body, the drawer's
// room page and the narrow overview's.
//   info:   HomeInfo or a room view of it (H.roomView)
//   steady: light cards keep their controls while off (the widget)
Column {
    id: root

    required property var info
    property bool steady: false
    property bool facts: true

    readonly property var climates: H.ofKind(info, "climate")
    readonly property var lights: H.ofKind(info, "light")

    spacing: Look.spacing

    HomeFacts {
        visible: root.facts && !empty
        width: root.width
        facts: root.info?.facts ?? ({})
    }

    Repeater {
        model: root.climates
        HomeClimateCard {
            required property var modelData
            width: root.width
            entity: modelData
        }
    }

    Repeater {
        model: root.lights
        HomeLightCard {
            required property var modelData
            width: root.width
            entity: modelData
            steady: root.steady
        }
    }

    HomeRoomTail {
        width: root.width
        info: root.info
    }
}
