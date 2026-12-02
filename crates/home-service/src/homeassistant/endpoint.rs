//! The server's address: `http(s)://host[:port][/prefix]` as the user
//! writes it, turned into the WebSocket URL and the HTTP base.

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Endpoint {
    pub tls: bool,
    /// Without brackets (an IPv6 address is bracketed in URLs only).
    pub host: String,
    pub port: u16,
    /// "" or "/prefix" (no trailing slash).
    pub prefix: String,
}

impl Endpoint {
    pub fn parse(url: &str) -> Result<Endpoint, String> {
        let url = url.trim();
        let (tls, rest) = if let Some(r) = url.strip_prefix("https://") {
            (true, r)
        } else if let Some(r) = url.strip_prefix("http://") {
            (false, r)
        } else {
            return Err(format!("not an http(s) URL: {url}"));
        };
        if rest.contains(['?', '#', '@']) {
            return Err(format!("no query, fragment or user in the URL: {url}"));
        }
        let (authority, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
        let (host, port) = split_port(authority).ok_or_else(|| format!("bad host: {url}"))?;
        if host.is_empty() {
            return Err(format!("no host: {url}"));
        }
        Ok(Endpoint {
            tls,
            host: host.to_string(),
            port: port.unwrap_or(if tls { 443 } else { 80 }),
            prefix: path.trim_end_matches('/').to_string(),
        })
    }

    fn authority(&self) -> String {
        if self.host.contains(':') {
            format!("[{}]:{}", self.host, self.port)
        } else {
            format!("{}:{}", self.host, self.port)
        }
    }

    pub fn ws_url(&self) -> String {
        let scheme = if self.tls { "wss" } else { "ws" };
        format!(
            "{scheme}://{}{}/api/websocket",
            self.authority(),
            self.prefix
        )
    }

    pub fn http_base(&self) -> String {
        let scheme = if self.tls { "https" } else { "http" };
        format!("{scheme}://{}{}", self.authority(), self.prefix)
    }
}

fn split_port(authority: &str) -> Option<(&str, Option<u16>)> {
    if let Some(rest) = authority.strip_prefix('[') {
        let (host, after) = rest.split_once(']')?;
        return match after {
            "" => Some((host, None)),
            p => Some((host, Some(p.strip_prefix(':')?.parse().ok()?))),
        };
    }
    match authority.rsplit_once(':') {
        Some((host, port)) => Some((host, Some(port.parse().ok()?))),
        None => Some((authority, None)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_with_port() {
        let e = Endpoint::parse("http://homeassistant.local:8123").unwrap();
        assert_eq!(e.ws_url(), "ws://homeassistant.local:8123/api/websocket");
        assert_eq!(e.http_base(), "http://homeassistant.local:8123");
    }

    #[test]
    fn tls_default_port_and_prefix() {
        let e = Endpoint::parse("https://home.example.org/ha/").unwrap();
        assert!(e.tls);
        assert_eq!(e.port, 443);
        assert_eq!(e.ws_url(), "wss://home.example.org:443/ha/api/websocket");
        assert_eq!(e.http_base(), "https://home.example.org:443/ha");
    }

    #[test]
    fn ipv6() {
        let e = Endpoint::parse("http://[::1]:8123").unwrap();
        assert_eq!(e.host, "::1");
        assert_eq!(e.ws_url(), "ws://[::1]:8123/api/websocket");
    }

    #[test]
    fn refused() {
        for bad in [
            "ftp://x",
            "home.local",
            "http://",
            "http://h:x",
            "http://u@h",
            "http://h/?a",
        ] {
            assert!(Endpoint::parse(bad).is_err(), "{bad}");
        }
    }
}
