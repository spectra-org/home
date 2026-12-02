pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/home/boards.js" as B
import "../../../../modules/home/cards.js" as C
import "../.."
import "../../blocks"
import ".."

// One block of a dashboard: its heading, then its
// cards in HA's 12-unit grid: a sections view's cards as wide as
// their grid_options, else tiles, template cards and placeholders two to a
// row, the rest (tiles with a feature, light and thermostat cards, media
// cards and mini player rows, selects, headings) the whole width.
//   section: a HomeBoardSection; board: its HomeDashboard; grid: a
//   sections view's block (grid_options count); link: the
//   view in HA (placeholders open it)
Column {
    id: root

    required property var section
    required property var board
    property string link: ""
    property bool grid: false

    spacing: Look.space.sm

    Row {
        visible: (root.section.title ?? "") !== ""
        height: Look.control.sm
        leftPadding: Look.space.xs
        spacing: Look.space.sm

        Icon {
            visible: (root.section.icon ?? "") !== ""
            anchors.verticalCenter: parent.verticalCenter
            name: B.glyph(root.section.icon, "")
            size: Look.icon.md
            color: Theme.onSurfaceVariant
        }
        Label {
            anchors.verticalCenter: parent.verticalCenter
            role: "title"
            text: root.section.title ?? ""
        }
    }

    Flow {
        width: root.width
        spacing: Look.space.sm

        Repeater {
            model: root.section.cards ?? []

            Loader {
                id: slot
                required property var modelData
                readonly property var entity: B.entityOf(root.board, modelData.entity ?? "")
                readonly property int units: C.units(modelData, root.grid)

                width: C.unitWidth(units, root.width, Look.space.sm, HomeLook.cardLeast)
                sourceComponent: {
                    switch (modelData.kind) {
                    case "tile":
                    case "template":
                        return tile;
                    case "media":
                        return modelData.wide ? mediaCard : mediaRow;
                    case "select":
                        return select;
                    case "light":
                        return slot.entity ? light : tile;
                    case "thermostat":
                        return slot.entity ? thermostat : tile;
                    case "heading":
                        return heading;
                    default:
                        return placeholder;
                    }
                }

                Component {
                    id: tile
                    HomeTile {
                        width: slot.width
                        card: slot.modelData
                        entity: slot.entity
                    }
                }
                Component {
                    id: mediaRow
                    HomeMediaRow {
                        width: slot.width
                        card: slot.modelData
                        entity: slot.entity
                    }
                }
                Component {
                    id: mediaCard
                    HomeMediaCard {
                        width: slot.width
                        card: slot.modelData
                        entity: slot.entity
                    }
                }
                Component {
                    id: select
                    HomeSelectTile {
                        width: slot.width
                        card: slot.modelData
                        entity: slot.entity
                    }
                }
                Component {
                    id: light
                    HomeLightCard {
                        width: slot.width
                        entity: slot.entity
                        fill: Look.surfaceColor("high")
                    }
                }
                Component {
                    id: thermostat
                    HomeClimateCard {
                        width: slot.width
                        entity: slot.entity
                    }
                }
                Component {
                    id: heading
                    Label {
                        width: slot.width
                        topPadding: Look.space.xs
                        leftPadding: Look.space.xs
                        role: "label"
                        color: Theme.onSurfaceVariant
                        text: slot.modelData.text ?? ""
                    }
                }
                Component {
                    id: placeholder
                    HomePlaceholder {
                        width: slot.width
                        card: slot.modelData
                        link: root.link
                    }
                }
            }
        }
    }
}
