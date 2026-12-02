.pragma library

// Pure helpers for the room: grouping, words, glyphs. No QML, no
// colours (the design maps the role names returned here to Theme).

// The entities of one kind, in the service's order.
function ofKind(info, kind) {
    return (info?.entities ?? []).filter(e => e.kind === kind);
}

function has(info, kind) {
    return (info?.entities ?? []).some(e => e.kind === kind);
}

// "21°" (rounded) or, with `tenths`, "21.4°".
function degrees(v, tenths) {
    if (v === null || v === undefined || isNaN(v))
        return "";
    return (tenths ? (Math.round(v * 10) / 10).toFixed(1).replace(/\.0$/, "") : Math.round(v)) + "°";
}

function percent(v) {
    return v === null || v === undefined ? "" : Math.round(v) + " %";
}

// "182 W", "1.2 kW", "1.9 kWh".
function power(v, unit) {
    if (v === null || v === undefined)
        return "";
    const u = unit ?? "W";
    if (u === "W" && Math.abs(v) >= 1000)
        return (Math.round(v / 100) / 10) + " kW";
    return (Math.abs(v) >= 100 ? Math.round(v) : Math.round(v * 10) / 10) + " " + u;
}

function isOn(e) {
    return e?.available !== false && e?.state === "on";
}

// A colour temperature in words.
function kelvinWord(k) {
    if (!k)
        return "";
    return k < 3500 ? "Warm" : k < 5000 ? "Neutral" : "Cool";
}

// A light's sub-line: "Aurora · 70 %", "Warm · 45 %", "Off".
function lightSub(e) {
    if (e?.available === false)
        return "Unavailable";
    if (!isOn(e))
        return "Off";
    const parts = [];
    if (e.effect && e.effect !== "None" && e.effect !== "none")
        parts.push(e.effect);
    else if (e.color === null && e.kelvin)
        parts.push(kelvinWord(e.kelvin));
    if (e.dimmable && e.brightness !== null && e.brightness !== undefined)
        parts.push(percent(e.brightness));
    return parts.length > 0 ? parts.join(" · ") : "On";
}

// A Material Symbols glyph for a light, by its name.
function lightGlyph(e) {
    const n = (e?.name ?? "").toLowerCase();
    if (/desk/.test(n))
        return "desk";
    if (/strip|led|lumehub|bar/.test(n))
        return "fluorescent";
    if (/lamp|floor/.test(n))
        return "floor_lamp";
    if (/ceiling|spot/.test(n))
        return "light";
    return "lightbulb";
}

// The palette role a light without an rgb colour is drawn in.
function lightRole(e) {
    if (e?.kelvin)
        return e.kelvin < 3500 ? "yellow" : e.kelvin < 5000 ? "peach" : "sky";
    return "yellow";
}

// HVAC modes: glyph and word.
function hvacGlyph(m) {
    return ({
            heat: "local_fire_department",
            cool: "ac_unit",
            heat_cool: "autorenew",
            auto: "autorenew",
            dry: "water_drop",
            fan_only: "mode_fan",
            off: "power_settings_new"
        })[m] ?? "thermostat";
}

function hvacWord(m) {
    return ({
            heat: "Heat",
            cool: "Cool",
            heat_cool: "Heat/Cool",
            auto: "Auto",
            dry: "Dry",
            fan_only: "Fan",
            off: "Off"
        })[m] ?? (m ?? "");
}

// The climate's glyph (its mode) and palette role.
function climateGlyph(e) {
    return e?.state === "cool" ? "ac_unit" : e?.state === "off" ? "thermostat" : "heat";
}

function climateRole(e) {
    return e?.state === "cool" ? "sky" : e?.state === "off" ? "" : "peach";
}

// "Heating · now 21.4°".
function climateSub(e) {
    const a = e?.action ?? "";
    const word = a !== "" ? a.charAt(0).toUpperCase() + a.slice(1) : hvacWord(e?.state);
    const now = degrees(e?.value, true);
    return now !== "" ? word + " · now " + now : word;
}

