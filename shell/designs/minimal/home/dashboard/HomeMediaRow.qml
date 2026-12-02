import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../../../../modules/home/boards.js" as B
import "../.."
import "../../blocks"
import ".."

// A mini player as one row (like
// `custom:mini-media-player`; also mushroom's media card): the cover (or
// the speaker glyph), the player's name over what plays ("Khruangbin ·
// Maria También", "Idle", "Off"), then the volume (when it takes one and
// is on, and the row is wide enough), play/pause (while on) and power
// (when it turns on and off).
//   card: the HomeCard; entity: its HomeEntity (null: HA has none)
Rectangle {
    id: root

    required property var card
    property var entity: null

    readonly property var media: entity?.media ?? null
    readonly property bool usable: entity !== null && entity.available !== false
    readonly property bool on: usable && !["off", "standby", "unavailable", "unknown"].includes(entity?.state)
    readonly property bool playing: entity?.state === "playing"
    readonly property bool wideEnough: width >= HomeLook.volumeWidth + 2 * HomeLook.boardColumnMin / 3 + 2 * Look.control.md

    implicitHeight: HomeLook.rowCover + 2 * Look.space.sm
    radius: Look.radiusNormal
    color: HomeLook.card
    opacity: usable ? 1 : 0.6

    HomeCover {
        id: cover
        x: Look.space.sm
        anchors.verticalCenter: parent.verticalCenter
        size: HomeLook.rowCover
        source: root.on ? (root.media?.picture ?? "") : ""
    }
    Column {
        anchors.left: cover.right
        anchors.leftMargin: Look.space.md
        anchors.right: tools.left
        anchors.rightMargin: Look.space.sm
        anchors.verticalCenter: parent.verticalCenter

        Label {
            width: parent.width
            role: "bodyStrong"
            elide: Text.ElideRight
            text: root.card.name ?? root.entity?.name ?? root.card.entity ?? ""
        }
        Label {
            width: parent.width
            role: "caption"
            color: Theme.onSurfaceVariant
            elide: Text.ElideRight
            text: root.entity === null ? "Not in Home Assistant" : B.mediaLine(root.entity)
        }
    }
    Row {
        id: tools
        anchors.right: parent.right
        anchors.rightMargin: Look.space.sm
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.xs

        HomeBrightness {
            visible: root.on && root.wideEnough && (root.media?.can_volume ?? false)
            width: HomeLook.volumeWidth
            anchors.verticalCenter: parent.verticalCenter
            icon: (root.media?.muted ?? false) ? "volume_off" : "volume_up"
            value: root.media?.volume ?? 0
            tint: Theme.primary
            onChanged: p => Home.act("volume", root.card.entity, p)
        }
        IconButton {
            visible: root.on && (root.media?.can_pause ?? false)
            size: "sm"
            kind: root.playing ? "filled" : "tonal"
            icon: root.playing ? "pause" : "play_arrow"
            accessibleName: root.playing ? "Pause" : "Play"
            onClicked: Home.media(root.card.entity, "play_pause")
        }
        IconButton {
            visible: root.usable && (root.media?.can_power ?? false)
            size: "sm"
            kind: root.on ? "tonal" : "plain"
            icon: "power_settings_new"
            accessibleName: root.on ? "Turn off" : "Turn on"
            onClicked: Home.act("toggle", root.card.entity)
        }
    }
}
