pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../../../../modules/home/home.js" as H
import "../../../../modules/home/boards.js" as B
import "../.."
import "../../blocks"
import ".."

// The generated Lights page: every room with a
// light, the computer's first, a block per room in columns: the room's
// glyph, name, "2 of 3 on" and a switch for all its lights, then a light
// card per light (collapsed: one line; the chevron or the name opens
// its controls, one light at a time), then the room's selects (LumeHub's
// scenes). Built from the rooms the service sends, not from HA's strategy.
//   info: HomeInfo
Item {
    id: root

    required property var info
    property string open: ""

    readonly property var blocks: B.lightRooms(info)
    readonly property real gap: Look.space.md
    readonly property int cols: Math.max(1, Math.floor((width + gap) / (HomeLook.boardColumnMin + gap)))
    readonly property real colW: (width - (cols - 1) * gap) / cols
    // Into the shortest column by lights.
    readonly property var columns: {
        const out = [];
        const h = [];
        for (let i = 0; i < cols; i++) {
            out.push([]);
            h.push(0);
        }
        blocks.forEach((b, i) => {
            let k = 0;
            for (let j = 1; j < cols; j++) {
                if (h[j] < h[k])
                    k = j;
            }
            out[k].push(i);
            h[k] += 2 + b.lights.length + b.selects.length;
        });
        return out;
    }

    implicitHeight: row.implicitHeight

    Row {
        id: row
        spacing: root.gap

        Repeater {
            model: root.columns

            Column {
                id: column
                required property var modelData
                width: root.colW
                spacing: root.gap

                Repeater {
                    model: column.modelData

                    Rectangle {
                        id: block
                        required property int modelData
                        readonly property var b: root.blocks[modelData]

                        width: column.width
                        implicitHeight: col.implicitHeight + 2 * Look.padding
                        radius: Look.radiusNormal
                        color: Look.surfaceColor("high")

                        Column {
                            id: col
                            x: Look.padding
                            y: Look.padding
                            width: block.width - 2 * Look.padding
                            spacing: Look.space.sm

                            Item {
                                width: col.width
                                height: Look.control.sm

                                HomeGlyph {
                                    id: glyph
                                    anchors.verticalCenter: parent.verticalCenter
                                    icon: H.roomGlyph(block.b.room.area)
                                    on: false
                                }
                                Column {
                                    anchors.left: glyph.right
                                    anchors.leftMargin: Look.space.md
                                    anchors.right: sw.left
                                    anchors.rightMargin: Look.space.sm
                                    anchors.verticalCenter: parent.verticalCenter

                                    Row {
                                        width: parent.width
                                        spacing: Look.space.xs

                                        Label {
                                            width: Math.min(implicitWidth, parent.width - (mark.visible ? mark.width + parent.spacing : 0))
                                            role: "title"
                                            elide: Text.ElideRight
                                            text: block.b.room.area.name
                                        }
                                        Icon {
                                            id: mark
                                            visible: block.b.room.here
                                            anchors.verticalCenter: parent.verticalCenter
                                            name: "computer"
                                            size: Look.icon.sm
                                            color: Theme.primary
                                        }
                                    }
                                    Label {
                                        width: parent.width
                                        role: "caption"
                                        color: Theme.onSurfaceVariant
                                        text: block.b.room.lights_on > 0 ? block.b.room.lights_on + " of " + block.b.room.lights + " on" : "All off"
                                    }
                                }
                                Switch {
                                    id: sw
                                    anchors.right: parent.right
                                    anchors.verticalCenter: parent.verticalCenter
                                    checked: block.b.room.lights_on > 0
                                    accessibleName: "Lights in " + block.b.room.area.name
                                    onToggled: Home.lights(block.b.room.area.id, block.b.room.lights_on === 0)
                                }
                            }

                            Repeater {
                                model: block.b.lights
                                HomeLightCard {
                                    required property var modelData
                                    width: col.width
                                    entity: modelData
                                    fill: Look.surfaceColor("highest")
                                    collapsible: true
                                    expanded: root.open === modelData.id
                                    onExpandToggled: root.open = root.open === modelData.id ? "" : modelData.id
                                }
                            }
                            Repeater {
                                model: block.b.selects
                                HomeSelect {
                                    required property var modelData
                                    width: col.width
                                    entity: modelData
                                    level: "highest"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
