pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../../blocks"
import "../.."
import ".."

// The accounts page inside the home overview (from the
// Accounts button in the overview's header): a header with a back arrow
// (to the home; none while there is nothing to go back to: no account
// connected yet), the title and the overview's close, then the kit's page.
//   place: the overview's ("panel" | "window" | "drawer"); pad: its margin
//   closeRequested()
Item {
    id: root

    property string place: "window"
    property real pad: Look.space.xl
    signal closeRequested

    Item {
        id: head
        x: root.pad
        y: root.place === "drawer" ? Look.padding : root.pad
        width: root.width - 2 * root.pad
        height: Look.control.md

        IconButton {
            id: back
            visible: Home.ok
            width: visible ? implicitWidth : 0
            anchors.verticalCenter: parent.verticalCenter
            size: "sm"
            kind: "plain"
            icon: "arrow_back"
            accessibleName: "Back to the home"
            onClicked: Home.showAccounts(false)
        }
        Label {
            anchors.left: back.right
            anchors.leftMargin: back.visible ? Look.space.sm : 0
            anchors.right: close.left
            anchors.verticalCenter: parent.verticalCenter
            role: root.place === "drawer" ? "headline" : "headlineLarge"
            elide: Text.ElideRight
            text: "Accounts"
        }
        IconButton {
            id: close
            visible: root.place !== "window"
            width: visible ? implicitWidth : 0
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            size: "sm"
            kind: "plain"
            icon: "close"
            accessibleName: "Close"
            onClicked: root.closeRequested()
        }
    }

    HomeAccountsPage {
        x: root.pad
        y: head.y + head.height + Look.space.lg
        width: root.width - 2 * root.pad
        height: root.height - y - (root.place === "drawer" ? Look.padding : root.pad) + Look.space.md
    }
}
