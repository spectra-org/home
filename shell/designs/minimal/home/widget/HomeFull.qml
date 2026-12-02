pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// The room in full: the room switch, the big temperature
// when a thermometer exists, a card per thermostat, the PC's power ([facts] power), the popout's card per
// light (controls also while off), then selects, scenes and switches.
// Grows with every device.
//   info: the room looked at (H.roomView); the room switch is the card's
Column {
    id: root

    required property var info

    readonly property var climates: H.ofKind(info, "climate")
    // Only the configured power fact ([facts] power), never a lamp's plug.
    readonly property var powers: H.ofKind(info, "power").filter(e => e.id === info?.facts?.power?.entity)
    readonly property var energy: H.ofKind(info, "energy")[0] ?? null
    readonly property var lights: H.ofKind(info, "light")

    spacing: Look.spacing

    HomeBigTemp {
        visible: (root.info?.facts?.temperature ?? null) !== null
        width: root.width
        info: root.info
        named: false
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
        model: root.powers
        HomePowerCard {
            required property var modelData
            width: root.width
            power: modelData
            energy: root.energy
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
