//! Fetching feeds from the open web without letting a feed address reach the app's own network.
//!
//! Every hop is checked before it is requested: only http and https, no credentials in the address,
//! and every address the host resolves to must be public. The request then goes to the address that
//! was checked, so a second DNS answer cannot swap in a private one. Redirects are followed by hand,
//! at most three, each checked the same way. Bodies stop at 2 MiB and requests at ten seconds.

use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    time::Duration,
};

use laravel::config::app::Environment;
use reqwest::{Client, StatusCode, header, redirect::Policy};
use url::{Host, Url};

const MAX_BYTES: u64 = 2 * 1024 * 1024;
const MAX_REDIRECTS: usize = 3;
const TIMEOUT: Duration = Duration::from_secs(10);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const USER_AGENT: &str = "Mozilla/5.0 (compatible; FeedReader/1.0)";
const ACCEPT: &str =
    "application/rss+xml, application/atom+xml, application/xml;q=0.9, text/xml;q=0.9, text/html;q=0.5";

/// Why a fetch failed, as the code stored on the feed and translated by the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Failure {
    /// Not http or https, credentials in the address, or a host that is not public.
    Blocked,
    /// No answer: the connection was refused or broke, or the address redirected too often.
    Unreachable,
    /// The host name does not resolve.
    NoSuchHost,
    /// The server took longer than the time allowed.
    TimedOut,
    /// The server answered with this error status.
    Status(u16),
    /// The body passed the size limit.
    TooLarge,
    /// The answer was neither a feed nor a page that links to one.
    NotAFeed,
}

impl Failure {
    pub(crate) fn code(self) -> &'static str {
        match self {
            Failure::Blocked => "blocked",
            Failure::Unreachable | Failure::NoSuchHost | Failure::TimedOut => "unreachable",
            Failure::Status(_) => "status",
            Failure::TooLarge => "too_large",
            Failure::NotAFeed => "not_a_feed",
        }
    }
}

/// What a previous answer said about itself, sent back so an unchanged feed answers 304.
#[derive(Debug, Clone, Default)]
pub(crate) struct Validators {
    pub etag: Option<String>,
    pub last_modified: Option<String>,
}

#[derive(Debug)]
pub(crate) enum Fetched {
    Body {
        /// Where the body came from, after redirects; relative links resolve against it.
        url: Url,
        content_type: String,
        bytes: Vec<u8>,
        validators: Validators,
    },
    NotModified,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Fetcher {
    /// One non-public address allowed outside production, where tests serve their fixtures.
    trusted: Option<IpAddr>,
    /// The largest body read; a feed is far smaller than an article's image.
    limit: u64,
}

impl Default for Fetcher {
    fn default() -> Self {
        Self {
            trusted: None,
            limit: MAX_BYTES,
        }
    }
}

impl Fetcher {
    pub(crate) fn from_config() -> Self {
        let config = laravel::config();
        if !matches!(config.app.env, Environment::Local | Environment::Testing) {
            return Self::default();
        }
        let trusted = config
            .section::<crate::config::services::IdeaFeeds>()
            .trusted_host
            .clone();
        Self {
            trusted: trusted.and_then(|host| host.trim().parse().ok()),
            ..Self::default()
        }
    }

    /// The same checks, reading bodies of up to `bytes`.
    pub(crate) fn reading_up_to(self, bytes: u64) -> Self {
        Self { limit: bytes, ..self }
    }

    #[cfg(test)]
    pub(crate) fn trusting(address: IpAddr) -> Self {
        Self {
            trusted: Some(address),
            ..Self::default()
        }
    }

    pub(crate) async fn get(self, url: &Url, validators: &Validators) -> Result<Fetched, Failure> {
        let mut url = url.clone();
        for _ in 0..=MAX_REDIRECTS {
            let address = self.vet(&url).await?;
            let response = client(&url, address)?
                .get(url.clone())
                .header(header::ACCEPT, ACCEPT)
                .headers(conditional(validators))
                .send()
                .await
                .map_err(|error| {
                    if error.is_timeout() {
                        Failure::TimedOut
                    } else {
                        Failure::Unreachable
                    }
                })?;
            let status = response.status();
            if status == StatusCode::NOT_MODIFIED {
                return Ok(Fetched::NotModified);
            }
            if status.is_redirection() {
                let location = response
                    .headers()
                    .get(header::LOCATION)
                    .and_then(|value| value.to_str().ok())
                    .ok_or(Failure::Status(status.as_u16()))?;
                url = url.join(location).map_err(|_| Failure::Blocked)?;
                continue;
            }
            if !status.is_success() {
                return Err(Failure::Status(status.as_u16()));
            }
            let header = |name| {
                response
                    .headers()
                    .get(name)
                    .and_then(|value: &header::HeaderValue| value.to_str().ok())
                    .map(str::to_owned)
            };
            let content_type = header(header::CONTENT_TYPE).unwrap_or_default();
            let validators = Validators {
                etag: header(header::ETAG).filter(|value| value.len() <= 512),
                last_modified: header(header::LAST_MODIFIED).filter(|value| value.len() <= 512),
            };
            let bytes = read_capped(response, self.limit).await?;
            return Ok(Fetched::Body {
                url,
                content_type,
                bytes,
                validators,
            });
        }
        Err(Failure::Unreachable)
    }

