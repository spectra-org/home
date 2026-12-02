pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../../../../modules/home/home.js" as H
import "../../blocks"
import "../.."
import ".."

// HA1 (121): the computer's room on the account's page, picked from
// Home Assistant's areas and kept in the app; the config's `area` is only
// the default ("Use the default" goes back to it). While none is set a
// banner asks for it.
//   info: HomeInfo (the live one); open: the dropdown's list shows
Surface {
    id: root

    property var info: Home.info
    property alias open: pick.open

    readonly property var areas: info?.areas ?? []
    readonly property var area: info?.area ?? null
    readonly property bool chosen: info?.area_chosen === true
    readonly property string fallback: info?.area_default ?? ""
    readonly property var fallbackArea: areas.find(a => sameArea(a, fallback)) ?? null
    readonly property string fallbackName: fallbackArea?.name ?? fallback

    function sameArea(a: var, wanted: string): bool {
        const n = s => String(s ?? "").toLowerCase().replace(/[\s_-]/g, "");
        return wanted !== "" && (a.id === wanted || n(a.name) === n(wanted) || n(a.id) === n(wanted));
    }

    readonly property string source: area === null ? "" : chosen ? (fallback !== "" ? "Chosen here · the config's default: " + fallbackName : "Chosen here") : "The config's default"

    implicitHeight: col.implicitHeight + 2 * Look.padding
    radius: Look.radiusNormal
    level: "normal"

    Column {
        id: col
        x: Look.padding
        y: Look.padding
        width: root.width - 2 * Look.padding
        spacing: Look.space.md

        Rectangle {
            visible: root.area === null
            width: parent.width
            height: Math.max(Look.control.lg, ask.implicitHeight + 2 * Look.space.md)
            radius: Look.radiusSmall
            color: Theme.primaryContainer

            Icon {
                id: askIcon
                x: Look.space.md
                anchors.verticalCenter: parent.verticalCenter
                name: "help"
                size: Look.icon.md
                color: Theme.onPrimaryContainer
            }
            Label {
                id: ask
                anchors.left: askIcon.right
                anchors.leftMargin: Look.space.md
                anchors.right: parent.right
                anchors.rightMargin: Look.space.md
                anchors.verticalCenter: parent.verticalCenter
                role: "body"
                wrapMode: Text.WordWrap
                color: Theme.onPrimaryContainer
                text: root.fallback !== "" ? "The config's room \"" + root.fallback + "\" is not in Home Assistant. Which room is this computer in?" : "Which room is this computer in? The bar and the widget show that room."
            }
        }

        Row {
            spacing: Look.space.sm

            Icon {
                anchors.verticalCenter: parent.verticalCenter
                name: "computer"
                size: Look.icon.sm
                filled: true
                color: Theme.primary
            }
            Label {
                anchors.verticalCenter: parent.verticalCenter
                role: "title"
                text: "This computer"
            }
        }
        Label {
            width: parent.width
            role: "caption"
            wrapMode: Text.WordWrap
            color: Theme.onSurfaceVariant
            text: "The room this computer is in: its lights and sensors fill the bar, the popout and the widget."
        }

        Row {
            width: parent.width
            spacing: Look.space.lg

            HomeDropdown {
                id: pick
                width: Math.min(HomeLook.areaPicker, parent.width)
                level: "highest"
                icon: root.area !== null ? H.roomGlyph(root.area) : "help"
                text: root.area?.name ?? "Choose a room…"
                current: root.area?.id ?? ""
                options: root.areas.map(a => ({
                            value: a.id,
                            text: a.name,
                            icon: H.roomGlyph(a)
                        }))
                onPicked: id => Home.setArea(id)
            }
            Column {
                spacing: Look.space.sm
                width: parent.width - pick.width - parent.spacing

                Label {
                    width: parent.width
                    height: Look.control.sm
                    verticalAlignment: Text.AlignVCenter
                    role: "caption"
                    elide: Text.ElideRight
                    color: Theme.onSurfaceVariant
                    text: root.area === null ? root.areas.length + (root.areas.length === 1 ? " area" : " areas") + " in Home Assistant" : root.source
                }
                Button {
                    visible: root.chosen && root.fallback !== ""
                    kind: "tonal"
                    size: "sm"
                    icon: "undo"
                    text: "Use the default (" + root.fallbackName + ")"
                    onClicked: Home.setArea("")
                }
            }
        }
    }
}
