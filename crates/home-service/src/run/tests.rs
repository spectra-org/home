//! The loop against a fake provider: the test holds the session's other
//! ends (commands in, updates out).

use std::sync::Mutex;

use serde_json::json;
use spectra_home_core::model::HomeAction;
use spectra_rt::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use spectra_secret::FakeStore;

use super::*;
use crate::provider::{Area, Device, EntityEntry, EntityState, Registries, ServiceCall, Session};

type Ends = (UnboundedReceiver<Command>, UnboundedSender<Update>);

#[derive(Default)]
struct Fake {
    refuse: bool,
    sessions: Mutex<Vec<Ends>>,
    tokens: Mutex<Vec<String>>,
}

impl HomeProvider for Fake {
    fn connect<'a>(
        &'a self,
        _url: &'a str,
        token: &'a str,
    ) -> spectra_rt::BoxFuture<'a, Result<Session, HomeError>> {
        Box::pin(async move {
            self.tokens.lock().unwrap().push(token.into());
            if self.refuse {
                return Err(HomeError::Auth("invalid".into()));
            }
            let (ctx, crx) = unbounded_channel();
            let (utx, urx) = unbounded_channel();
            self.sessions.lock().unwrap().push((crx, utx));
            Ok(Session {
                version: Some("2026.11".into()),
                updates: urx,
                commands: ctx,
            })
        })
    }
}

fn cfg(extra: &str) -> Config {
    spectra_home_core::config::parse_home_toml(&format!(
        "url = \"https://home.example.org\"\narea = \"office\"\n{extra}"
    ))
    .unwrap()
}

fn store(token: Option<&str>) -> Arc<dyn SecretStore> {
    let s = FakeStore::default();
    if let Some(t) = token {
        s.items
            .lock()
            .unwrap()
            .insert("home/default".into(), t.into());
    }
    Arc::new(s)
}

fn office() -> Registries {
    Registries {
        areas: vec![Area {
            id: "office".into(),
            name: "Office".into(),
            ..Default::default()
        }],
        devices: vec![Device {
            id: "d".into(),
            name: "LumeHub".into(),
            area_id: Some("office".into()),
        }],
        entities: vec![
            EntityEntry {
                entity_id: "light.lumehub".into(),
                device_id: Some("d".into()),
                ..Default::default()
            },
            EntityEntry {
                entity_id: "select.lumehub_scene".into(),
                device_id: Some("d".into()),
                ..Default::default()
            },
        ],
    }
}

fn st(id: &str, s: &str) -> EntityState {
    EntityState {
        entity_id: id.into(),
        state: s.into(),
        attributes: json!({"friendly_name": id}).as_object().unwrap().clone(),
    }
}

struct Run {
    fake: Arc<Fake>,
    inbox: UnboundedSender<Input>,
    out: watch::Receiver<HomeInfo>,
}

async fn start(cfg: Config, fake: Fake, token: Option<&str>) -> Run {
    let fake = Arc::new(fake);
    let (tx, rx) = unbounded_channel();
    let (otx, orx) = watch::channel(HomeInfo::default());
    let deps = Deps {
        provider: fake.clone(),
        secrets: store(token),
    };
    spectra_rt::spawn(run(cfg, deps, rx, otx));
    Run {
        fake,
        inbox: tx,
        out: orx,
    }
}

impl Run {
    async fn until(&mut self, f: impl Fn(&HomeInfo) -> bool) -> HomeInfo {
        for _ in 0..1000 {
            if f(&self.out.borrow()) {
                return self.out.borrow().clone();
            }
            spectra_rt::time::sleep(Duration::from_millis(10)).await;
        }
        panic!(
            "never: {:?} {:?}",
            self.out.borrow().status,
            self.out.borrow().error
        );
    }

    fn ends(&self) -> Ends {
        self.fake.sessions.lock().unwrap().remove(0)
    }
}

/// The next command; `LoadDashboards` skipped (dashboards: e2e_boards).
async fn cmd(rx: &mut UnboundedReceiver<Command>) -> Command {
    loop {
        let c = spectra_rt::time::timeout(Duration::from_secs(5), rx.recv())
            .await
            .expect("a command")
            .expect("open");
        if c != Command::LoadDashboards {
            return c;
        }
    }
}

