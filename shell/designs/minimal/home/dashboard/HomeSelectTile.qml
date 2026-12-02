import QtQuick
import "../../../../core"
import "../../../../modules/home/boards.js" as B
import "../.."
import "../../blocks"
import ".."

// A select as a row (`custom:mushroom-select-card`):
// glyph, its name, the dropdown of its options at the end (one
// row; under the name when the card is narrow).
//   card: the HomeCard; entity: its HomeEntity (null: HA has none)
Rectangle {
    id: root

    required property var card
    property var entity: null

    readonly property bool usable: entity !== null && entity.available !== false
    readonly property bool row: width >= 2 * HomeLook.boardColumnMin * 0.7
    readonly property real dropW: row ? Math.min(width * 0.5, 2 * HomeLook.boardColumnMin * 0.6) : width - 2 * Look.space.md

    // The row's height (an open list grows the card below it).
    readonly property real line: Math.max(HomeLook.glyph, drop.pillHeight)

    implicitHeight: (row ? line + (usable ? drop.implicitHeight - drop.pillHeight : 0) : HomeLook.glyph + (usable ? Look.space.sm + drop.implicitHeight : 0)) + 2 * Look.space.sm
    radius: Look.radiusNormal
    color: HomeLook.card
    opacity: usable ? 1 : 0.6

    HomeGlyph {
        id: g
        x: Look.space.md
        y: Look.space.sm + (root.row ? (root.line - height) / 2 : 0)
        icon: B.glyph(root.card.icon, "list")
        on: false
    }
    Column {
        anchors.left: g.right
        anchors.leftMargin: Look.space.md
        anchors.right: root.row ? drop.left : parent.right
        anchors.rightMargin: Look.space.md
        anchors.verticalCenter: g.verticalCenter

        Label {
            width: parent.width
            role: "bodyStrong"
            elide: Text.ElideRight
            text: root.card.name ?? root.entity?.name ?? root.card.entity ?? ""
        }
        Label {
            visible: !root.usable
            width: parent.width
            role: "caption"
            color: Theme.onSurfaceVariant
            elide: Text.ElideRight
            text: root.entity === null ? "Not in Home Assistant" : B.tileState(root.entity)
        }
    }
    HomeSelect {
        id: drop
        visible: root.usable
        x: root.row ? root.width - width - Look.space.sm : Look.space.md
        y: root.row ? Look.space.sm + (root.line - pillHeight) / 2 : g.y + g.height + Look.space.sm
        width: root.dropW
        entity: root.entity ?? ({
                options: [],
                state: ""
            })
        label: false
        level: "highest"
        icon: B.glyph(root.card.icon, "queue_music")
    }
}
