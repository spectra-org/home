import QtQuick
import "../../../../core"
import "../.."
import "../../blocks"
import ".."

// − target +: a climate's target temperature, stepped by its step.
//   text: the target ("21.5°")
//   stepped(dir): −1 or +1
Row {
    id: root

    property string text: ""

    signal stepped(int dir)

    spacing: 0

    IconButton {
        anchors.verticalCenter: parent.verticalCenter
        size: "sm"
        icon: "remove"
        accessibleName: "Lower"
        onClicked: root.stepped(-1)
    }
    Label {
        anchors.verticalCenter: parent.verticalCenter
        width: HomeLook.targetWidth
        horizontalAlignment: Text.AlignHCenter
        role: "title"
        tabular: true
        text: root.text
    }
    IconButton {
        anchors.verticalCenter: parent.verticalCenter
        size: "sm"
        icon: "add"
        accessibleName: "Raise"
        onClicked: root.stepped(1)
    }
}
