pragma Singleton

import Quickshell
import Quickshell.Hyprland
import QtQuick
import "../../core"

// The one place where home reads Spectra's daemon: the monitor roles
// (main, comms, media), to resolve the widget's `monitor` and
// `follow_monitors` specs to screen names the way the daemon does for the
// weather widget: a role name selects that role's monitor, a
// `desc:<p>` spec a monitor whose description starts with <p>, anything
// else a monitor name. No match (or no daemon): the largest screen.
// Everything else of home talks to the home service (HomeLink).
Singleton {
    id: root

    readonly property var roles: Daemon.state?.roles ?? ({})

    // Largest screen by area (first on a tie).
    readonly property string largestScreen: {
        let best = null;
        for (const s of Quickshell.screens) {
            if (best === null || s.width * s.height > best.width * best.height)
                best = s;
        }
        return best?.name ?? "";
    }

    // Hyprland's description of a monitor ("<make> <model> <serial>"),
    // else the screen's model.
    function descriptionOf(name: string): string {
        const m = Hyprland.monitors.values.find(m => m.name === name);
        const d = m?.lastIpcObject?.description ?? "";
        if (d !== "")
            return d;
        return Quickshell.screens.find(s => s.name === name)?.model ?? "";
    }

    // Does `spec` select the screen `name`? A role with no monitor selects
    // nothing.
    function selects(spec: string, name: string): bool {
        if (spec === "main" || spec === "comms" || spec === "media")
            return (roles[spec] ?? null) === name;
        if (spec.startsWith("desc:"))
            return descriptionOf(name).startsWith(spec.slice(5));
        return spec === name;
    }

    // The screens `spec` selects, else the main role's, else the largest.
    function monitorsOf(spec: string): var {
        const names = Quickshell.screens.map(s => s.name);
        let out = names.filter(n => root.selects(spec, n));
        if (out.length === 0)
            out = names.filter(n => n === (root.roles.main ?? null));
        if (out.length === 0 && largestScreen !== "")
            out = [largestScreen];
        return out;
    }

    // The screens `specs` select, in spec order, each once (follow_monitors).
    function orderedOf(specs: var): var {
        const out = [];
        for (const spec of specs ?? []) {
            for (const s of Quickshell.screens) {
                if (root.selects(spec, s.name) && !out.includes(s.name))
                    out.push(s.name);
            }
        }
        return out;
    }
}
