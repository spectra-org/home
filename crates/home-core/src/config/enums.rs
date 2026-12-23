//! The config's choice enums, each a fixed set of strings.

use serde::Deserialize;

macro_rules! str_enum {
    ($(#[$m:meta])* $name:ident { $($v:ident => $s:literal),+ $(,)? } default $d:ident) => {
        $(#[$m])*
        #[derive(Deserialize, serde::Serialize, schemars::JsonSchema, Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name {
            $(
                #[serde(rename = $s)]
                $v,
            )+
        }
        impl $name {
            pub fn as_str(self) -> &'static str {
                match self { $(Self::$v => $s,)+ }
            }
        }
        impl Default for $name {
            fn default() -> Self {
                Self::$d
            }
        }
    };
}

str_enum!(
    /// The bar entry: a room chip or the glyph only.
    BarLook { Chip => "chip", Glyph => "glyph" } default Chip
);
str_enum!(
    /// What opens the popout from the bar entry.
    Open { Hover => "hover", Click => "click" } default Hover
);
str_enum!(
    /// The widget's corner on its monitor (docked: the edge of that corner).
    Position {
        TopLeft => "top-left", TopRight => "top-right", BottomLeft => "bottom-left",
        BottomRight => "bottom-right", Center => "center"
    } default BottomLeft
);
str_enum!(
    /// Whether the widget moves away when its spot is covered.
    Follow { Covered => "covered", Busy => "busy", Off => "off" } default Covered
);
str_enum!(
    /// A desktop widget or a section of the dock column.
    Place { Float => "float", Dock => "dock" } default Float
);
str_enum!(
    /// A docked widget's shape: full height or as tall as its
    /// content.
    DockLook { Panel => "panel", Card => "card" } default Panel
);
str_enum!(
    /// Compact (chips per light) or full (every light with its slider).
    WidgetLook { Compact => "compact", Full => "full" } default Compact
);
str_enum!(
    /// While the mode is on: the bar entry and the widget stay (`shown`) or
    /// are hidden.
    Privacy { Shown => "shown", Hidden => "hidden" } default Shown
);
str_enum!(
    /// Where the home overview opens: an app window, a big panel over the
    /// desktop, or a drawer out of the right edge.
    OverviewPlace { Panel => "panel", Window => "window", Drawer => "drawer" } default Window
);
str_enum!(
    /// How the overview's window is placed (like music's `window`): opened
    /// floating and centred, tiled by Hyprland, or left to your rules.
    WindowMode { Float => "float", Tile => "tile", Rules => "rules" } default Float
);
