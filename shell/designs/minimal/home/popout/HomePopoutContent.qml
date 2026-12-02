import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// The home popout, inside the bar's popout: the
// room switch (the room's name opens a menu of the rooms, a chip leads
// back, the overview button, the HA link), then the room's sections
// (HomeRoomSections). It opens on the computer's room every time (a new
// item per opening).
//   info: HomeInfo (default: live)
//   room: the room looked at ("" = the computer's)
Column {
    id: root

    property var info: Home.info
    property string room: ""
    readonly property var view: H.roomView(info, room)

    property real naturalWidth: HomeLook.popoutWidth
    spacing: Look.spacing

    HomeRoomHeader {
        width: root.width
        info: root.info
        room: root.room
        onRoomPicked: id => root.room = id
    }

    HomeRoomSections {
        width: root.width
        info: root.view
    }
}