    /// The address to connect to for `url`, when the address and every resolved host are allowed.
    async fn vet(self, url: &Url) -> Result<SocketAddr, Failure> {
        if !matches!(url.scheme(), "http" | "https") || !url.username().is_empty() || url.password().is_some() {
            return Err(Failure::Blocked);
        }
        let port = url.port_or_known_default().ok_or(Failure::Blocked)?;
        let addresses: Vec<SocketAddr> = match url.host().ok_or(Failure::Blocked)? {
            Host::Ipv4(ip) => vec![SocketAddr::new(ip.into(), port)],
            Host::Ipv6(ip) => vec![SocketAddr::new(ip.into(), port)],
            Host::Domain(domain) => tokio::net::lookup_host((domain, port))
                .await
                .map_err(|_| Failure::NoSuchHost)?
                .collect(),
        };
        // One private answer is enough to refuse: the client could pick any of them.
        if addresses.iter().any(|address| !self.allows(address.ip())) {
            return Err(Failure::Blocked);
        }
        addresses.first().copied().ok_or(Failure::Unreachable)
    }

    fn allows(self, ip: IpAddr) -> bool {
        Some(ip) == self.trusted || is_public(ip)
    }
}

/// A client that connects only to `address` for this host, and never follows redirects itself.
fn client(url: &Url, address: SocketAddr) -> Result<Client, Failure> {
    let mut builder = Client::builder()
        .timeout(TIMEOUT)
        .connect_timeout(CONNECT_TIMEOUT)
        .redirect(Policy::none())
        .user_agent(USER_AGENT);
    if let Some(Host::Domain(domain)) = url.host() {
        builder = builder.resolve(domain, address);
    }
    builder.build().map_err(|_| Failure::Unreachable)
}

fn conditional(validators: &Validators) -> header::HeaderMap {
    let mut headers = header::HeaderMap::new();
    let pairs = [
        (header::IF_NONE_MATCH, &validators.etag),
        (header::IF_MODIFIED_SINCE, &validators.last_modified),
    ];
    for (name, value) in pairs {
        if let Some(value) = value
            .as_deref()
            .and_then(|value| header::HeaderValue::from_str(value).ok())
        {
            headers.insert(name, value);
        }
    }
    headers
}

/// Reads the body while it streams and stops past the limit; a declared length can be absent or wrong.
async fn read_capped(mut response: reqwest::Response, limit: u64) -> Result<Vec<u8>, Failure> {
    if response.content_length().is_some_and(|length| length > limit) {
        return Err(Failure::TooLarge);
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|error| {
        if error.is_timeout() {
            Failure::TimedOut
        } else {
            Failure::Unreachable
        }
    })? {
        if (body.len() + chunk.len()) as u64 > limit {
            return Err(Failure::TooLarge);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

/// Whether `ip` is a public unicast address: not loopback, private, link-local, shared (CGNAT),
/// reserved, documentation, multicast, or an IPv6 form that wraps one of those.
pub(crate) fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public_v4(ip),
        IpAddr::V6(ip) => {
            if let Some(v4) = ip.to_ipv4_mapped() {
                return is_public_v4(v4);
            }
            let segments = ip.segments();
            // NAT64 (64:ff9b::/96) reaches the IPv4 address in its last 32 bits.
            if segments[..6] == [0x64, 0xff9b, 0, 0, 0, 0] {
                let [a, b] = segments[6].to_be_bytes();
                let [c, d] = segments[7].to_be_bytes();
                return is_public_v4(Ipv4Addr::new(a, b, c, d));
            }
            let global_unicast = segments[0] & 0xe000 == 0x2000;
            let documentation = segments[0] == 0x2001 && segments[1] == 0x0db8;
            // 2001::/23 holds Teredo and other protocol assignments; 2002::/16 is 6to4.
            let protocol = segments[0] == 0x2001 && segments[1] < 0x0200;
            global_unicast && !documentation && !protocol && segments[0] != 0x2002
        }
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    let shared = a == 100 && (64..128).contains(&b);
    let protocol = a == 192 && b == 0 && c == 0;
    let benchmarking = a == 198 && (b == 18 || b == 19);
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_unspecified()
        || ip.is_multicast()
        || a == 0
        || a >= 240
        || shared
        || protocol
        || benchmarking)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    fn ip(text: &str) -> IpAddr {
        text.parse().unwrap()
    }

    #[test]
    fn only_public_unicast_addresses_are_public() {
        for private in [
            "127.0.0.1",
            "10.1.2.3",
            "172.16.0.1",
            "192.168.1.1",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "192.0.0.8",
            "198.18.0.1",
            "224.0.0.1",
            "255.255.255.255",
            "240.0.0.1",
            "192.0.2.1",
            "::1",
            "::",
            "fe80::1",
            "fc00::1",
            "fd12:3456::1",
            "ff02::1",
            "::ffff:127.0.0.1",
            "::ffff:10.0.0.1",
            "64:ff9b::a9fe:a9fe",
            "2001:db8::1",
            "2001::1",
            "2002:7f00:1::1",
        ] {
            assert!(!is_public(ip(private)), "{private} must not be public");
        }
        for public in [
            "93.184.216.34",
            "1.1.1.1",
            "2606:4700::1111",
            "::ffff:1.1.1.1",
            "64:ff9b::101:101",
        ] {
            assert!(is_public(ip(public)), "{public} must be public");
        }
    }

    #[tokio::test]
    async fn addresses_that_could_reach_the_app_network_are_refused_before_any_request() {
        let fetcher = Fetcher::default();
        for url in [
            "http://127.0.0.1/feed",
            "http://localhost/feed",
            "http://10.0.0.1/feed",
            "http://169.254.169.254/latest/meta-data/",
            "http://[::1]/feed",
            "http://[::ffff:127.0.0.1]/feed",
            "http://user:secret@example.com/feed",
            "ftp://example.com/feed",
            "file:///etc/passwd",
        ] {
            let url = Url::parse(url).unwrap();
            assert_eq!(
                fetcher.get(&url, &Validators::default()).await.unwrap_err(),
                Failure::Blocked,
                "{url}"
            );
        }
    }

    /// Answers each connection with the next canned response, then stops.
    async fn serve(responses: Vec<String>) -> SocketAddr {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            for response in responses {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut request = [0; 2048];
                let _ = socket.read(&mut request).await;
                let _ = socket.write_all(response.as_bytes()).await;
            }
        });
        address
    }

