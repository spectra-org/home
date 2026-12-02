import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// A thermostat as one line: its glyph, "Heating to", − target +.
//   entity: the climate HomeEntity
Item {
    id: root

    required property var entity

    implicitHeight: Look.control.sm

    Icon {
        id: glyph
        anchors.verticalCenter: parent.verticalCenter
        name: H.climateGlyph(root.entity)
        size: Look.icon.md
        filled: true
        color: root.entity.state === "off" ? Theme.onSurfaceVariant : HomeLook.role(H.climateRole(root.entity))
    }
    Label {
        anchors.left: glyph.right
        anchors.leftMargin: Look.space.sm
        anchors.right: step.left
        anchors.verticalCenter: parent.verticalCenter
        role: "body"
        color: Theme.onSurfaceVariant
        elide: Text.ElideRight
        text: H.climateTo(root.entity)
    }
    HomeStepper {
        id: step
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        text: H.degrees(root.entity.target, true)
        onStepped: dir => Home.act("target", root.entity.id, H.stepTarget(root.entity, dir))
    }
}
