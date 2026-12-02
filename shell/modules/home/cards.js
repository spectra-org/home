.pragma library

// Pure helpers for the dashboards' layout and card colours:
// HA's colour names onto the scheme's palette roles, a card's
// width in a block (HA's 12-unit grid), the sections view's columns. No
// QML, no colours.

// HA's colour names (mushroom's icon_color, tile colours) to palette roles.
const NAMES = {
    "red": "red",
    "pink": "pink",
    "purple": "mauve",
    "deep-purple": "mauve",
    "indigo": "blue",
    "blue": "blue",
    "light-blue": "sky",
    "cyan": "sky",
    "teal": "teal",
    "green": "green",
    "light-green": "green",
    "lime": "green",
    "yellow": "yellow",
    "amber": "yellow",
    "orange": "peach",
    "deep-orange": "peach",
    "brown": "peach",
    "primary": "primary",
    "accent": "tertiary",
    "state": "primary"
};

// The palette roles' hues (Catppuccin's, near enough for any scheme).
const HUES = [["red", 350], ["peach", 23], ["yellow", 40], ["green", 105], ["teal", 170], ["sky", 190], ["blue", 220], ["mauve", 267], ["pink", 316]];

function rgbOf(s) {
    let m = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})/i.exec(s);
    if (m)
        return [parseInt(m[1], 16), parseInt(m[2], 16), parseInt(m[3], 16)];
    m = /^#([0-9a-f])([0-9a-f])([0-9a-f])$/i.exec(s);
    if (m)
        return [parseInt(m[1] + m[1], 16), parseInt(m[2] + m[2], 16), parseInt(m[3] + m[3], 16)];
    m = /^rgba?\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)/i.exec(s);
    return m ? [+m[1], +m[2], +m[3]] : null;
}

// A colour as the nearest palette role by hue ("" for greys).
function hueRole(rgb) {
    const [r, g, b] = rgb.map(x => x / 255);
    const max = Math.max(r, g, b), min = Math.min(r, g, b);
    const d = max - min;
    if (max === 0 || d / max < 0.2 || max < 0.15)
        return "";
    let h = max === r ? ((g - b) / d) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
    h = (h * 60 + 360) % 360;
    let best = "", dist = 999;
    for (const [role, hue] of HUES) {
        const x = Math.min(Math.abs(h - hue), 360 - Math.abs(h - hue));
        if (x < dist) {
            dist = x;
            best = role;
        }
    }
    return best;
}

// HA's colour ("amber", "#ff8800", "rgb(…)", "disabled", "") as a palette
// role name ("" = none: the quiet look).
function colorRole(c) {
    const s = String(c ?? "").trim().toLowerCase();
    if (s === "" || s === "disabled" || s === "none")
        return "";
    if (NAMES[s] !== undefined)
        return NAMES[s];
    const rgb = rgbOf(s);
    return rgb ? hueRole(rgb) : "";
}

// A card's width in its block, of 12: HA's grid_options in a sections
// view, else by kind (tiles, template cards and placeholders half, the
// rest whole).
function units(card, sections) {
    if (sections && (card?.columns ?? 0) > 0)
        return Math.min(12, card.columns);
    const half = ["tile", "template", "unsupported"].includes(card?.kind) && !card?.wide;
    return half ? 6 : 12;
}

// A card's pixel width for `u` units of a block `width` wide with `gap`
// between cards; never under `least` (then twice the units, up to 12).
function unitWidth(u, width, gap, least) {
    let n = u;
    let w = n / 12 * (width + gap) - gap;
    while (w < least && n < 12) {
        n = Math.min(12, n * 2);
        w = n / 12 * (width + gap) - gap;
    }
    return Math.floor(w);
}

// The columns of a view: as many as fit at `least` px, at most
// `maxColumns` and the blocks' spans together, each at most `most` px.
// Gives {cols, colW, width} (width: the grid's, centred in the page).
function grid(width, gap, least, most, maxColumns, spans) {
    const fit = Math.max(1, Math.floor((width + gap) / (least + gap)));
    const total = (spans ?? []).reduce((a, s) => a + Math.max(1, s ?? 1), 0);
    const cols = Math.max(1, Math.min(fit, maxColumns > 0 ? maxColumns : 4, Math.max(1, total)));
    const colW = Math.floor(Math.min(most, (width - (cols - 1) * gap) / cols));
    return {
        cols: cols,
        colW: colW,
        width: cols * colW + (cols - 1) * gap
    };
}
