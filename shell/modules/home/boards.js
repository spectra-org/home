.pragma library
.import "home.js" as H

// Pure helpers for the dashboards: the
// dashboards in `state.home.dashboards`, the generated Lights page, the
// tiles' glyphs and words, the masonry columns. No QML, no colours.

// The generated pages' ids (the HA dashboards use their url path).
const LIGHTS = "spectra:lights";

function boards(info) {
    return info?.dashboards ?? [];
}

function boardOf(info, id) {
    return boards(info).find(d => d.id === id) ?? null;
}

// Whether `id` is something the window can show ("" = none).
function exists(info, id) {
    return id === LIGHTS ? lightRooms(info).length > 0 : boardOf(info, id) !== null;
}

// A dashboard's entity by id (a card naming one HA doesn't have: null).
function entityOf(board, id) {
    return (board?.entities ?? []).find(e => e.id === id) ?? null;
}

// The Lights page (generated): every room with a light, the computer's
// first (H.rooms' order); each with its lights and its selects (LumeHub's
// scene select ends the block).
function lightRooms(info) {
    return H.rooms(info).filter(r => (r.lights ?? 0) > 0).map(r => ({
                room: r,
                lights: (r.entities ?? []).filter(e => e.kind === "light"),
                selects: (r.entities ?? []).filter(e => e.kind === "select")
            }));
}

// "6 of 13 on", "All off".
function lightsCount(info) {
    const h = info?.house ?? {};
    return (h.lights_on ?? 0) > 0 ? h.lights_on + " of " + (h.lights ?? 0) + " on" : "All off";
}

// HA's mdi icons to Material Symbols (dashboards, headings, cards).
const MDI = {
    "flower": "local_florist",
    "flower-outline": "local_florist",
    "music": "music_note",
    "music-note": "music_note",
    "speaker": "speaker",
    "speaker-multiple": "speaker_group",
    "lightbulb": "lightbulb",
    "lightbulb-group": "lightbulb",
    "lightning-bolt": "bolt",
    "flash": "bolt",
    "home": "home",
    "home-outline": "home",
    "view-dashboard": "dashboard",
    "sprinkler": "sprinkler",
    "sprinkler-variant": "sprinkler",
    "water": "water_drop",
    "water-outline": "water_drop",
    "grass": "grass",
    "sprout": "potted_plant",
    "leaf": "eco",
    "thermometer": "thermostat",
    "weather-partly-cloudy": "partly_cloudy_day",
    "weather-sunny": "sunny",
    "weather-night": "bedtime",
    "television": "tv",
    "fan": "mode_fan",
    "power-plug": "power",
    "power-socket-eu": "power",
    "lock": "lock",
    "door": "door_front",
    "window-shutter": "blinds",
    "blinds": "blinds",
    "robot-vacuum": "vacuum",
    "car": "directions_car",
    "map": "map",
    "camera": "videocam",
    "shield-home": "security",
    "cog": "settings",
    "chart-line": "monitoring",
    "calendar": "calendar_month",
    "account": "person",
    "account-group": "group",
    "play": "play_arrow",
    "radio": "radio",
    "spotify": "music_note",
    "sofa": "weekend",
    "bed": "bed",
    "desk": "desk",
    "silverware-fork-knife": "restaurant",
    "fire": "local_fire_department",
    "snowflake": "ac_unit",
    "battery": "battery_full",
    "solar-power": "solar_power",
    "valve": "valve",
    "pipe-valve": "valve",
    "weather-rainy": "rainy",
    "weather-pouring": "rainy",
    "weather-cloudy": "cloud",
    "weather-snowy": "weather_snowy",
    "weather-lightning": "thunderstorm",
    "weather-windy": "air",
    "weather-fog": "foggy",
    "weather-sunset": "wb_twilight",
    "alert": "warning",
    "alert-circle": "error",
    "check": "check",
    "check-circle": "check_circle",
    "information": "info",
    "clock": "schedule",
    "timer": "timer",
    "watering-can": "water_drop",
    "tree": "park",
    "pine-tree": "park",
    "flower-tulip": "local_florist",
    "water-percent": "humidity_percentage",
    "gauge": "speed",
    "router-wireless": "router",
    "wifi": "wifi",
    "power": "power_settings_new",
    "robot-mower": "grass",
    "car-battery": "battery_full",
    "trash-can": "delete",
    "washing-machine": "local_laundry_service"
};

// mdi names not in MDI, by a word in them (template cards name
// any icon).
const WORDS = [["weather", "partly_cloudy_day"], ["water", "water_drop"], ["thermometer", "thermostat"], ["lightbulb", "lightbulb"], ["lamp", "lightbulb"], ["music", "music_note"], ["speaker", "speaker"], ["flower", "local_florist"], ["leaf", "eco"], ["battery", "battery_full"], ["door", "door_front"], ["window", "window"], ["fan", "mode_fan"], ["power", "power"], ["lock", "lock"], ["home", "home"], ["alert", "warning"], ["sun", "sunny"], ["moon", "bedtime"], ["account", "person"], ["car", "directions_car"]];

