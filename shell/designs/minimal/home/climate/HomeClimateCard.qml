import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// A thermostat: its glyph, the name over "Heating · now 21.4°", the
// target with − and + (by its step, within its range), the HVAC modes as
// chips.
//   entity: the climate HomeEntity
Rectangle {
    id: root

    required property var entity
    readonly property bool off: entity.state === "off"

    implicitHeight: col.implicitHeight + 2 * HomeLook.cardPadY
    radius: HomeLook.cardRadius
    color: HomeLook.card

    Column {
        id: col
        x: HomeLook.cardPadX
        y: HomeLook.cardPadY
        width: parent.width - 2 * HomeLook.cardPadX
        spacing: HomeLook.cardGap

        Item {
            width: parent.width
            height: HomeLook.glyph

            HomeGlyph {
                id: glyph
                anchors.verticalCenter: parent.verticalCenter
                icon: H.climateGlyph(root.entity)
                on: !root.off
                tint: HomeLook.role(H.climateRole(root.entity))
            }
            Column {
                anchors.left: glyph.right
                anchors.leftMargin: Look.space.md
                anchors.right: step.left
                anchors.rightMargin: Look.space.xs
                anchors.verticalCenter: parent.verticalCenter

                Label {
                    width: parent.width
                    role: "bodyStrong"
                    elide: Text.ElideRight
                    text: root.entity.name
                }
                Label {
                    width: parent.width
                    role: "caption"
                    color: Theme.onSurfaceVariant
                    elide: Text.ElideRight
                    text: H.climateSub(root.entity)
                }
            }
            HomeStepper {
                id: step
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                text: H.degrees(root.entity.target, true)
                onStepped: dir => Home.act("target", root.entity.id, H.stepTarget(root.entity, dir))
            }
        }

        HomeModeChips {
            visible: (root.entity.options ?? []).length > 0
            width: parent.width
            entity: root.entity
        }
    }
}
