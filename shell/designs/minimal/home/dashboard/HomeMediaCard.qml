import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../../../../modules/home/boards.js" as B
import "../.."
import "../../blocks"
import ".."

// HA's media-control card as ours: the cover,
// title, artist · album, the player and its app, then previous, play/pause,
// next, the volume and power (each when the player takes it).
// Without a cover (off, idle, nothing playing) the round speaker glyph
// instead of an empty square.
//   card: the HomeCard; entity: its HomeEntity (null: HA has none)
Rectangle {
    id: root

    required property var card
    property var entity: null

    readonly property var media: entity?.media ?? null
    readonly property bool playing: entity?.state === "playing"
    readonly property bool usable: entity !== null && entity.available !== false
    readonly property string name: card.name ?? entity?.name ?? card.entity ?? ""
    readonly property bool on: usable && !["off", "standby", "unavailable", "unknown"].includes(entity?.state)
    readonly property bool hasArt: on && (media?.picture ?? "") !== ""

    implicitHeight: Math.max(lead.height, info.implicitHeight) + 2 * Look.space.md
    radius: Look.radiusNormal
    color: HomeLook.card
    opacity: root.usable ? 1 : 0.6

    Item {
        id: lead
        x: Look.space.md
        y: Look.space.md
        width: root.hasArt ? HomeLook.mediaCover : HomeLook.glyph
        height: width

        HomeCover {
            visible: root.hasArt
            size: HomeLook.mediaCover
            source: root.hasArt ? (root.media?.picture ?? "") : ""
        }
        HomeGlyph {
            visible: !root.hasArt
            icon: "speaker"
            on: root.playing
        }
    }
    Column {
        id: info
        anchors.left: lead.right
        anchors.leftMargin: Look.space.lg
        anchors.right: parent.right
        anchors.rightMargin: Look.space.md
        y: Look.space.md
        spacing: Look.space.xs

        Label {
            width: parent.width
            role: "title"
            elide: Text.ElideRight
            text: root.media?.title ?? root.name
        }
        Label {
            visible: text !== ""
            width: parent.width
            role: "body"
            color: Theme.onSurfaceVariant
            elide: Text.ElideRight
            text: [root.media?.artist, root.media?.album].filter(x => x).join(" · ")
        }
        Row {
            width: parent.width
            spacing: Look.space.xs

            Icon {
                anchors.verticalCenter: parent.verticalCenter
                name: root.playing ? "graphic_eq" : "speaker"
                size: Look.icon.sm
                color: root.playing ? Theme.green : Theme.onSurfaceVariant
            }
            Label {
                width: parent.width - Look.icon.sm - parent.spacing
                role: "caption"
                color: Theme.onSurfaceVariant
                elide: Text.ElideRight
                text: root.entity === null ? "Not in Home Assistant" : [root.media?.title ? root.name : B.mediaLine(root.entity), root.media?.app].filter(x => x).join(" · ")
            }
        }
        Item {
            width: 1
            height: Look.space.sm
        }
        Row {
            visible: root.usable
            width: parent.width
            spacing: Look.space.xs

            IconButton {
                visible: root.on && (root.media?.can_previous ?? false)
                size: "sm"
                kind: "plain"
                icon: "skip_previous"
                accessibleName: "Previous"
                onClicked: Home.media(root.card.entity, "previous")
            }
            IconButton {
                visible: root.on && (root.media?.can_pause ?? false)
                size: "md"
                kind: "filled"
                icon: root.playing ? "pause" : "play_arrow"
                accessibleName: root.playing ? "Pause" : "Play"
                onClicked: Home.media(root.card.entity, "play_pause")
            }
            IconButton {
                visible: root.on && (root.media?.can_next ?? false)
                size: "sm"
                kind: "plain"
                icon: "skip_next"
                accessibleName: "Next"
                onClicked: Home.media(root.card.entity, "next")
            }
            Item {
                width: Look.space.md
                height: 1
            }
            HomeBrightness {
                visible: root.on && (root.media?.can_volume ?? false)
                width: HomeLook.volumeWidth
                anchors.verticalCenter: parent.verticalCenter
                icon: (root.media?.muted ?? false) ? "volume_off" : "volume_up"
                value: root.media?.volume ?? 0
                tint: Theme.primary
                onChanged: p => Home.act("volume", root.card.entity, p)
            }
            IconButton {
                visible: root.media?.can_power ?? false
                size: "sm"
                kind: root.on ? "tonal" : "plain"
                icon: "power_settings_new"
                accessibleName: root.on ? "Turn off" : "Turn on"
                onClicked: Home.act("toggle", root.card.entity)
            }
        }
    }
}
