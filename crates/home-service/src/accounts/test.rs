//! Test connection for home, behind the kit's `ConnectionTest`:
//! nothing is saved. With a token: `GET /api/config` with it (HA's REST
//! API: the version, or 401 for a refused token). Without one: HA's
//! `/manifest.json` must name Home Assistant (`unchecked`: the sign-in
//! is the browser's). No redirects are followed: a login page in front
//! (a proxy) shows as one.

use std::time::{Duration, Instant};

use spectra_accounts::check::{ConnectionTest, Outcome, Problem};
use spectra_accounts::flow::Form;
use spectra_rt::BoxFuture;

use crate::homeassistant::login::base_url;

const TIMEOUT: Duration = Duration::from_secs(10);

pub struct HaTest;

/// A reply: status and body (at most what ureq reads into a string).
struct Reply {
    status: u16,
    body: String,
}

fn problem(e: &ureq::Error) -> Problem {
    match e {
        ureq::Error::Timeout(_) => Problem::Timeout,
        ureq::Error::HostNotFound => Problem::Dns,
        ureq::Error::ConnectionFailed => Problem::Connection,
        ureq::Error::Tls(_) | ureq::Error::Rustls(_) => Problem::Tls,
        ureq::Error::Io(io) if io.kind() == std::io::ErrorKind::ConnectionRefused => {
            Problem::Connection
        }
        _ => Problem::Network,
    }
}

async fn get(url: String, token: Option<String>) -> Result<Reply, Problem> {
    spectra_rt::spawn_blocking(move || {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .http_status_as_error(false)
            .max_redirects(0)
            .build()
            .into();
        let mut req = agent.get(&url);
        if let Some(t) = &token {
            req = req.header("Authorization", &format!("Bearer {t}"));
        }
        let mut r = req.call().map_err(|e| problem(&e))?;
        let status = r.status().as_u16();
        let body = r.body_mut().read_to_string().unwrap_or_default();
        Ok(Reply { status, body })
    })
    .await
    .map_err(|_| Problem::Network)?
}

/// What a page that is not HA's JSON means.
fn not_json(r: &Reply) -> Problem {
    if r.body.contains("<html") || r.body.contains("<form") || r.body.contains("<!DOCTYPE") {
        Problem::LoginPage
    } else {
        Problem::WrongKind
    }
}

fn status(r: &Reply) -> Result<(), Problem> {
    match r.status {
        200 => Ok(()),
        300..=399 => Err(Problem::LoginPage),
        401 | 403 => Err(Problem::Auth),
        404 => Err(Problem::NotFound),
        _ => Err(Problem::Server),
    }
}

impl HaTest {
    async fn run(&self, form: &Form) -> Result<Outcome, Problem> {
        let url = form.field("url").ok_or(Problem::BadUrl)?;
        spectra_home_core::config::check_url(url).map_err(|_| Problem::BadUrl)?;
        let base = base_url(url).map_err(|_| Problem::BadUrl)?;
        let mut out = Outcome {
            ok: true,
            ..Default::default()
        };
        match form.secret("token") {
            Some(t) => {
                let r = get(format!("{base}/api/config"), Some(t.trim().into())).await?;
                status(&r)?;
                let v: serde_json::Value =
                    serde_json::from_str(&r.body).map_err(|_| not_json(&r))?;
                let version = v["version"].as_str().ok_or(Problem::WrongKind)?;
                out.server = Some(format!("Home Assistant {version}"));
            }
            None => {
                let r = get(format!("{base}/manifest.json"), None).await?;
                status(&r).map_err(|p| {
                    if p == Problem::Auth {
                        Problem::LoginPage
                    } else {
                        p
                    }
                })?;
                let v: serde_json::Value =
                    serde_json::from_str(&r.body).map_err(|_| not_json(&r))?;
                let name = v["name"].as_str().unwrap_or_default();
                if !name.contains("Home Assistant") {
                    return Err(Problem::WrongKind);
                }
                out.server = Some("Home Assistant".into());
                out.warn = Some("unchecked".into());
            }
        }
        Ok(out)
    }
}

impl ConnectionTest for HaTest {
    fn test<'a>(&'a self, form: &'a Form) -> BoxFuture<'a, Outcome> {
        Box::pin(async move {
            let t = Instant::now();
            let mut o = self.run(form).await.unwrap_or_else(Outcome::failed);
            if o.ok {
                o.latency_ms = Some(t.elapsed().as_millis() as u64);
            }
            o
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::homeassistant::fake::{self, FakeConfig, FakeHa};

    fn form(url: &str, token: Option<&str>) -> Form {
        let mut f = Form {
            kind: "homeassistant".into(),
            name: "flat".into(),
            ..Default::default()
        };
        f.fields.insert("url".into(), url.into());
        if let Some(t) = token {
            f.secrets.insert("token".into(), t.into());
        }
        f
    }

    #[spectra_rt::test]
    async fn with_and_without_a_token() {
        let (url, _ha) = FakeHa::start(FakeConfig::default()).await;
        let ok = HaTest.test(&form(&url, Some(fake::TOKEN))).await;
        assert!(ok.ok && ok.warn.is_none(), "{ok:?}");
        assert_eq!(ok.server.as_deref(), Some("Home Assistant 2026.11.0"));
        assert!(ok.latency_ms.is_some());
        let bad = HaTest.test(&form(&url, Some("nope"))).await;
        assert_eq!(bad.problem, Some(Problem::Auth));
        let un = HaTest.test(&form(&url, None)).await;
        assert!(un.ok && un.warn.as_deref() == Some("unchecked"), "{un:?}");
        let plain = HaTest.test(&form("http://ha.example.invalid", None)).await;
        assert_eq!(plain.problem, Some(Problem::BadUrl));
    }

    #[spectra_rt::test]
    async fn nothing_there() {
        // A port nobody listens on (bound, then closed).
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        drop(l);
        let r = HaTest
            .test(&form(&format!("http://127.0.0.1:{port}"), None))
            .await;
        assert_eq!(r.problem, Some(Problem::Connection), "{r:?}");
    }
}
