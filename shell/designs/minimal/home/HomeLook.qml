pragma Singleton

import Quickshell
import QtQuick
import "../../../core"
import ".."

// Home's sizes and colour picks, all from the Look scale and Theme
// roles: the room's cards, glyph discs, swatches and chips.
Singleton {
    id: root

    // A light or climate card: radius, padding (block, inline), gap.
    readonly property int cardRadius: Look.radiusNormal
    readonly property int cardPadY: Look.space.sm
    readonly property int cardPadX: Look.space.md
    readonly property int cardGap: Look.space.sm
    // The round glyph before a name (light, thermostat, switch).
    readonly property int glyph: Look.control.sm
    // The brightness track and the colour picker tracks.
    readonly property int track: Look.space.lg
    readonly property int swatch: Look.icon.lg
    // The value after the brightness slider, the target between − and +.
    readonly property int valueWidth: Look.control.sm
    readonly property int targetWidth: Look.control.lg
    // The room menu in the widget: at most this wide.
    readonly property int roomMenuWidth: popoutWidth
    // The overview: the panel at most this big and this
    // share of the screen, the drawer's width, the window's sidebar
    // and size, a room card's smallest width.
    readonly property var overviewSize: ({
            w: 1100,
            h: 720
        })
    readonly property real overviewShare: 0.8
    readonly property int drawerWidth: 460
    readonly property int sidebarWidth: 240
    readonly property var windowSize: ({
            w: 1280,
            h: 800
        })
    readonly property int roomCardMin: 300
    readonly property real scrim: 0.4
    // Dashboards: a tile's least height (HA's
    // tile card), a mini player's cover, the media card's cover, a column's
    // least width (blocks; also the Lights page's rooms).
    readonly property int tileMin: 2 * Look.control.lg + Look.space.xs
    readonly property int miniCover: Look.control.lg + Look.space.sm
    readonly property int mediaCover: 2 * Look.control.lg + Look.space.xxl
    readonly property int boardColumnMin: 300
    // A column's widest (a single section uses this much, centred),
    // a card's least width in a block (narrower grid_options widen), a mini
    // player row's cover.
    readonly property int boardColumnMax: 720
    readonly property int cardLeast: 3 * Look.control.lg
    readonly property int rowCover: Look.control.lg
    readonly property int volumeWidth: 5 * Look.control.md
    // The accounts page: its list, the facts' keys, narrow below.
    readonly property int accountList: 240
    readonly property int accountKey: 96
    readonly property int accountsNarrow: 600
    // The room dropdown on the account page (121).
    readonly property int areaPicker: 280
    // The popout's content width (the popout less its padding).
    readonly property int popoutWidth: Look.barPopoutMaxWidth - 2 * Look.padding

    // The six swatches: scheme palette roles.
    readonly property var swatches: [Theme.red, Theme.peach, Theme.yellow, Theme.green, Theme.blue, Theme.mauve]

    // A palette role's colour ("" = none: the quiet surface).
    function role(name: string): color {
        return name !== "" && Theme[name] !== undefined ? Theme[name] : Look.surfaceColor("high");
    }

    // A light's colour: its rgb while on, else its role (warm, cool).
    function lightColor(e: var, fallback: string): color {
        return e?.color ? e.color : role(fallback);
    }

    // The fill of a card (on) and its glyph's content colour.
    readonly property color card: Look.surfaceColor("high")
    readonly property color onGlyph: Theme.onPrimary
}
