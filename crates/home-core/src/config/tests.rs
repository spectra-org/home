use super::*;

fn parse(s: &str) -> anyhow::Result<Config> {
    parse_home_toml(s)
}

fn err(s: &str) -> String {
    format!("{:#}", parse(s).unwrap_err())
}

#[test]
fn defaults() {
    let c = Config::default();
    assert!(!c.enable);
    assert_eq!(c.name, "default");
    assert_eq!(c.bar.look, BarLook::Chip);
    assert_eq!(c.bar.open, Open::Hover);
    assert!(!c.widget.enable);
    assert_eq!(c.widget.place, Place::Float);
    assert_eq!(c.widget.look, WidgetLook::Compact);
    assert!(c.react.all().is_empty());
    assert_eq!(c.modes.sharing, Privacy::Shown);
    assert_eq!(key("default"), "home/default");
}

#[test]
fn full_file_parses() {
    let c = parse(
        r#"
url = "https://home.example.org"
area = "office"
token_file = "/run/secrets/ha"
[bar]
look = "glyph"
open = "click"
[widget]
enable = true
place = "dock"
position = "top-right"
look = "full"
[entities]
pin = ["sensor.pc_plug_power"]
hide = ["light.ceiling"]
order = ["light.lumehub"]
rename = { "light.lumehub" = "Strip" }
[react]
sharing = { on = "light.turn_on light.on_air color=red", off = "light.turn_off light.on_air" }
lock = { on = "light.turn_on area:office brightness_pct=10", off = "restore" }
gaming = { on = "select.select_option select.lumehub_scene Gaming", off = "restore" }
[modes]
sharing = "hidden"
"#,
    )
    .unwrap();
    assert!(c.enable, "home.toml: on by default");
    assert_eq!(c.widget.place, Place::Dock);
    assert_eq!(c.entities.rename["light.lumehub"], "Strip");
    assert_eq!(c.react.all().len(), 3);
    assert_eq!(c.react.all()[1].0, "locked");
    assert_eq!(c.modes.sharing, Privacy::Hidden);
}

#[test]
fn errors_name_the_key() {
    assert!(err("url = \"http://home.example.org\"").contains("home: url"));
    parse("url = \"http://homeassistant.local:8123\"").unwrap();
    parse("url = \"http://192.168.1.5:8123\"").unwrap();
    parse("url = \"http://[::1]:8123\"").unwrap();
    assert!(err("name = \"My Home\"").contains("name"));
    assert!(err("area = \" \"").contains("area"));
    assert!(err("[widget]\nsize = 50").contains("widget.size"));
    assert!(err("[widget]\nplace = \"dock\"\nposition = \"center\"").contains("center"));
    assert!(err("[entities]\npin = [\"Light X\"]").contains("entities.pin"));
    assert!(err("[react]\nlock = { on = \"restore\" }").contains("react.lock.on"));
    assert!(err("[react]\nlock = { off = \"restore\" }").contains("needs an on"));
    assert!(err("[react]\ngaming = { on = \"light\" }").contains("react.gaming.on"));
    assert!(err("[react]\nidle = { on = \"scene.x\" }").contains("idle"));
    assert!(err("colour = 1").contains("colour"));
}

#[test]
fn bar_icon_and_power_fact() {
    let c = Config::default();
    assert_eq!(c.bar.icon, "home");
    assert_eq!(c.facts.power, None);
    let c = parse("[bar]\nicon = \"emoji_objects\"\n[facts]\npower = \"sensor.pc_plug_power\"\n")
        .unwrap();
    assert_eq!(c.bar.icon, "emoji_objects");
    assert_eq!(c.facts.power.as_deref(), Some("sensor.pc_plug_power"));
    assert!(err("[bar]\nicon = \"Home Icon\"").contains("bar.icon"));
    assert!(err("[facts]\npower = \"plug\"").contains("facts.power"));
}

#[test]
fn overview_place_and_house_power() {
    let c = Config::default();
    assert_eq!(c.overview.place, OverviewPlace::Window);
    assert_eq!(c.overview.window, WindowMode::Float);
    assert!(!c.overview.scrim);
    assert_eq!(c.facts.house_power, None);
    let c =
        parse("[overview]\nplace = \"drawer\"\nwindow = \"tile\"\nscrim = true\n[facts]\nhouse_power = \"sensor.house_power\"\n")
            .unwrap();
    assert_eq!(c.overview.place.as_str(), "drawer");
    assert_eq!(c.overview.window.as_str(), "tile");
    assert!(c.overview.scrim);
    assert_eq!(c.facts.house_power.as_deref(), Some("sensor.house_power"));
    assert!(err("[overview]\nplace = \"sideways\"").contains("place"));
    assert!(err("[facts]\nhouse_power = \"x\"").contains("facts.house_power"));
}

#[test]
fn dashboards_on_by_default_hide_and_show() {
    let c = Config::default();
    assert!(c.dashboards.enable);
    assert!(c.dashboards.hide.is_empty() && c.dashboards.show.is_empty());
    let c = parse("[dashboards]\nenable = false\nhide = [\"map\"]\nshow = [\"Garden\"]\n").unwrap();
    assert!(!c.dashboards.enable);
    assert_eq!(c.dashboards.hide, ["map"]);
    assert!(c.dashboards.listed("Garden", "Garden", false));
    assert!(
        c.dashboards.listed("dashboard-garden", "garden", false),
        "title, any case"
    );
    assert!(
        !c.dashboards.listed("dashboard-x", "X", false),
        "hidden in HA"
    );
    assert!(!c.dashboards.listed("map", "Map", true), "hide wins");
    assert!(Config::default().dashboards.listed("music", "Music", true));
    assert!(err("[dashboards]\nhide = [\"\"]").contains("dashboards.hide"));
}
