import QtQuick
import "../../../../core"
import "../.."
import "../../blocks"
import ".."

// A light's colour temperature: thermostat, a warm-to-cool track over
// the light's range (2000-6500 K when HA gives none); releasing applies.
//   entity: the light HomeEntity (kelvin, kelvin_min, kelvin_max)
//   picked(kelvin)
Item {
    id: root

    required property var entity
    readonly property real lo: entity.kelvin_min ?? 2000
    readonly property real hi: Math.max(lo + 1, entity.kelvin_max ?? 6500)
    readonly property real now: Math.max(0, Math.min(1, ((entity.kelvin ?? (lo + hi) / 2) - lo) / (hi - lo)))
    // While dragging: the track's own value (-1: follow the light).
    property real dragged: -1

    signal picked(int kelvin)

    implicitHeight: Look.icon.md

    Icon {
        id: lead
        anchors.verticalCenter: parent.verticalCenter
        name: "thermostat"
        size: Look.icon.sm
        color: Theme.onSurfaceVariant
    }
    HomeHueTrack {
        anchors.left: lead.right
        anchors.leftMargin: Look.space.sm
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        stops: [Theme.peach, Theme.yellow, Theme.sky]
        value: root.dragged >= 0 ? root.dragged : root.now
        onMoved: v => root.dragged = v
        onReleased: {
            const v = root.dragged >= 0 ? root.dragged : root.now;
            root.dragged = -1;
            root.picked(Math.round(root.lo + v * (root.hi - root.lo)));
        }
        Accessible.name: "Colour temperature"
    }
}
