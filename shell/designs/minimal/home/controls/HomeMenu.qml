pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../.."
import "../../blocks"
import ".."

// A dropdown's list: inline under its pill in the popout, over the
// card in the widget (HomeMenuLayer). Rows as the tray menus,
// control.sm high, the chosen one in primary with a check. An option is a
// string, or (the room menu) {value, text, icon, mark, detail}: a lead
// glyph, a small mark after the name (the computer's room), a quiet detail
// at the end ("21.8° · 2 on"); those rows are control.md high.
//   options: [string | object], current: the chosen one's value
//   picked(option): its value
Surface {
    id: root

    property var options: []
    property string current: ""

    signal picked(string option)

    implicitHeight: col.implicitHeight + 2 * Look.space.xs
    radius: Look.radiusNormal
    level: "high"

    Column {
        id: col
        x: Look.space.xs
        y: Look.space.xs
        width: parent.width - 2 * Look.space.xs

        Repeater {
            model: root.options

            Item {
                id: row
                required property var modelData
                readonly property bool rich: typeof modelData === "object" && modelData !== null
                readonly property string value: rich ? (modelData.value ?? "") : String(modelData)
                readonly property string text: rich ? (modelData.text ?? value) : value
                readonly property bool chosen: value === root.current

                width: col.width
                height: rich ? Look.control.md : Look.control.sm

                Rectangle {
                    anchors.fill: parent
                    radius: Look.menuRowRadius
                    color: row.rich && row.chosen ? Theme.secondaryContainer : row.chosen ? Theme.primary : Theme.onSurface
                    opacity: row.rich && row.chosen ? 1 : hover.hovered ? Look.stateLayer.hover : 0
                }
                Icon {
                    id: lead
                    visible: row.rich && (row.modelData.icon ?? "") !== ""
                    x: Look.space.md
                    anchors.verticalCenter: parent.verticalCenter
                    name: row.rich ? (row.modelData.icon ?? "") : ""
                    size: Look.icon.md
                    filled: row.chosen
                    color: row.chosen ? Theme.primary : Theme.onSurfaceVariant
                }
                Row {
                    x: lead.visible ? lead.x + lead.width + Look.space.md : Look.space.md
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width - x - Look.space.md - (detail.visible ? detail.implicitWidth + Look.space.sm : 0) - (tick.visible ? tick.width + Look.space.sm : 0)
                    spacing: Look.space.xs

                    Label {
                        id: name
                        width: Math.min(implicitWidth, parent.width - (mark.visible ? mark.width + parent.spacing : 0))
                        anchors.verticalCenter: parent.verticalCenter
                        role: "body"
                        color: row.chosen && !row.rich ? Theme.primary : Theme.onSurface
                        elide: Text.ElideRight
                        text: row.text
                    }
                    Icon {
                        id: mark
                        visible: row.rich && (row.modelData.mark ?? "") !== ""
                        anchors.verticalCenter: parent.verticalCenter
                        name: row.rich ? (row.modelData.mark ?? "") : ""
                        size: Look.icon.sm
                        color: Theme.primary
                    }
                }
                Label {
                    id: detail
                    visible: row.rich && text !== ""
                    anchors.right: parent.right
                    anchors.rightMargin: Look.space.md
                    anchors.verticalCenter: parent.verticalCenter
                    role: "caption"
                    tabular: true
                    color: Theme.onSurfaceVariant
                    text: row.rich ? (row.modelData.detail ?? "") : ""
                }
                Icon {
                    id: tick
                    visible: row.chosen && !row.rich
                    anchors.right: parent.right
                    anchors.rightMargin: Look.space.md
                    anchors.verticalCenter: parent.verticalCenter
                    name: "check"
                    size: Look.icon.sm
                    color: Theme.primary
                }
                HoverHandler {
                    id: hover
                }
                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.picked(row.value)
                }
            }
        }
    }
}
