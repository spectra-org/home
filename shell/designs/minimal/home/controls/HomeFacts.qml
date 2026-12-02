pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// The room's headline numbers: temperature, humidity, power, each
// only when HA has one, in one row. Empty: hidden.
//   facts: HomeInfo.facts
//   (read) empty
Row {
    id: root

    property var facts: ({})
    readonly property var list: {
        const out = [];
        const f = facts ?? {};
        if (f.temperature)
            out.push({
                icon: "thermostat",
                text: H.degrees(f.temperature.value, true),
                power: false
            });
        if (f.humidity)
            out.push({
                icon: "humidity_percentage",
                text: H.percent(f.humidity.value),
                power: false
            });
        if (f.power)
            out.push({
                icon: "bolt",
                text: H.power(f.power.value, f.power.unit),
                power: true
            });
        return out;
    }
    readonly property bool empty: list.length === 0

    spacing: Look.space.sm
    visible: !empty

    Repeater {
        model: root.list

        HomeFactChip {
            required property var modelData
            icon: modelData.icon
            text: modelData.text
            tint: modelData.power ? Theme.peach : Theme.onSurfaceVariant
        }
    }
}