// An mdi icon as a Material Symbols glyph, else `fallback`.
function glyph(icon, fallback) {
    const name = (icon ?? "").replace(/^mdi:/, "");
    const g = MDI[name];
    if (g !== undefined)
        return g;
    const w = name !== "" ? WORDS.find(([k]) => name.includes(k)) : undefined;
    return w ? w[1] : fallback;
}

// A dashboard's glyph in the sidebar.
function boardGlyph(d) {
    return glyph(d?.icon, "dashboard");
}

const DOMAINS = {
    light: "lightbulb",
    switch: "power",
    input_boolean: "toggle_on",
    fan: "mode_fan",
    cover: "blinds",
    valve: "valve",
    climate: "thermostat",
    media_player: "speaker",
    scene: "palette",
    script: "play_circle",
    lock: "lock",
    person: "person",
    binary_sensor: "sensors",
    select: "list",
    input_select: "list",
    button: "radio_button_checked",
    weather: "partly_cloudy_day",
    vacuum: "vacuum",
    camera: "videocam"
};
const CLASSES = {
    temperature: "thermostat",
    humidity: "humidity_percentage",
    moisture: "water_drop",
    power: "bolt",
    energy: "bolt",
    battery: "battery_full",
    illuminance: "light_mode",
    door: "door_front",
    window: "window",
    motion: "directions_run",
    occupancy: "sensor_occupied"
};

function domain(id) {
    return (id ?? "").split(".")[0];
}

// A tile's glyph: the card's icon, else by kind or domain.
function tileGlyph(card, e) {
    const fall = e?.kind === "light" ? H.lightGlyph(e) : CLASSES[e?.kind] ?? DOMAINS[domain(card?.entity)] ?? "sensors";
    return glyph(card?.icon, fall);
}

// Whether a click toggles it (and its glyph lights up while on).
function toggles(id) {
    return ["light", "switch", "input_boolean", "fan", "cover", "valve", "scene", "script"].includes(domain(id));
}

function isOn(e) {
    return e?.available !== false && ["on", "open", "opening", "playing", "heat", "cool", "home"].includes(e?.state);
}

// A tile's state line: "On · 40 %", "34 %", "8.2 °C", "Off", "Unavailable".
function tileState(e) {
    if (!e || e.available === false)
        return "Unavailable";
    if (e.kind === "light")
        return isOn(e) && e.brightness ? "On · " + H.percent(e.brightness) : H.lightSub(e);
    if (e.kind === "climate")
        return H.stateWord(e);
    if (e.value !== null && e.value !== undefined && !isNaN(e.value)) {
        const v = Math.round(e.value * 10) / 10;
        return e.unit ? v + (e.unit === "%" ? " %" : " " + e.unit) : String(v);
    }
    return H.stateWord(e);
}

// A player's line: "Khruangbin · Maria También", "Idle", "Off".
function mediaLine(e) {
    if (!e || e.available === false)
        return "Unavailable";
    const m = e.media ?? {};
    const parts = [m.artist, m.title].filter(x => x);
    if (parts.length > 0 && ["playing", "paused"].includes(e.state))
        return parts.join(" · ");
    return H.stateWord(e);
}

// HA's card type as a name: "custom:mushroom-template-card" → "Template card".
function cardName(t) {
    const s = (t ?? "card").replace(/^custom:/, "").replace(/^mushroom-/, "").replace(/-/g, " ");
    return s.charAt(0).toUpperCase() + s.slice(1);
}

// Rough height of a block in tile rows (for the masonry columns).
function weight(section) {
    let n = section.title ? 1 : 0;
    let half = 0;
    for (const c of section.cards ?? []) {
        if (["tile", "template", "unsupported"].includes(c.kind) && !c.wide) {
            half += 1;
            continue;
        }
        n += Math.ceil(half / 2);
        half = 0;
        n += c.kind === "heading" ? 0.5 : c.kind === "light" || c.kind === "thermostat" ? 1.5 : c.kind === "media" ? (c.wide ? 1.5 : 0.7) : 1;
    }
    return n + Math.ceil(half / 2);
}

// Masonry: blocks into `cols` columns, each to the shortest so far (HA's
// own way); gives a list of index lists.
function columns(sections, cols) {
    const out = [];
    const h = [];
    for (let i = 0; i < cols; i++) {
        out.push([]);
        h.push(0);
    }
    (sections ?? []).forEach((s, i) => {
        let k = 0;
        for (let j = 1; j < cols; j++) {
            if (h[j] < h[k] - 0.01)
                k = j;
        }
        out[k].push(i);
        h[k] += weight(s) + 0.5;
    });
    return out;
}