    #[tokio::test]
    async fn a_redirect_to_a_private_address_is_refused() {
        let address = serve(vec![
            "HTTP/1.1 302 Found\r\nlocation: http://169.254.169.254/latest/\r\ncontent-length: 0\r\n\r\n".to_owned(),
        ])
        .await;
        let url = Url::parse(&format!("http://{address}/feed")).unwrap();
        let fetched = Fetcher::trusting(address.ip()).get(&url, &Validators::default()).await;
        assert_eq!(fetched.unwrap_err(), Failure::Blocked);
    }

    #[tokio::test]
    async fn redirects_are_followed_three_times_at_most() {
        let address = serve(vec![
            "HTTP/1.1 301 Moved\r\nlocation: /one\r\ncontent-length: 0\r\n\r\n".to_owned(),
            "HTTP/1.1 301 Moved\r\nlocation: /two\r\ncontent-length: 0\r\n\r\n".to_owned(),
            "HTTP/1.1 301 Moved\r\nlocation: /three\r\ncontent-length: 0\r\n\r\n".to_owned(),
            "HTTP/1.1 301 Moved\r\nlocation: /four\r\ncontent-length: 0\r\n\r\n".to_owned(),
        ])
        .await;
        let url = Url::parse(&format!("http://{address}/feed")).unwrap();
        let fetched = Fetcher::trusting(address.ip()).get(&url, &Validators::default()).await;
        assert_eq!(fetched.unwrap_err(), Failure::Unreachable);
    }

    #[tokio::test]
    async fn a_body_past_two_mebibytes_is_cut_off() {
        let address = serve(vec![format!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/rss+xml\r\ncontent-length: {}\r\n\r\n",
            MAX_BYTES + 1
        )])
        .await;
        let url = Url::parse(&format!("http://{address}/feed")).unwrap();
        let fetched = Fetcher::trusting(address.ip()).get(&url, &Validators::default()).await;
        assert_eq!(fetched.unwrap_err(), Failure::TooLarge);
    }

    #[tokio::test]
    async fn validators_come_back_and_an_unchanged_feed_answers_not_modified() {
        let address = serve(vec![
            "HTTP/1.1 200 OK\r\ncontent-type: application/rss+xml\r\netag: \"v1\"\r\ncontent-length: 2\r\n\r\nok"
                .to_owned(),
            "HTTP/1.1 304 Not Modified\r\ncontent-length: 0\r\n\r\n".to_owned(),
        ])
        .await;
        let url = Url::parse(&format!("http://{address}/feed")).unwrap();
        let fetcher = Fetcher::trusting(address.ip());
        let Fetched::Body { validators, bytes, .. } = fetcher.get(&url, &Validators::default()).await.unwrap() else {
            panic!("expected a body");
        };
        assert_eq!(bytes, b"ok");
        assert_eq!(validators.etag.as_deref(), Some("\"v1\""));
        assert!(matches!(
            fetcher.get(&url, &validators).await.unwrap(),
            Fetched::NotModified
        ));
    }
}
