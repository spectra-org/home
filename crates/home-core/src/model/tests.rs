use super::*;

#[test]
fn actions_read_the_shell_shapes() {
    let a: HomeAction =
        serde_json::from_str(r#"{"action":"brightness","entity":"light.desk","value":45}"#)
            .unwrap();
    assert_eq!(
        a,
        HomeAction::Brightness {
            entity: "light.desk".into(),
            value: 45
        }
    );
    let a: HomeAction = serde_json::from_str(r#"{"action":"toggle","entity":"light.x"}"#).unwrap();
    assert_eq!(a.entity(), "light.x");
    assert!(serde_json::from_str::<HomeAction>(r#"{"action":"explode","entity":"x"}"#).is_err());
}

#[test]
fn default_state_is_off() {
    let s = serde_json::to_string(&HomeInfo::default()).unwrap();
    assert!(s.starts_with(r#"{"enable":false,"status":"off""#), "{s}");
    assert!(
        s.contains(r#""bar":{"look":"chip","open":"hover","icon":"home"}"#),
        "{s}"
    );
}

#[test]
fn lights_action_has_an_area_or_the_whole_home() {
    let a: HomeAction =
        serde_json::from_str(r#"{"action":"lights","area":"office","on":false}"#).unwrap();
    assert_eq!(
        a,
        HomeAction::Lights {
            area: Some("office".into()),
            on: false
        }
    );
    assert_eq!(a.entity(), "office");
    let a: HomeAction = serde_json::from_str(r#"{"action":"lights","on":true}"#).unwrap();
    assert_eq!(a.entity(), "home");
}

#[test]
fn rooms_and_house_default_empty() {
    // An older service's state (no rooms, house, overview) still reads.
    let s = serde_json::to_value(HomeInfo::default()).unwrap();
    let mut old = s.as_object().unwrap().clone();
    old.remove("rooms");
    old.remove("house");
    old.remove("overview");
    let i: HomeInfo = serde_json::from_value(old.into()).unwrap();
    assert!(i.rooms.is_empty());
    assert_eq!(i.overview.place, "window");
    let r = serde_json::to_string(&HomeRoom::default()).unwrap();
    assert!(r.contains(r#""here":false"#), "{r}");
}

#[test]
fn media_actions_and_dashboards() {
    let a: HomeAction =
        serde_json::from_str(r#"{"action":"media","entity":"media_player.k","value":"next"}"#)
            .unwrap();
    assert_eq!(
        a,
        HomeAction::Media {
            entity: "media_player.k".into(),
            value: "next".into()
        }
    );
    let a: HomeAction =
        serde_json::from_str(r#"{"action":"volume","entity":"media_player.k","value":30}"#)
            .unwrap();
    assert_eq!(a.entity(), "media_player.k");
    // An older service's state (no dashboards) still reads.
    let s = serde_json::to_value(HomeInfo::default()).unwrap();
    let mut old = s.as_object().unwrap().clone();
    assert!(old.remove("dashboards").is_some());
    let i: HomeInfo = serde_json::from_value(old.into()).unwrap();
    assert!(i.dashboards.is_empty());
    let e = serde_json::to_string(&HomeEntity::default()).unwrap();
    assert!(e.contains(r#""media":null"#), "{e}");
    let c = serde_json::to_string(&HomeCard::default()).unwrap();
    assert!(c.starts_with(r#"{"kind":"""#), "{c}");
}
