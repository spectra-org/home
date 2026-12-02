import QtQuick
import "../../../../modules/home"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// The room's widget card: the room switch on top, then the
// look "compact" (default) or "full" on a surface like the weather
// card. Floating it is the desktop widget's card; docked the dock
// clears its colour, border and radius. Set `width`; the height follows.
// Dropdowns and the room menu open in their own popup window (`popup`,
// HomeMenuLayer), so opening one never changes the card's size; light
// cards keep their controls while off, so switching a light neither.
// Another room: the card keeps the size it has on the
// computer's room (at least three rows), the other room's body scrolls in
// it, so the header never moves; back to the computer's room after a
// minute untouched.
//   info:  HomeInfo (default: live)
//   look:  "compact" | "full" (default: the config's)
//   room:  the room looked at ("" = the computer's)
//   popup: menus in popup windows (the real widget and dock; the gallery
//          draws them in place)
Surface {
    id: box

    property var info: Home.info
    property string room: ""
    property bool popup: false
    readonly property var view: H.roomView(info, room)
    property string look: info?.widget?.look === "full" ? "full" : "compact"
    readonly property Item homeMenuLayer: layer

    // The body's height: its own on the computer's room, that one's
    // elsewhere.
    readonly property real natural: loader.item?.implicitHeight ?? 0
    property real homeBody: 0
    readonly property bool away: room !== "" && room !== H.hereId(info)
    readonly property real bodyH: away && homeBody > 0 ? Math.max(homeBody, 3 * Look.control.lg) : natural
    onNaturalChanged: if (!away)
        homeBody = natural
    onAwayChanged: if (!away)
        homeBody = natural

    height: header.height + (bodyH > 0 ? Look.spacing + bodyH : 0) + 2 * Look.padding
    radius: Look.radiusLarge
    floating: true

    HomeRoomHeader {
        id: header
        x: Look.padding
        y: Look.padding
        width: box.width - 2 * Look.padding
        info: box.info
        room: box.room
        link: false
        menuWidth: Math.min(width, HomeLook.roomMenuWidth)
        onRoomPicked: id => box.room = id
    }

    StyledFlickable {
        id: body
        x: Look.padding
        y: header.y + header.height + Look.spacing
        width: box.width - 2 * Look.padding
        height: box.bodyH
        contentHeight: box.natural
        interactive: contentHeight > height
        boundsBehavior: Flickable.StopAtBounds
        clip: box.away

        Loader {
            id: loader
            width: body.width
            sourceComponent: box.look === "full" ? full : compact
        }
    }

    HomeMenuLayer {
        id: layer
        anchors.fill: parent
        popup: box.popup
    }

    HoverHandler {
        id: hover
    }
    // Back to the computer's room after a minute untouched.
    Timer {
        interval: 60000
        running: box.room !== "" && !hover.hovered && !layer.shown
        onTriggered: box.room = ""
    }

    Component {
        id: compact
        HomeCompact {
            width: loader.width
            info: box.view
        }
    }
    Component {
        id: full
        HomeFull {
            width: loader.width
            info: box.view
        }
    }
}
