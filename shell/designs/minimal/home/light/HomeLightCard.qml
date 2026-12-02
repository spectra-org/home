import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// A light: its glyph in the light's colour, the name
// over "Effect · 70 %" / "Warm · 45 %" / "Off", a switch. Then what the
// light can do: the brightness slider (dimmable), six palette swatches and
// the colour picker (colorable), the colour temperature track
// (temperable), the effect dropdown (effects). The popout shows them while
// the light is on (an off light is one line on a hairline outline); the
// widget (`steady`) always, so it keeps its height when a light goes on or
// off; a control used on an off light turns it on.
//   entity: the HomeEntity
//   steady: the controls also while off
//   sub: the sub-line (default from the entity)
//   collapsible: one line with a chevron; the controls only while
//                `expanded` (the Lights page); a click
//                on the name or the chevron emits expandToggled()
//   fill: the card's colour while on (default HomeLook.card)
Rectangle {
    id: root

    required property var entity
    property bool steady: false
    property string sub: H.withPower(H.lightSub(entity), entity)
    property bool picking: false
    property bool collapsible: false
    property bool expanded: false
    property color fill: HomeLook.card

    signal expandToggled

    readonly property bool on: H.isOn(entity)
    readonly property color tint: HomeLook.lightColor(entity, H.lightRole(entity))
    readonly property bool controls: entity.available !== false && (on || steady) && (!collapsible || expanded)

    implicitHeight: col.implicitHeight + 2 * HomeLook.cardPadY
    radius: HomeLook.cardRadius
    color: on ? fill : "transparent"
    border.width: on ? 0 : Look.stroke.hairline
    border.color: fill

    Column {
        id: col
        x: HomeLook.cardPadX
        y: HomeLook.cardPadY
        width: parent.width - 2 * HomeLook.cardPadX
        spacing: HomeLook.cardGap

        Item {
            width: parent.width
            height: HomeLook.glyph

            HomeGlyph {
                id: glyph
                anchors.verticalCenter: parent.verticalCenter
                icon: H.lightGlyph(root.entity)
                on: root.on
                tint: root.tint
            }
            MouseArea {
                enabled: root.collapsible
                anchors.left: parent.left
                anchors.right: sw.left
                height: parent.height
                cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                onClicked: root.expandToggled()
            }
            Column {
                anchors.left: glyph.right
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
                    text: root.sub
                }
            }
            Switch {
                id: sw
                anchors.right: chev.left
                anchors.rightMargin: chev.visible ? Look.space.xs : 0
                anchors.verticalCenter: parent.verticalCenter
                checked: root.on
                enabled: root.entity.available !== false
                accessibleName: root.entity.name
                onToggled: Home.act("toggle", root.entity.id)
            }
            IconButton {
                id: chev
                visible: root.collapsible
                width: visible ? implicitWidth : 0
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                size: "sm"
                kind: "plain"
                icon: root.expanded ? "expand_less" : "expand_more"
                accessibleName: root.expanded ? "Less" : "More"
                onClicked: root.expandToggled()
            }
        }

        HomeBrightness {
            visible: root.controls && root.entity.dimmable
            width: parent.width
            value: root.on ? (root.entity.brightness ?? 0) : 0
            tint: root.tint
            onChanged: p => Home.act("brightness", root.entity.id, p)
        }

        HomeSwatches {
            visible: root.controls && root.entity.colorable
            width: parent.width
            current: root.entity.color
            picking: root.picking
            onPicked: hex => Home.act("color", root.entity.id, hex)
            onPickerToggled: root.picking = !root.picking
        }

        HomeColorPicker {
            visible: root.controls && root.entity.colorable && root.picking
            width: parent.width
            current: root.entity.color
            onPicked: hex => Home.act("color", root.entity.id, hex)
        }

        HomeKelvin {
            visible: root.controls && (root.entity.temperable ?? false)
            width: parent.width
            entity: root.entity
            onPicked: k => Home.act("kelvin", root.entity.id, k)
        }

        HomeDropdown {
            visible: root.controls && (root.entity.effects ?? []).length > 0
            width: parent.width
            icon: "auto_awesome"
            text: "Effect: " + (root.entity.effect ?? "None")
            options: root.entity.effects ?? []
            current: root.entity.effect ?? ""
            onPicked: option => Home.act("effect", root.entity.id, option)
        }
    }
}
