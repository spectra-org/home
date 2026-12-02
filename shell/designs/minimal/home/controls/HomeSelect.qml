import QtQuick
import "../../../../modules/home"
import ".."

// An HA select: a dropdown "<name>: <option>" (e.g. LumeHub's saved
// scenes); picking one sets it.
//   entity: the select HomeEntity
//   label: false: only the option (the compact look's header)
//   level: the pill's surface
HomeDropdown {
    id: root

    required property var entity
    property bool label: true

    icon: "theaters"
    level: "high"
    text: label ? entity.name + ": " + entity.state : entity.state
    options: (entity.options ?? []).filter(o => o !== "")
    current: entity.state
    onPicked: option => Home.act("select", root.entity.id, option)
}