// The climate line of the compact widget: "Heating to".
function climateTo(e) {
    const a = e?.action ?? "";
    if (a === "heating")
        return "Heating to";
    if (a === "cooling")
        return "Cooling to";
    if (e?.state === "off")
        return "Off";
    return "Target";
}

// The next target by `dir` steps, within min..max.
function stepTarget(e, dir) {
    const step = e?.step ?? 0.5;
    const t = (e?.target ?? e?.value ?? 20) + dir * step;
    const lo = e?.min ?? -Infinity;
    const hi = e?.max ?? Infinity;
    return Math.round(Math.min(hi, Math.max(lo, t)) * 100) / 100;
}

// "#rrggbb" -> [r, g, b] 0..1.
function rgb(hex) {
    const m = /^#?([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(hex ?? "");
    return m ? [parseInt(m[1], 16) / 255, parseInt(m[2], 16) / 255, parseInt(m[3], 16) / 255] : null;
}

// Two colours close enough to count as the same swatch.
function near(a, b) {
    const x = rgb(a), y = rgb(b);
    if (!x || !y)
        return false;
    return Math.abs(x[0] - y[0]) + Math.abs(x[1] - y[1]) + Math.abs(x[2] - y[2]) < 0.18;
}

// A select's label: "LumeHub scene" from "LumeHub scene" (as named in HA).
function selectLabel(e) {
    return e?.name ?? "";
}

// "2 of 3 on".
function lightsOn(info) {
    return (info?.lights_on ?? 0) + " of " + (info?.lights ?? 0) + " on";
}

// The rows with a switch: switches, fans, covers. Media players are left
// out: a switch would turn the player off, not pause it.
function toggles(info) {
    return (info?.entities ?? []).filter(e => ["switch", "fan", "cover"].includes(e.kind));
}

// A row's sub-line with its plug's reading: "Off · 0 W", "On · 8 W".
function withPower(sub, e) {
    const w = e?.power;
    return w === null || w === undefined ? sub : sub + " · " + power(w, "W");
}

// --- Rooms ---------------------------------------------------

// Every room with something to show, the computer's first (an older
// service sends none: then just the computer's room).
function rooms(info) {
    const r = info?.rooms ?? [];
    if (r.length > 0 || !info?.area)
        return r;
    return [
        {
            area: info.area,
            here: true,
            link: info.link,
            entities: info.entities ?? [],
            facts: info.facts ?? {},
            lights: info.lights ?? 0,
            lights_on: info.lights_on ?? 0
        }
    ];
}

function roomOf(info, id) {
    return rooms(info).find(r => r.area.id === id) ?? null;
}

// The computer's room's id ("" without one).
function hereId(info) {
    return info?.area?.id ?? "";
}

// `info` looked at as another room (its entities, facts, counts, link):
// what the popout, the widget and the overview's room page are given. ""
// or the computer's room: `info` itself.
function roomView(info, id) {
    if (!info || id === "" || id === hereId(info))
        return info;
    const r = roomOf(info, id);
    if (r === null)
        return info;
    return Object.assign({}, info, {
        area: r.area,
        link: r.link,
        entities: r.entities,
        facts: r.facts,
        lights: r.lights,
        lights_on: r.lights_on,
        here: false
    });
}

