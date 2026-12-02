use super::*;
use crate::config::{parse_home_toml, parse_spectra_toml};
use spectra_accounts::{Source as From, Stored};

fn app(name: &str, url: &str) -> Stored {
    let mut fields = Fields::new();
    fields.insert("url".into(), url.into());
    Stored {
        name: name.into(),
        kind: KIND.into(),
        adopted: false,
        fields,
    }
}

#[test]
fn the_config_account_is_locked_app_ones_follow() {
    let c = parse_home_toml("url = \"https://ha.example\"\nname = \"flat\"\n").unwrap();
    let mut s = Store::default();
    s.add(app("cabin", "https://cabin.example")).unwrap();
    let m = merged(&c, &s);
    assert_eq!(m.len(), 2);
    assert_eq!((m[0].name.as_str(), m[0].source), ("flat", From::Config));
    assert!(m[0].is_locked("url") && m[0].is_locked("name"));
    assert!(!m[0].is_locked("token_file"));
    assert_eq!(m[1].source, From::App);
    // The first one runs.
    let e = effective(&c, &s);
    assert_eq!(e.name, "flat");
    assert_eq!(e.url.as_deref(), Some("https://ha.example"));
    assert_eq!(auth_of(&m[0]), "browser");
}

#[test]
fn no_url_no_config_account() {
    let c = parse_home_toml("area = \"office\"\n").unwrap();
    assert!(declared(&c).is_empty());
    let mut s = Store::default();
    s.add(app("cabin", "https://cabin.example")).unwrap();
    let e = effective(&c, &s);
    assert_eq!(e.name, "cabin");
    assert_eq!(e.url.as_deref(), Some("https://cabin.example"));
    assert_eq!(e.area.as_deref(), Some("office"), "looks stay the config's");
}

#[test]
fn a_token_file_or_command_goes_along() {
    let c = parse_spectra_toml(
        "[home]\nenable = true\nurl = \"https://ha.example\"\ntoken_command = \"pass ha\"\n",
    )
    .unwrap();
    let m = merged(&c, &Store::default());
    assert!(m[0].is_locked("token_command"));
    assert_eq!(auth_of(&m[0]), "file");
    let e = effective(&c, &Store::default());
    assert_eq!(e.token_command.as_deref(), Some("pass ha"));
}

#[test]
fn app_accounts_turn_it_on_unless_the_config_says() {
    let mut s = Store::default();
    s.add(app("cabin", "https://cabin.example")).unwrap();
    assert!(effective(&Config::default(), &s).enable);
    assert!(effective(&parse_spectra_toml("[home]\narea = \"x\"\n").unwrap(), &s).enable);
    let off = parse_spectra_toml("[home]\nenable = false\n").unwrap();
    assert!(!effective(&off, &s).enable);
    let off = parse_home_toml("enable = false\n").unwrap();
    assert!(!effective(&off, &s).enable);
    assert!(!effective(&Config::default(), &Store::default()).enable);
}

#[test]
fn a_bad_app_account_is_skipped() {
    let mut s = Store::default();
    s.add(app("plain", "http://ha.example")).unwrap();
    s.add(app("good", "https://ha.example")).unwrap();
    let e = effective(&Config::default(), &s);
    assert_eq!(e.name, "good");
    let mut s = Store::default();
    s.add(app("plain", "http://ha.example")).unwrap();
    assert_eq!(effective(&Config::default(), &s).url, None);
}

#[test]
fn effective_in_reads_the_state_dir() {
    let t = tempfile::tempdir().unwrap();
    let mut s = Store::default();
    s.add(app("cabin", "https://cabin.example")).unwrap();
    store::save(&file(t.path()), &s).unwrap();
    let e = effective_in(&Config::default(), Some(t.path()));
    assert!(e.enable && e.url.is_some());
    assert_eq!(effective_in(&Config::default(), None).url, None);
}

#[test]
fn managed_by_names_the_file() {
    assert_eq!(managed_by(&Source::App("/x/home.toml".into())), "home.toml");
    assert_eq!(
        managed_by(&Source::Spectra("/x/c.toml".into())),
        "config.toml"
    );
}
