import QtQuick
import "../../../../core"
import "../.."
import "../../blocks"
import ".."

// A dropdown: a pill with a lead glyph in tertiary, the text and
// expand_more. Effects ("Effect: Aurora") and selects ("LumeHub Scene:
// Cool"). A click opens the options: over the card when a HomeMenuLayer is
// there (the widget: the card keeps its size), else inline under the pill
// (the popout).
//   icon, text, options, current
//   level: the pill's surface ("highest" inside a card, "high" on the
//          popout or a widget)
//   picked(option)
Column {
    id: root

    property string icon: "auto_awesome"
    property string text: ""
    property var options: []
    property string current: ""
    property string level: "highest"
    property bool open: false
    readonly property real pillHeight: pill.height
    property Item menuLayer: null
    readonly property bool expanded: open || (menuLayer !== null && menuLayer.field === root)

    signal picked(string option)

    spacing: Look.space.xs
    // Found by the gallery (HomeWidget).
    readonly property bool homeDropdown: true

    // The nearest card's HomeMenuLayer, or null.
    function findLayer(): Item {
        for (let p = parent; p; p = p.parent) {
            if (p.homeMenuLayer !== undefined && p.homeMenuLayer !== null)
                return p.homeMenuLayer;
        }
        return null;
    }
    function toggle(): void {
        menuLayer = findLayer();
        if (menuLayer !== null)
            menuLayer.toggle(root);
        else
            open = !open;
    }
    onVisibleChanged: {
        if (!visible && menuLayer !== null && menuLayer.field === root)
            menuLayer.close();
    }

    Rectangle {
        id: pill
        width: root.width
        height: Look.control.sm
        radius: Look.radiusFull
        color: Look.surfaceColor(root.level)

        Rectangle {
            anchors.fill: parent
            radius: parent.radius
            color: Theme.onSurface
            opacity: hover.hovered ? Look.stateLayer.hover : 0
        }
        Icon {
            id: lead
            x: Look.space.md
            anchors.verticalCenter: parent.verticalCenter
            name: root.icon
            size: Look.icon.sm
            filled: true
            color: Theme.tertiary
        }
        Label {
            anchors.left: lead.right
            anchors.leftMargin: Look.space.sm
            anchors.right: more.left
            anchors.rightMargin: Look.space.sm
            anchors.verticalCenter: parent.verticalCenter
            role: "label"
            elide: Text.ElideRight
            text: root.text
        }
        Icon {
            id: more
            anchors.right: parent.right
            anchors.rightMargin: Look.space.sm
            anchors.verticalCenter: parent.verticalCenter
            name: root.expanded ? "expand_less" : "expand_more"
            size: Look.icon.sm
            color: Theme.onSurfaceVariant
        }
        HoverHandler {
            id: hover
        }
        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.PointingHandCursor
            onClicked: root.toggle()
        }
        Accessible.role: Accessible.ComboBox
        Accessible.name: root.text
    }

    HomeMenu {
        visible: root.open
        width: root.width
        options: root.options
        current: root.current
        onPicked: option => {
            root.open = false;
            root.picked(option);
        }
    }
}
