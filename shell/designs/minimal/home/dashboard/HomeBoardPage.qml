pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/home/boards.js" as B
import "../../../../modules/home/cards.js" as C
import "../.."
import "../../blocks"
import ".."

// One view of an HA dashboard in the overview window.
// Columns as HA has them: as many as fit at
// HomeLook.boardColumnMin, at most the view's max_columns (4) and as many
// as its blocks need, each at most HomeLook.boardColumnMax, the grid
// centred; one block uses the width up to that. Masonry: each block into
// the shortest column, like HA; sections: a grid, a block as wide as its
// `span`.
//   board: the HomeDashboard; view: the view's index
Item {
    id: root

    required property var board
    property int view: 0

    readonly property var current: (board?.views ?? [])[Math.min(view, (board?.views ?? []).length - 1)] ?? null
    readonly property var sections: current?.sections ?? []
    readonly property real gap: Look.space.md
    readonly property bool masonry: current?.layout !== "sections"
    readonly property var layout: C.grid(width, gap, HomeLook.boardColumnMin, HomeLook.boardColumnMax, masonry ? 4 : (current?.max_columns ?? 4), masonry ? sections.map(() => 1) : sections.map(s => s.span ?? 1))
    readonly property int cols: layout.cols
    readonly property real colW: layout.colW
    readonly property real inset: Math.max(0, Math.floor((width - layout.width) / 2))

    implicitHeight: masonry ? flowCols.implicitHeight : grid.implicitHeight

    // Masonry: columns of blocks.
    Row {
        id: flowCols
        x: root.inset
        visible: root.masonry
        spacing: root.gap

        Repeater {
            model: root.masonry ? B.columns(root.sections, root.cols) : []

            Column {
                id: column
                required property var modelData
                width: root.colW
                spacing: Look.space.xl

                Repeater {
                    model: column.modelData
                    HomeBoardBlock {
                        required property int modelData
                        width: column.width
                        section: root.sections[modelData]
                        board: root.board
                        grid: false
                        link: root.current?.link ?? root.board?.link ?? ""
                    }
                }
            }
        }
    }

    // Sections: a grid by span.
    Flow {
        id: grid
        x: root.inset
        visible: !root.masonry
        width: root.layout.width
        spacing: root.gap

        Repeater {
            model: root.masonry ? [] : root.sections
            HomeBoardBlock {
                required property var modelData
                readonly property int span: Math.min(root.cols, Math.max(1, modelData.span ?? 1))
                width: span * root.colW + (span - 1) * root.gap
                section: modelData
                board: root.board
                grid: true
                link: root.current?.link ?? root.board?.link ?? ""
            }
        }
    }
}
