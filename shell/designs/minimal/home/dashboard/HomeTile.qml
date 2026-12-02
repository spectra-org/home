import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../../../../modules/home/home.js" as H
import "../../../../modules/home/boards.js" as B
import "../../../../modules/home/cards.js" as C
import "../.."
import "../../blocks"
import ".."

// A dashboard tile (like HA's tile card): the glyph
// on top (lit while on), the name and its state at the bottom; a click
// toggles what toggles (lights, switches, valves, scenes …). HA's
// `light-brightness` feature adds a brightness bar (a wide tile; drag or
// click sets it, sent on release). Mushroom's template card is
// one too: its rendered primary and secondary, its icon lit in its colour
// (HA's colour names onto the palette roles; none: quiet), a badge on the
// glyph; a click does its tap (toggle, open a url) or nothing.
//   card: the HomeCard; entity: its HomeEntity (null: HA has none)
Rectangle {
    id: root

    required property var card
    property var entity: null

    readonly property string eid: card.entity ?? ""
    readonly property bool template: card.kind === "template"
    readonly property string role: template ? C.colorRole(card.color) : ""
    readonly property bool on: template ? role !== "" : B.isOn(entity)
    readonly property bool can: template ? (card.tap === "toggle" && entity !== null && entity.available !== false) || card.tap === "url" : entity !== null && entity.available !== false && B.toggles(eid)
    readonly property color tint: template ? HomeLook.role(role) : entity?.kind === "light" ? HomeLook.lightColor(entity, H.lightRole(entity)) : Theme.primary
    readonly property bool bar: !template && (card.features ?? []).includes("light-brightness") && (entity?.dimmable ?? false)
    readonly property string title: card.name ?? entity?.name ?? (template ? "" : eid)
    readonly property string sub: template ? (card.secondary ?? "") : entity === null ? "Not in Home Assistant" : B.tileState(entity)

    implicitHeight: Math.max(HomeLook.tileMin, HomeLook.glyph + Look.space.sm + col.implicitHeight + 2 * Look.space.md)
    radius: Look.radiusNormal
    color: HomeLook.card
    opacity: !template && (entity === null || entity.available === false) ? 0.6 : 1

    Rectangle {
        anchors.fill: parent
        radius: parent.radius
        color: Theme.onSurface
        opacity: root.can && hover.hovered ? Look.stateLayer.hover : 0
    }
    HoverHandler {
        id: hover
        enabled: root.can
    }
    MouseArea {
        anchors.fill: parent
        enabled: root.can
        cursorShape: Qt.PointingHandCursor
        onClicked: {
            if (root.template && root.card.tap === "url")
                Home.openUrl(root.card.url ?? "");
            else
                Home.act("toggle", root.eid);
        }
    }

    HomeGlyph {
        id: glyph
        x: Look.space.md
        y: Look.space.md
        icon: root.template ? B.glyph(root.card.icon, root.eid !== "" ? B.tileGlyph({
            entity: root.eid
        }, root.entity) : "widgets") : B.tileGlyph(root.card, root.entity)
        on: root.on
        tint: root.tint
    }
    // A template card's badge: a small disc on the glyph's corner.
    Rectangle {
        visible: root.template && (root.card.badge ?? "") !== ""
        x: glyph.x + glyph.width - width + Look.space.xs
        y: glyph.y - Look.space.xs
        width: Look.icon.md
        height: width
        radius: Look.radiusFull
        color: HomeLook.role(C.colorRole(root.card.badge_color) || "red")
        border.width: Look.stroke.hairline
        border.color: HomeLook.card

        Icon {
            anchors.centerIn: parent
            name: B.glyph(root.card.badge, "priority_high")
            size: Look.icon.sm - Look.space.xs
            filled: true
            color: HomeLook.onGlyph
        }
    }

    Column {
        id: col
        x: Look.space.md
        anchors.bottom: parent.bottom
        anchors.bottomMargin: Look.space.md
        width: root.width - 2 * Look.space.md
        spacing: Look.space.sm

        Column {
            width: parent.width

            Label {
                width: parent.width
                role: "bodyStrong"
                elide: Text.ElideRight
                text: root.title
            }
            Label {
                width: parent.width
                role: "caption"
                color: Theme.onSurfaceVariant
                elide: Text.ElideRight
                text: root.sub
            }
        }
        Slider {
            id: slider
            visible: root.bar
            width: parent.width
            height: Look.control.sm
            orientation: Qt.Horizontal
            thickness: Look.control.sm
            accent: root.tint
            interactive: root.can
            value: root.on ? (root.entity?.brightness ?? 0) / 100 : 0
            property int pending: -1
            onMoved: v => pending = Math.max(1, Math.round(v * 100))
            onPressedChanged: {
                if (!pressed && pending > 0) {
                    Home.act("brightness", root.eid, pending);
                    pending = -1;
                }
            }
            Accessible.role: Accessible.Slider
            Accessible.name: "Brightness"
        }
    }
}