#[spectra_rt::test(paused)]
async fn connects_discovers_watches_and_publishes() {
    let mut r = start(cfg(""), Fake::default(), Some("tok")).await;
    r.until(|i| i.status == "connecting").await;
    let (mut c, u) = r.ends();
    assert_eq!(cmd(&mut c).await, Command::LoadRegistries);
    u.send(Update::Registries(office())).unwrap();
    assert_eq!(
        cmd(&mut c).await,
        Command::Watch(vec!["light.lumehub".into(), "select.lumehub_scene".into()])
    );
    u.send(Update::States(vec![
        st("light.lumehub", "on"),
        st("select.lumehub_scene", "Focus"),
    ]))
    .unwrap();
    let i = r.until(|i| i.lights_on == 1).await;
    assert_eq!(i.status, "ok");
    assert_eq!(i.area.as_ref().unwrap().name, "Office");
    assert_eq!(i.version.as_deref(), Some("2026.11"));
    assert_eq!((i.lights, i.lights_on), (1, 1));
    assert_eq!(r.fake.tokens.lock().unwrap()[0], "tok");
    // A registry change reloads after a quiet time.
    u.send(Update::RegistryChanged).unwrap();
    u.send(Update::RegistryChanged).unwrap();
    assert_eq!(cmd(&mut c).await, Command::LoadRegistries);
    let mut more = office();
    more.entities.push(EntityEntry {
        entity_id: "sensor.office_temp".into(),
        area_id: Some("office".into()),
        ..Default::default()
    });
    u.send(Update::Registries(more)).unwrap();
    let Command::Watch(ids) = cmd(&mut c).await else {
        panic!("watch")
    };
    assert_eq!(ids.len(), 3);
}

#[spectra_rt::test(paused)]
async fn actions_go_out_and_failures_come_back() {
    let mut r = start(cfg(""), Fake::default(), Some("tok")).await;
    r.until(|i| i.status == "connecting").await;
    let (mut c, u) = r.ends();
    cmd(&mut c).await;
    u.send(Update::Registries(office())).unwrap();
    cmd(&mut c).await;
    u.send(Update::States(vec![st("light.lumehub", "on")]))
        .unwrap();
    r.until(|i| i.lights == 1).await;
    let (rtx, mut rrx) = unbounded_channel();
    r.inbox
        .send(Input::Action(
            HomeAction::Toggle {
                entity: "light.lumehub".into(),
            },
            Some(rtx.clone()),
        ))
        .unwrap();
    let Command::Call { tag, call } = cmd(&mut c).await else {
        panic!("call")
    };
    assert_eq!(
        (call.domain.as_str(), call.service.as_str()),
        ("light", "toggle")
    );
    u.send(Update::CallDone {
        tag,
        error: Some("unavailable".into()),
    })
    .unwrap();
    assert_eq!(
        rrx.recv().await.unwrap(),
        ("light.lumehub".to_string(), "unavailable".to_string())
    );
    // Not shown (no such entity in any room): refused here, nothing sent.
    r.inbox
        .send(Input::Action(
            HomeAction::Toggle {
                entity: "light.kitchen".into(),
            },
            Some(rtx),
        ))
        .unwrap();
    assert!(rrx.recv().await.unwrap().1.contains("not shown"));
}

