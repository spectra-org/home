pragma Singleton

import Quickshell
import Quickshell.Hyprland
import Quickshell.Io
import QtQuick
import "../../core"
import "home.js" as H
import "boards.js" as B

// The home, data only: the home service's state (HomeLink) and the
// actions. Nothing of home shows unless the service answers, is on and
// connected to HA with a room (status "ok"); a mode can hide it (`hidden`).
//   info:       HomeInfo (crates/home-core/src/model/state.rs) or
//               null
//   fake:       gallery only: shown instead of the service's state
//   ok:         something to show (on, status ok)
//   barShown:   the bar entry shows
//   widgetOn(screen): the desktop widget (or its dock section) shows there
//   act(action, entity, value): toggle | turn_on | turn_off | brightness
//               (1-100) | color ("#rrggbb") | kelvin | effect | select |
//               target | hvac
//   lights(area, on): every light of a room ("" = the whole home)
//   setArea(id): the computer's room, kept in the app ("" = the config's)
//   rooms:      every room with something to show, the computer's first
//   overview: overviewOpen, overviewScreen, overviewRoom (""
//               = the grid of rooms), overviewPlace (window | panel |
//               drawer), overviewWindow (float | tile | rules),
//               openOverview(room), closeOverview(),
//               toggleOverview(), showRoom(id); spectra:home and
//               `qs ipc call home open|toggle|close`
//   accounts: available (on, the service answers: the overview
//               opens, on its Accounts page while not ok),
//               overviewAccounts, showAccounts(on); HomeAccounts
//   dashboards: overviewBoard (a dashboard's id,
//               B.LIGHTS for the generated Lights page, "" = none; the
//               window's sidebar), showBoard(id); media(entity, what):
//               play_pause | next | previous; act("volume", entity, %)
Singleton {
    id: root

    property var fake: null
    readonly property var info: fake ?? HomeLink.home
    readonly property bool ok: info !== null && info.enable === true && info.status === "ok"
    // The service answers and home is on: the overview opens (on its
    // Accounts page while not `ok`, to add or sign in an account).
    readonly property bool available: info !== null && info.enable === true
    readonly property bool barShown: ok && !info.hidden
    readonly property var widget: info?.widget ?? ({})
    readonly property var bar: info?.bar ?? ({
            look: "chip",
            open: "hover"
        })
    readonly property var rooms: H.rooms(info)

    // The widget's screens and the follow targets, resolved with Spectra's
    // roles (HomeHost).
    readonly property var monitors: HomeHost.monitorsOf(widget.monitor ?? "main")
    readonly property var followTargets: HomeHost.orderedOf(widget.follow_monitors ?? [])

    function widgetOn(screenName: string): bool {
        return ok && !info.hidden && (widget.enable ?? false) && monitors.includes(screenName);
    }

    function act(action: string, entity: string, value: var): void {
        if (fake !== null)
            return;
        const msg = {
            type: "home",
            action: action,
            entity: entity
        };
        if (value !== undefined && value !== null)
            msg.value = value;
        HomeLink.send(msg);
    }

    function lights(area: string, on: bool): void {
        if (fake !== null)
            return;
        const msg = {
            type: "home",
            action: "lights",
            on: on
        };
        if (area !== "")
            msg.area = area;
        HomeLink.send(msg);
    }

    // The computer's room, kept in the app (121); "" = back to the
    // config's `area`.
    function setArea(id: string): void {
        if (fake !== null)
            return;
        HomeLink.send({
            type: "area",
            area: id !== "" ? id : null
        });
    }

    function ofKind(i: var, kind: string): var {
        return H.ofKind(i, kind);
    }

    function openInHa(i: var): void {
        const link = i?.link ?? "";
        if (link !== "" && fake === null)
            AppScope.openUrl(link);
    }

    // --- Overview -------------------------------------------

    readonly property string overviewPlace: {
        const p = info?.overview?.place ?? "window";
        return ["panel", "window", "drawer"].includes(p) ? p : "window";
    }
    readonly property string overviewWindow: {
        const w = info?.overview?.window ?? "float";
        return ["float", "tile", "rules"].includes(w) ? w : "float";
    }
    property bool overviewOpen: false
    property string overviewScreen: ""
    property string overviewRoom: ""
    property string overviewBoard: ""
    // The overview shows the accounts page (its header's Accounts button).
    property bool overviewAccounts: false

    function openOverview(room: string): void {
        if (!available)
            return;
        overviewAccounts = false;
        overviewRoom = room ?? "";
        overviewBoard = "";
        overviewScreen = Hyprland.focusedMonitor?.name ?? Quickshell.screens[0]?.name ?? "";
        overviewOpen = true;
    }
    function closeOverview(): void {
        overviewOpen = false;
    }
    function toggleOverview(): void {
        if (overviewOpen)
            closeOverview();
        else
            openOverview("");
    }
    function showRoom(id: string): void {
        overviewBoard = "";
        overviewRoom = id;
    }
    function showBoard(id: string): void {
        overviewRoom = "";
        overviewBoard = id;
    }
    function media(entity: string, what: string): void {
        act("media", entity, what);
    }
    // The dashboard shown now: the service has HA
    // render its template cards only while a client shows it.
    readonly property string viewingBoard: overviewOpen && overviewBoard !== B.LIGHTS ? overviewBoard : ""
    function sendViewing(): void {
        if (fake === null && HomeLink.connected)
            HomeLink.send({
                type: "dashboard",
                id: viewingBoard !== "" ? viewingBoard : null
            });
    }
    onViewingBoardChanged: sendViewing()
    Connections {
        target: HomeLink
        function onConnectedChanged(): void {
            root.sendViewing();
        }
        // `spectra-home open` (the "Spectra Home" launcher entry).
        function onOpenAsked(): void {
            root.openOverview("");
        }
    }
    // A template card's `url` tap.
    function openUrl(url: string): void {
        if (url !== "" && fake === null)
            AppScope.openUrl(url);
    }
    // A dashboard gone (removed in HA, hidden by the config) leaves for the grid.
    readonly property var dashboards: info?.dashboards ?? []
    onDashboardsChanged: {
        if (overviewBoard !== "" && !B.exists(info, overviewBoard))
            overviewBoard = "";
    }
    // A room gone (removed in HA) leaves its page for the grid.
    onRoomsChanged: {
        if (overviewRoom !== "" && H.roomOf(info, overviewRoom) === null)
            overviewRoom = "";
    }
    function showAccounts(on: bool): void {
        overviewAccounts = on;
    }
    onAvailableChanged: {
        if (!available)
            overviewOpen = false;
    }

    GlobalShortcut {
        appid: "spectra"
        name: "home"
        description: "Toggle the home overview"
        onPressed: root.toggleOverview()
    }

    IpcHandler {
        target: "home"

        function toggle(): void {
            root.toggleOverview();
        }
        function open(): void {
            root.openOverview("");
        }
        function close(): void {
            root.closeOverview();
        }
    }
}
