import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// The bar's "home" entry. Look "chip" (default): a pill, the
// `[bar] icon` glyph ("home", always in the bar's icon colour: nothing
// tied to the lights) over the room's temperature ("21°")
// once HA has a thermometer there, else the glyph alone. Look "glyph": the glyph alone. Hover (open
// "hover") or a click (open "click") opens the home popout; a right-click
// (or a click in hover mode) pins it. Empty (no layout space) unless the
// home service shows a room.
//   info:    HomeInfo (default: live)
//   popouts: the bar's BarPopoutState (null: no popout, e.g. the gallery)
Item {
    id: root

    property var info: Home.info
    property var popouts: null

    readonly property bool shown: info !== null && info.enable === true && info.status === "ok" && !info.hidden
    readonly property bool empty: !shown
    readonly property string look: info?.bar?.look === "glyph" ? "glyph" : "chip"
    readonly property string open: info?.bar?.open === "click" ? "click" : "hover"
    readonly property var temp: info?.facts?.temperature ?? null
    readonly property string value: temp !== null ? H.degrees(temp.value, false) : ""
    readonly property string icon: info?.bar?.icon || "home"
    readonly property color tint: Look.barIconColor

    implicitHeight: look === "chip" ? pill.implicitHeight : Look.barPillWidth

    function centre(): real {
        return root.mapToItem(null, 0, root.height / 2).y;
    }
    function pin(): void {
        if (root.popouts !== null)
            root.popouts.pin("home", "home", null, root.centre());
    }

    Accessible.role: Accessible.Button
    Accessible.name: (info?.area?.name ?? "Home") + (temp !== null ? ", " + value : "")
    Accessible.onPressAction: root.pin()

    HoverHandler {
        onHoveredChanged: {
            if (root.popouts === null || root.open !== "hover")
                return;
            if (hovered)
                root.popouts.hover("home", "home", null, root.centre());
            else
                root.popouts.unhover("home");
        }
    }
    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.LeftButton | Qt.RightButton
        cursorShape: Qt.PointingHandCursor
        onClicked: root.pin()
    }

    Pill {
        id: pill
        visible: root.look === "chip"
        anchors.horizontalCenter: parent.horizontalCenter
        thickness: Look.barPillWidth
        spacing: 0

        Icon {
            name: root.icon
            size: Look.barIconSize
            color: root.tint
        }
        Label {
            visible: root.value !== ""
            role: "caption"
            tabular: true
            text: root.value
        }
    }

    Icon {
        visible: root.look === "glyph"
        anchors.centerIn: parent
        name: root.icon
        size: Look.barIconSize
        color: root.tint
    }
}