#[spectra_rt::test(paused)]
async fn reactions_run_in_order_after_the_baseline() {
    let c = cfg(
        "[react]\nlock = { on = \"light.turn_on area:office brightness_pct=10\", off = \"restore\" }\n",
    );
    let mut r = start(c, Fake::default(), Some("tok")).await;
    r.until(|i| i.status == "connecting").await;
    let (mut c, u) = r.ends();
    cmd(&mut c).await;
    u.send(Update::Registries(office())).unwrap();
    cmd(&mut c).await;
    r.inbox.send(Input::Modes(vec![])).unwrap();
    r.inbox.send(Input::Modes(vec!["locked".into()])).unwrap();
    let Command::Call { tag, call } = cmd(&mut c).await else {
        panic!("call")
    };
    assert_eq!(call.service, "create");
    assert_eq!(call.data["snapshot_entities"], json!(["light.lumehub"]));
    // The action waits for the snapshot.
    spectra_rt::time::sleep(Duration::from_millis(50)).await;
    assert!(c.try_recv().is_err());
    u.send(Update::CallDone { tag, error: None }).unwrap();
    let Command::Call { call, .. } = cmd(&mut c).await else {
        panic!("call")
    };
    assert_eq!(
        call,
        ServiceCall {
            domain: "light".into(),
            service: "turn_on".into(),
            data: json!({"brightness_pct": 10}).as_object().unwrap().clone(),
            entities: vec![],
            areas: vec!["office".into()],
        }
    );
}

#[spectra_rt::test(paused)]
async fn without_token_or_refused_or_away() {
    let mut r = start(cfg(""), Fake::default(), None).await;
    let i = r.until(|i| i.status == "no_token").await;
    assert!(
        i.error.unwrap().contains("Accounts page"),
        "says where to sign in"
    );
    let refuse = Fake {
        refuse: true,
        ..Default::default()
    };
    let mut r = start(cfg(""), refuse, Some("tok")).await;
    r.until(|i| i.status == "auth").await;
    let mut r = start(cfg(""), Fake::default(), Some("tok")).await;
    r.until(|i| i.status == "connecting").await;
    let (_c, u) = r.ends();
    u.send(Update::Closed(HomeError::Unreachable("gone".into())))
        .unwrap();
    r.until(|i| i.status == "away").await;
    // It comes back by itself.
    r.until(|i| i.status == "connecting").await;
    let mut off = start(Config::default(), Fake::default(), Some("tok")).await;
    off.until(|i| i.status == "off").await;
}

#[spectra_rt::test(paused)]
async fn every_room_and_the_house_in_one_watch() {
    let mut r = start(
        cfg("[facts]\nhouse_power = \"sensor.house_power\"\n"),
        Fake::default(),
        Some("tok"),
    )
    .await;
    r.until(|i| i.status == "connecting").await;
    let (mut c, u) = r.ends();
    cmd(&mut c).await;
    let mut reg = office();
    for (id, name) in [
        ("kitchen", "Kitchen"),
        ("bath", "Bathroom"),
        ("hall", "Hallway"),
    ] {
        reg.areas.push(Area {
            id: id.into(),
            name: name.into(),
            icon: None,
        });
    }
    let at = |id: &str, area: &str| EntityEntry {
        entity_id: id.into(),
        area_id: Some(area.into()),
        ..Default::default()
    };
    reg.entities.extend([
        at("light.kitchen", "kitchen"),
        at("sensor.bath_temp", "bath"),
        at("binary_sensor.hall_door", "hall"),
        EntityEntry {
            entity_id: "person.anna".into(),
            ..Default::default()
        },
        EntityEntry {
            entity_id: "scene.movie".into(),
            ..Default::default()
        },
    ]);
    u.send(Update::Registries(reg)).unwrap();
    let Command::Watch(ids) = cmd(&mut c).await else {
        panic!("watch")
    };
    for id in [
        "light.kitchen",
        "sensor.bath_temp",
        "person.anna",
        "scene.movie",
        "sensor.house_power",
    ] {
        assert!(ids.iter().any(|i| i == id), "{id} in {ids:?}");
    }
    let temp = EntityState {
        entity_id: "sensor.bath_temp".into(),
        state: "23.4".into(),
        attributes: json!({"device_class": "temperature"})
            .as_object()
            .unwrap()
            .clone(),
    };
    let power = EntityState {
        entity_id: "sensor.house_power".into(),
        state: "412".into(),
        attributes: json!({"device_class": "power", "unit_of_measurement": "W"})
            .as_object()
            .unwrap()
            .clone(),
    };
    u.send(Update::States(vec![
        st("light.lumehub", "on"),
        st("select.lumehub_scene", "Focus"),
        st("light.kitchen", "on"),
        temp,
        st("binary_sensor.hall_door", "off"),
        st("person.anna", "not_home"),
        st("scene.movie", "2026-11-22T10:00:00"),
        power,
    ]))
    .unwrap();
    let i = r.until(|i| i.house.lights_on == 2).await;
    let rooms: Vec<_> = i.rooms.iter().map(|r| r.area.id.as_str()).collect();
    // The computer's first; the hallway has nothing to show.
    assert_eq!(rooms, ["office", "kitchen", "bath"]);
    assert!(i.rooms[0].here && !i.rooms[1].here);
    assert_eq!(i.rooms[2].facts.temperature.as_ref().unwrap().value, 23.4);
    assert_eq!(
        i.rooms[1].link.as_deref(),
        Some("https://home.example.org/config/areas/area/kitchen")
    );
    assert_eq!((i.house.rooms_lit, i.house.lights), (2, 2));
    assert_eq!(i.house.people.len(), 1);
    assert!(!i.house.people[0].home);
    assert_eq!(i.house.scenes[0].id, "scene.movie");
    assert_eq!(i.house.power.as_ref().unwrap().value, 412.0);
    // A light in another room is acted on; all of a room's lights too.
    r.inbox
        .send(Input::Action(
            HomeAction::Lights {
                area: Some("kitchen".into()),
                on: false,
            },
            None,
        ))
        .unwrap();
    let Command::Call { call, .. } = cmd(&mut c).await else {
        panic!("call")
    };
    assert_eq!(
        (call.service.as_str(), call.entities.clone()),
        ("turn_off", vec!["light.kitchen".to_string()])
    );
}

