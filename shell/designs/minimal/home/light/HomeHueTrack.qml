import QtQuick
import "../../../../core"
import "../.."
import "../../blocks"
import ".."

// One track of the colour picker: a pill filled with `gradient`'s
// stops, a knob at `value` (0..1). Press or drag moves it; release asks to
// apply.
//   stops: [color] spread evenly along the track
//   value: 0..1
//   moved(v), released()
Item {
    id: root

    property var stops: []
    property real value: 0

    signal moved(real v)
    signal released

    implicitHeight: HomeLook.track + Look.space.xs

    Rectangle {
        id: track
        anchors.verticalCenter: parent.verticalCenter
        width: parent.width
        height: HomeLook.track
        radius: Look.radiusFull
        gradient: Gradient {
            id: grad
            orientation: Gradient.Horizontal
        }
    }

    // GradientStops built from `stops` (a Repeater can't fill a Gradient).
    Component {
        id: stopComp
        GradientStop {}
    }
    function rebuild(): void {
        const list = [];
        const n = Math.max(1, stops.length - 1);
        for (let i = 0; i < stops.length; i++)
            list.push(stopComp.createObject(grad, {
                position: i / n,
                color: stops[i]
            }));
        grad.stops = list;
    }
    onStopsChanged: rebuild()
    Component.onCompleted: rebuild()

    Rectangle {
        x: Math.max(0, Math.min(root.width - width, root.value * root.width - width / 2))
        anchors.verticalCenter: parent.verticalCenter
        width: HomeLook.track + Look.space.xs
        height: width
        radius: width / 2
        color: "transparent"
        border.width: Look.stroke.ring
        border.color: Theme.onSurface
    }

    MouseArea {
        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        function at(x: real): real {
            return Math.max(0, Math.min(1, x / root.width));
        }
        onPressed: e => root.moved(at(e.x))
        onPositionChanged: e => {
            if (pressed)
                root.moved(at(e.x));
        }
        onReleased: root.released()
    }
}
