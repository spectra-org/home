import QtQuick
import "../../../../core"
import "../../../../modules/home/home.js" as H
import "../.."
import "../../blocks"
import ".."

// Any colour (the palette button): a hue track and a saturation
// track (full value; brightness is the light's slider). Releasing a track
// applies the colour.
//   current: the light's "#rrggbb" (the start)
//   picked(hex)
Column {
    id: root

    property var current: null
    property real hue: 0
    property real sat: 1

    signal picked(string hex)

    spacing: Look.space.sm

    function load(): void {
        if (!H.rgb(current))
            return;
        const col = Qt.lighter(current, 1);
        hue = Math.max(0, col.hsvHue);
        sat = col.hsvSaturation;
    }
    onCurrentChanged: load()
    Component.onCompleted: load()

    readonly property string hex: Qt.hsva(hue, sat, 1, 1).toString()

    HomeHueTrack {
        width: root.width
        stops: [0, 1, 2, 3, 4, 5, 6].map(i => Qt.hsva(i / 6 % 1, 1, 1, 1))
        value: root.hue
        onMoved: v => root.hue = v
        onReleased: root.picked(root.hex)
        Accessible.name: "Hue"
    }
    HomeHueTrack {
        width: root.width
        stops: [Qt.hsva(root.hue, 0, 1, 1), Qt.hsva(root.hue, 1, 1, 1)]
        value: root.sat
        onMoved: v => root.sat = v
        onReleased: root.picked(root.hex)
        Accessible.name: "Saturation"
    }
}
