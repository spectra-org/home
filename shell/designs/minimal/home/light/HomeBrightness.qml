import QtQuick
import "../../../../core"
import "../.."
import "../../blocks"
import ".."

// A light's brightness line: light_mode, the slider in the
// light's colour, the percent. Dragging sends at most every 150 ms and the
// last value on release.
//   value: percent (0-100), tint, icon (the lead glyph; the media card's
//   volume reuses it)
//   changed(percent): 1-100
Item {
    id: root

    property real value: 0
    property color tint: Theme.primary
    property string icon: "light_mode"
    property int _pending: -1

    signal changed(int percent)

    implicitHeight: Look.icon.md

    Icon {
        id: lead
        anchors.verticalCenter: parent.verticalCenter
        name: root.icon
        size: Look.icon.sm
        color: Theme.onSurfaceVariant
    }
    Slider {
        id: slider
        anchors.left: lead.right
        anchors.leftMargin: Look.space.sm
        anchors.right: num.left
        anchors.rightMargin: Look.space.sm
        anchors.verticalCenter: parent.verticalCenter
        orientation: Qt.Horizontal
        thickness: HomeLook.track
        accent: root.tint
        interactive: true
        value: root.value / 100
        onMoved: v => {
            root._pending = Math.max(1, Math.round(v * 100));
            if (!throttle.running)
                throttle.start();
        }
        onStepped: dir => root.changed(Math.max(1, Math.min(100, Math.round(root.value) + dir * 5)))
        onPressedChanged: {
            if (!pressed && root._pending > 0) {
                throttle.stop();
                root.changed(root._pending);
                root._pending = -1;
            }
        }
        Accessible.role: Accessible.Slider
        Accessible.name: "Brightness"
    }
    Label {
        id: num
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        width: HomeLook.valueWidth
        horizontalAlignment: Text.AlignRight
        role: "label"
        tabular: true
        color: Theme.onSurfaceVariant
        text: Math.round(slider.pressed && root._pending > 0 ? root._pending : root.value) + "%"
    }
    Timer {
        id: throttle
        interval: 150
        onTriggered: {
            if (root._pending > 0)
                root.changed(root._pending);
        }
    }
}