/// An autologin's keyring is locked until the lock screen's PAM run
/// unlocks it. Quiet "keyring" meanwhile (no prompt, no error), then it
/// connects by itself within a second of the unlock.
#[spectra_rt::test]
async fn a_locked_keyring_waits_then_connects_by_itself() {
    let fake = Arc::new(Fake::default());
    let s = Arc::new(FakeStore::locked());
    s.items
        .lock()
        .unwrap()
        .insert("home/default".into(), "tok".into());
    let (tx, rx) = unbounded_channel();
    let (otx, mut orx) = watch::channel(HomeInfo::default());
    let deps = Deps {
        provider: fake.clone(),
        secrets: s.clone(),
    };
    spectra_rt::spawn(run(cfg(""), deps, rx, otx));
    let _keep = tx;
    let i = orx
        .wait_for(|i| i.status == "keyring")
        .await
        .unwrap()
        .clone();
    assert_eq!(i.error, None);
    assert!(fake.tokens.lock().unwrap().is_empty());
    assert_eq!(s.prompts(), 0);
    s.unlock_now();
    spectra_rt::time::timeout(
        Duration::from_secs(1),
        orx.wait_for(|i| i.status == "connecting"),
    )
    .await
    .expect("connected within 1 s of the unlock")
    .unwrap();
    assert_eq!(*fake.tokens.lock().unwrap(), ["tok"]);
    assert_eq!(s.prompts(), 0);
}

#[spectra_rt::test(paused)]
async fn a_room_chosen_in_the_app_resolves_without_a_reconnect() {
    let mut c0 = cfg("");
    c0.area = None;
    let mut r = start(c0, Fake::default(), Some("tok")).await;
    r.until(|i| i.status == "connecting").await;
    let (mut c, u) = r.ends();
    cmd(&mut c).await;
    u.send(Update::Registries(office())).unwrap();
    let i = r.until(|i| i.status == "no_area").await;
    assert_eq!(i.areas.len(), 1, "HA's areas to choose from");
    assert!(!i.area_chosen);
    r.inbox
        .send(Input::Area(Some("Office".into()), true))
        .unwrap();
    let i = r.until(|i| i.status == "ok").await;
    assert_eq!(i.area.as_ref().unwrap().id, "office");
    assert!(i.area_chosen);
    assert_eq!(r.fake.tokens.lock().unwrap().len(), 1, "no reconnect");
}
