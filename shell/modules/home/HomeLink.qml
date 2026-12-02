pragma Singleton

import Quickshell
import QtQuick
import "../../core"

// The home service: the home module's own connection to `spectra-home`
// (ServiceLink), like MusicLink. The shell never starts the service (the
// daemon does); until one answers, `home` is null and nothing of home
// shows. Line JSON (docs/protocol.md). Data only.
//   home:   the last state's HomeInfo (null while not connected)
//   send(obj), connected
//   failed(entity, error): the service could not run an action
//   answered(msg): the answer to an accounts request (`home_done`)
//   openAsked(): open the overview (`open`, from `spectra-home open`)
Singleton {
    id: root

    readonly property bool connected: link.connected
    property var home: null

    signal failed(string entity, string error)
    // The answer to an accounts request: {req, ok, error}.
    signal answered(var msg)
    // `open`: `spectra-home open`, the "Spectra Home" launcher
    // entry, asks for the overview.
    signal openAsked

    function send(obj: var): void {
        link.send(obj);
    }

    ServiceLink {
        id: link
        app: "home"
        onLost: root.home = null
        onMessage: msg => {
            if (msg.type === "state") {
                root.home = msg.home ?? null;
            } else if (msg.type === "open") {
                root.openAsked();
            } else if (msg.type === "home_done") {
                root.answered(msg);
            } else if (msg.type === "home_failed") {
                console.warn("home: " + (msg.entity ?? "") + ": " + (msg.error ?? "failed"));
                root.failed(msg.entity ?? "", msg.error ?? "");
            } else if (msg.type === "bye") {
                root.home = null;
            }
        }
    }
}
