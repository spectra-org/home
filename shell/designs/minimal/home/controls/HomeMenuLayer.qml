pragma ComponentBehavior: Bound

import Quickshell
import Quickshell.Hyprland
import QtQuick
import "../../../../core"
import "../.."
import "../../blocks"
import ".."

// Where the widget's dropdowns open: never inside the card's size, so
// the widget never moves when one opens. With `popup` (the real widget and dock) the list is its own popup
// window anchored under the field, flipped above it when the screen has no
// room below (a widget at the bottom edge) and shortened to fit, with a
// focus grab (a click elsewhere closes it). Without (the gallery) it is
// drawn over the card at the same place, overflowing it. A HomeDropdown or
// the room switch inside finds it by the card's `homeMenuLayer`. The card
// never changes size for it.
//   field: the open field (null: closed); it has options, current,
//          pillHeight, menuWidth (optional), picked(option)
//   popup: a popup window (else drawn in place)
Item {
    id: root

    property Item field: null
    property bool popup: false
    readonly property bool shown: field !== null

    readonly property real gap: Look.space.xs
    // Room for the list's shadow around it in the popup window.
    readonly property real halo: Look.space.sm
    readonly property real listW: shown ? (field.menuWidth ?? field.width) : 0
    readonly property real maxH: 6 * Look.control.md + 2 * Look.space.xs

    z: 100

    function toggle(f: Item): void {
        field = field === f ? null : f;
    }
    function close(): void {
        field = null;
    }
    function pick(option: string): void {
        const f = field;
        close();
        f?.picked(option);
    }

    // --- In place (the gallery) -------------------------------------------

    Item {
        anchors.fill: parent
        visible: root.shown && !root.popup

        MouseArea {
            anchors.fill: parent
            acceptedButtons: Qt.LeftButton | Qt.RightButton
            onClicked: root.close()
        }
        HomeMenu {
            readonly property rect at: root.shown && !root.popup ? root.field.mapToItem(root, 0, 0, root.field.width, root.field.pillHeight) : Qt.rect(0, 0, 0, 0)
            x: at.x
            y: at.y + at.height + root.gap
            width: root.listW
            options: root.field?.options ?? []
            current: root.field?.current ?? ""
            floating: true
            level: "highest"
            onPicked: option => root.pick(option)
        }
    }

    // --- Its own popup window (the widget, the dock) ----------------------

    PopupWindow {
        id: win
        visible: root.shown && root.popup && root.field !== null
        color: "transparent"
        anchor.item: root.field
        // Under the field (a gap, the halo); flipped above it when there
        // is no room below; slid sideways and shortened to stay on screen.
        anchor.rect.x: -root.halo
        anchor.rect.y: -root.gap
        anchor.rect.width: root.listW + 2 * root.halo
        anchor.rect.height: (root.field?.pillHeight ?? 0) + 2 * root.gap
        anchor.edges: Edges.Bottom | Edges.Left
        anchor.gravity: Edges.Bottom | Edges.Right
        anchor.adjustment: PopupAdjustment.FlipY | PopupAdjustment.SlideX | PopupAdjustment.ResizeY
        implicitWidth: root.listW + 2 * root.halo
        implicitHeight: Math.min(menu.implicitHeight, root.maxH) + 2 * root.halo

        HyprlandFocusGrab {
            active: win.visible
            windows: [win]
            onCleared: root.close()
        }

        StyledFlickable {
            id: list
            x: root.halo
            y: root.halo
            width: root.listW
            height: win.height - 2 * root.halo
            contentHeight: menu.implicitHeight
            interactive: contentHeight > height
            boundsBehavior: Flickable.StopAtBounds
            clip: true

            HomeMenu {
                id: menu
                width: list.width
                options: root.field?.options ?? []
                current: root.field?.current ?? ""
                floating: true
                level: "highest"
                onPicked: option => root.pick(option)
            }
        }
    }
}
