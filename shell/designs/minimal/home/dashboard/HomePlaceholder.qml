import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../../../../modules/home/boards.js" as B
import "../.."
import "../../blocks"
import ".."

// A card we don't render: a tile like the others, dimmed, a puzzle glyph, the card's
// kind in words ("Chips card") over "Not shown here", and a small Open in
// Home Assistant button in the corner. HA's raw type ("custom:…") only
// while hovered, in place of the second line.
//   card: the HomeCard; link: the view in HA ("" = no button)
Rectangle {
    id: root

    required property var card
    property string link: ""

    implicitHeight: HomeLook.tileMin
    radius: Look.radiusNormal
    color: HomeLook.card
    opacity: 0.7

    HoverHandler {
        id: hover
    }

    HomeGlyph {
        x: Look.space.md
        y: Look.space.md
        icon: "extension"
        on: false
    }
    IconButton {
        visible: root.link !== ""
        anchors.right: parent.right
        anchors.rightMargin: Look.space.sm
        y: Look.space.sm
        size: "sm"
        kind: "plain"
        icon: "open_in_new"
        accessibleName: "Open in Home Assistant"
        onClicked: Home.openInHa({
            link: root.link
        })
    }
    Column {
        x: Look.space.md
        anchors.bottom: parent.bottom
        anchors.bottomMargin: Look.space.md
        width: root.width - 2 * Look.space.md

        Label {
            width: parent.width
            role: "bodyStrong"
            elide: Text.ElideRight
            text: B.cardName(root.card.card_type)
        }
        Label {
            width: parent.width
            role: "caption"
            color: Theme.onSurfaceVariant
            elide: Text.ElideMiddle
            text: hover.hovered ? (root.card.card_type ?? "") : "Not shown here"
        }
    }
}
