import QtQuick
import "../../../../core"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// The room's temperature large: "21.4°" on the display scale,
// beside it the room's name over the humidity. Without a thermometer: the
// name and "2 of 3 on" in one line.
//   info: HomeInfo
Item {
    id: root

    required property var info
    property bool named: true
    readonly property var temp: info?.facts?.temperature ?? null
    readonly property var hum: info?.facts?.humidity ?? null

    implicitHeight: temp !== null ? big.implicitHeight : Look.control.sm

    Label {
        id: big
        visible: root.temp !== null
        anchors.bottom: parent.bottom
        role: "display"
        tabular: true
        text: H.degrees(root.temp?.value, true)
    }
    Column {
        anchors.left: root.temp !== null ? big.right : parent.left
        anchors.leftMargin: root.temp !== null ? Look.space.lg : 0
        anchors.right: parent.right
        anchors.bottom: root.temp !== null ? parent.bottom : undefined
        anchors.bottomMargin: root.temp !== null ? Look.space.xs : 0
        anchors.verticalCenter: root.temp !== null ? undefined : parent.verticalCenter

        Label {
            visible: root.named
            width: parent.width
            role: "title"
            elide: Text.ElideRight
            text: root.info?.area?.name ?? "Home"
        }
        Label {
            width: parent.width
            visible: text !== ""
            role: "body"
            color: Theme.onSurfaceVariant
            elide: Text.ElideRight
            text: root.temp === null ? "" : root.hum !== null ? H.percent(root.hum.value) + " humidity" : ""
        }
    }
    Label {
        visible: root.temp === null && root.named
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        role: "bodySmall"
        color: Theme.onSurfaceVariant
        text: H.lightsOn(root.info)
    }
}
