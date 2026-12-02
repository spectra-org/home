pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// The room as a compact card's body (the room switch above it
// is the card's, HomeWidgetContent): the facts row, a stepper line per thermostat, the popout's card per light (its controls also
// while off), then the selects (under the lights they
// belong to), scenes and switches.
//   info: the room looked at (H.roomView); the room switch is the card's
Column {
    id: root

    required property var info

    readonly property var climates: H.ofKind(info, "climate")
    readonly property var lights: H.ofKind(info, "light")

    spacing: Look.spacing

    HomeFacts {
        width: root.width
        facts: root.info?.facts ?? ({})
    }

    Repeater {
        model: root.climates
        HomeClimateLine {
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
            steady: true
        }
    }

    HomeRoomTail {
        width: root.width
        info: root.info
    }
}
