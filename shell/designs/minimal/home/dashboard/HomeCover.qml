import QtQuick
import Quickshell.Widgets
import "../../../../core"
import "../.."
import "../../blocks"
import ".."

// A media player's cover: HA's picture of what
// plays (its `entity_picture` on HA's address), else a quiet square with
// the speaker glyph.
//   source: the picture's address ("" = none); size: its side
Rectangle {
    id: root

    property string source: ""
    property int size: HomeLook.miniCover

    implicitWidth: size
    implicitHeight: size
    radius: Look.radiusSmall
    color: Look.surfaceColor("highest")

    Icon {
        anchors.centerIn: parent
        visible: img.status !== Image.Ready
        name: "speaker"
        size: root.size >= HomeLook.mediaCover ? Look.icon.xl : Look.icon.lg
        color: Theme.onSurfaceVariant
    }
    ClippingRectangle {
        anchors.fill: parent
        radius: parent.radius
        color: "transparent"
        visible: img.status === Image.Ready

        Image {
            id: img
            anchors.fill: parent
            asynchronous: true
            cache: true
            fillMode: Image.PreserveAspectCrop
            sourceSize: Qt.size(2 * root.size, 2 * root.size)
            source: root.source
        }
    }
}
