import QtQuick
import "../../../../core"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// A sensor in the room page's list: glyph, name, value.
//   entity: a temperature, humidity or power HomeEntity
Item {
    id: root

    required property var entity
    readonly property string kind: entity.kind

    implicitHeight: Look.control.sm

    Icon {
        id: icon
        anchors.verticalCenter: parent.verticalCenter
        name: root.kind === "temperature" ? "thermostat" : root.kind === "humidity" ? "humidity_percentage" : "bolt"
        size: Look.icon.md
        color: Theme.onSurfaceVariant
    }
    Label {
        anchors.left: icon.right
        anchors.leftMargin: Look.space.md
        anchors.right: value.left
        anchors.rightMargin: Look.space.sm
        anchors.verticalCenter: parent.verticalCenter
        role: "body"
        elide: Text.ElideRight
        text: root.entity.name
    }
    Label {
        id: value
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        role: "label"
        tabular: true
        text: root.entity.available === false ? "–" : root.kind === "temperature" ? H.degrees(root.entity.value, true) : root.kind === "humidity" ? H.percent(root.entity.value) : H.power(root.entity.value, root.entity.unit)
    }
}