// HA's area icons (mdi) to Material Symbols, else by the name.
const MDI = {
    "sofa": "weekend",
    "sofa-outline": "weekend",
    "television": "tv",
    "bed": "bed",
    "bed-king": "bed",
    "bed-outline": "bed",
    "stove": "kitchen",
    "fridge": "kitchen",
    "silverware-fork-knife": "restaurant",
    "bathtub": "bathtub",
    "shower": "shower",
    "toilet": "wc",
    "desk": "desk",
    "laptop": "computer",
    "monitor": "computer",
    "office-building": "business",
    "garage": "garage",
    "car": "garage",
    "flower": "yard",
    "tree": "park",
    "baby-carriage": "child_care",
    "teddy-bear": "toys",
    "washing-machine": "local_laundry_service",
    "stairs": "stairs",
    "door": "door_front",
    "home": "home",
    "sofa-single": "chair",
    "dumbbell": "fitness_center",
    "gamepad-variant": "sports_esports",
    "bookshelf": "shelves",
    "tools": "construction",
    "balcony": "balcony",
    "pool": "pool"
};
const WORDS = [[/office|study|desk|work/, "desk"], [/living|lounge|family/, "weekend"], [/bed|sleep|guest/, "bed"], [/kitchen/, "kitchen"], [/dining/, "restaurant"], [/bath|shower/, "bathtub"], [/toilet|wc/, "wc"], [/garage|car/, "garage"], [/garden|yard|terrace|patio/, "yard"], [/balcony/, "balcony"], [/hall|corridor|entr|foyer/, "door_front"], [/stair/, "stairs"], [/kid|child|nursery/, "child_care"], [/laundry|utility/, "local_laundry_service"], [/gym|fitness/, "fitness_center"], [/game/, "sports_esports"], [/basement|cellar|attic|storage/, "inventory_2"]];

function roomGlyph(area) {
    const mdi = (area?.icon ?? "").replace(/^mdi:/, "");
    if (MDI[mdi])
        return MDI[mdi];
    const n = (area?.name ?? "").toLowerCase();
    for (const [re, g] of WORDS) {
        if (re.test(n))
            return g;
    }
    return "meeting_room";
}

// The menu's line for a room: "21.8° · 2 on", "19.6°", "1 on", "".
function roomSummary(r) {
    const parts = [];
    if (r?.facts?.temperature)
        parts.push(degrees(r.facts.temperature.value, true));
    if ((r?.lights_on ?? 0) > 0)
        parts.push(r.lights_on + " on");
    return parts.join(" · ");
}

// The lights line of a room card: "2 of 3 lights on", "Lights off", "".
function lightsLine(r) {
    const n = r?.lights ?? 0;
    if (n === 0)
        return "";
    return (r.lights_on ?? 0) > 0 ? r.lights_on + " of " + n + " lights on" : "Lights off";
}

// Whether a room has anything to press (a card without it has no switch).
function hasControls(r) {
    return (r?.entities ?? []).some(e => ["light", "climate", "select", "scene", "switch", "fan", "cover"].includes(e.kind));
}

// The key states of a room card besides lights and facts: climates,
// covers, switches and fans, at most `max`.
function keyStates(r, max) {
    return (r?.entities ?? []).filter(e => ["climate", "cover", "switch", "fan", "select"].includes(e.kind)).slice(0, max);
}

// "Alice home · Anna away" style, short: names of who is home.
function peopleLine(people) {
    const home = (people ?? []).filter(p => p.home);
    const away = (people ?? []).filter(p => !p.home);
    if ((people ?? []).length === 0)
        return "";
    if (home.length === 0)
        return "Nobody home";
    return home.map(p => p.name).join(", ") + " home" + (away.length > 0 ? " · " + away.length + " away" : "");
}

// "Good morning" … by the hour.
function greeting(hour) {
    return hour < 5 ? "Good night" : hour < 12 ? "Good morning" : hour < 18 ? "Good afternoon" : "Good evening";
}

// A select or a cover in words for a card: "Evening glow", "40 % open".
function stateWord(e) {
    if (e?.available === false)
        return "Unavailable";
    if (e.kind === "climate")
        return climateTo(e) + (e.target !== null && e.target !== undefined ? " " + degrees(e.target, true) : "");
    const s = e?.state ?? "";
    return s.charAt(0).toUpperCase() + s.slice(1);
}

// Sensors of a room for the room page's list (temperature, humidity, power).
function sensors(info) {
    return (info?.entities ?? []).filter(e => ["temperature", "humidity", "power"].includes(e.kind));
}
