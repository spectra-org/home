import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// A switch, fan or cover: glyph, name over its state and its plug's
// watts ("On · 8 W"), a switch that toggles it.
//   entity: the HomeEntity
Item {
    id: root

    required property var entity
    readonly property string kind: entity.kind
    readonly property bool on: entity.available !== false && ["on", "open", "opening", "playing"].includes(entity.state)
    readonly property string glyph: kind === "fan" ? "mode_fan" : kind === "cover" ? "blinds" : "power"
    readonly property string word: entity.available === false ? "Unavailable" : entity.state.charAt(0).toUpperCase() + entity.state.slice(1)

    implicitHeight: HomeLook.glyph

    HomeGlyph {
        id: g
        anchors.verticalCenter: parent.verticalCenter
        icon: root.glyph
        on: root.on
        tint: Theme.primary
    }
    Column {
        anchors.left: g.right
        anchors.leftMargin: Look.space.md
        anchors.right: sw.left
        anchors.rightMargin: Look.space.sm
        anchors.verticalCenter: parent.verticalCenter

        Label {
            width: parent.width
            role: "bodyStrong"
            elide: Text.ElideRight
            text: root.entity.name
        }
        Label {
            width: parent.width
            role: "caption"
            color: Theme.onSurfaceVariant
            elide: Text.ElideRight
            text: H.withPower(root.word, root.entity)
        }
    }
    Switch {
        id: sw
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        checked: root.on
        enabled: root.entity.available !== false
        accessibleName: root.entity.name
        onToggled: Home.act("toggle", root.entity.id)
    }
}
