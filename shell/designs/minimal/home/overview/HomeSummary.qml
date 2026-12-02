pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// The overview's summary strip: a tile per thing HA has, none
// made up: people (with `person.*`), the lights on in the house, the
// power now (only `[facts] house_power` and the PC's `[facts] power`).
// Tiles share the width; narrow (the drawer) two per row.
//   info: HomeInfo
Flow {
    id: root

    required property var info
    property int perRow: 4

    readonly property var house: info?.house ?? ({})
    readonly property var tiles: {
        const out = [];
        const people = house.people ?? [];
        if (people.length > 0)
            out.push({
                icon: "group",
                role: "",
                value: people.filter(p => p.home).length + " home",
                sub: H.peopleLine(people)
            });
        if ((house.lights ?? 0) > 0)
            out.push({
                icon: "emoji_objects",
                role: house.lights_on > 0 ? "yellow" : "",
                value: house.lights_on + " of " + house.lights + " on",
                sub: house.lights_on > 0 ? "in " + house.rooms_lit + (house.rooms_lit === 1 ? " room" : " rooms") : "all lights off"
            });
        const pc = info?.facts?.power ?? null;
        if (house.power || pc) {
            const main = house.power ?? pc;
            const sub = house.power ? "house now" + (pc ? " · PC " + H.power(pc.value, pc.unit) : "") : "PC now";
            out.push({
                icon: "bolt",
                role: "peach",
                value: H.power(main.value, main.unit),
                sub: sub
            });
        }
        return out;
    }
    readonly property int cols: Math.max(1, Math.min(perRow, tiles.length))
    readonly property real tileW: (width - (cols - 1) * spacing) / cols

    spacing: Look.space.md
    visible: tiles.length > 0

    Repeater {
        model: root.tiles

        Rectangle {
            id: tile
            required property var modelData
            width: root.tileW
            height: Look.control.lg + 2 * Look.space.sm
            radius: Look.radiusNormal
            color: Look.surfaceColor("high")

            Icon {
                id: icon
                x: Look.space.md
                anchors.verticalCenter: parent.verticalCenter
                name: tile.modelData.icon
                size: Look.icon.lg
                filled: true
                color: tile.modelData.role !== "" ? HomeLook.role(tile.modelData.role) : Theme.onSurfaceVariant
            }
            Column {
                anchors.left: icon.right
                anchors.leftMargin: Look.space.md
                anchors.right: parent.right
                anchors.rightMargin: Look.space.md
                anchors.verticalCenter: parent.verticalCenter

                Label {
                    width: parent.width
                    role: "title"
                    tabular: true
                    elide: Text.ElideRight
                    text: tile.modelData.value
                }
                Label {
                    width: parent.width
                    role: "caption"
                    color: Theme.onSurfaceVariant
                    elide: Text.ElideRight
                    text: tile.modelData.sub
                }
            }
        }
    }
}
