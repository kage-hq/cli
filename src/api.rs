//! Kage's API, as far as this command needs it.

use std::time::Duration;

use reqwest::{Method, StatusCode};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::Result;
use crate::config::{self, Config};
use crate::target::Target;

/// An answer that wasn't a success: Kage's own words for it, and its code for the few cases handled apart.
#[derive(Debug)]
pub struct Refused {
    pub status: Option<StatusCode>,
    pub code: String,
    pub message: String,
}

impl From<Refused> for String {
    fn from(r: Refused) -> String {
        r.message
    }
}

#[derive(Deserialize)]
pub struct Named {
    pub name: String,
}

#[derive(Deserialize)]
pub struct Me {
    pub team: Named,
    pub key: Named,
}

#[derive(Deserialize)]
pub struct Sandbox {
    pub name: String,
    pub status: String,
    #[serde(default)]
    pub workspaces: Vec<Named>,
}

/// A way into a workspace, good for one use within a minute. The link carries its own proof, so it is never printed.
#[derive(Deserialize)]
pub struct Way {
    pub url: String,
    pub host_key: String,
}

pub fn http() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(concat!("kage/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(15))
        // WebSockets start as HTTP/1.1.
        .http1_only()
        .build()
        .map_err(|e| e.to_string())
}

/// Sends a request and reads the answer, or what Kage said went wrong.
pub async fn send<T: DeserializeOwned>(req: reqwest::RequestBuilder) -> std::result::Result<T, Refused> {
    send_within(req, Duration::from_secs(60)).await
}

async fn send_within<T: DeserializeOwned>(req: reqwest::RequestBuilder, limit: Duration) -> std::result::Result<T, Refused> {
    let offline = |e: reqwest::Error| Refused {
        status: None,
        code: "offline".into(),
        // Without the address: a link can carry its own proof.
        message: format!("couldn't reach Kage: {}", root(&e.without_url())),
    };
    let res = req.timeout(limit).send().await.map_err(offline)?;
    let status = res.status();
    let text = res.text().await.map_err(offline)?;
    if status.is_success() {
        let text = if text.is_empty() { "null" } else { &text };
        return serde_json::from_str(text).map_err(|_| Refused {
            status: Some(status),
            code: "unreadable".into(),
            message: "Kage sent an answer this version doesn't understand. Install the latest kage".into(),
        });
    }
    #[derive(Deserialize)]
    struct Body {
        error: Detail,
    }
    #[derive(Deserialize)]
    struct Detail {
        code: String,
        message: String,
    }
    let d = serde_json::from_str::<Body>(&text)
        .map(|b| b.error)
        .unwrap_or_else(|_| Detail { code: String::new(), message: format!("Kage answered {status}") });
    let message = if status == StatusCode::UNAUTHORIZED { "your sign-in no longer works. Run `kage login`".into() } else { d.message };
    Err(Refused { status: Some(status), code: d.code, message })
}

fn root(e: &dyn std::error::Error) -> String {
    let mut e = e;
    while let Some(next) = e.source() {
        e = next;
    }
    e.to_string()
}

pub struct Client {
    pub http: reqwest::Client,
    config: Config,
}

impl Client {
    pub fn signed_in() -> Result<Self> {
        Self::new(config::load()?)
    }

    pub fn new(config: Config) -> Result<Self> {
        Ok(Self { http: http()?, config })
    }

    fn call(&self, method: Method, path: &str) -> reqwest::RequestBuilder {
        self.http.request(method, format!("{}/api/v1{path}", self.config.server)).bearer_auth(&self.config.key)
    }

    pub async fn me(&self) -> Result<Me> {
        Ok(send(self.call(Method::GET, "/me")).await?)
    }

    pub async fn revoke_key(&self) -> std::result::Result<(), Refused> {
        send(self.call(Method::DELETE, "/me")).await
    }

    pub async fn sandboxes(&self) -> Result<Vec<Sandbox>> {
        #[derive(Deserialize)]
        struct List {
            data: Vec<Sandbox>,
        }
        Ok(send::<List>(self.call(Method::GET, "/sandboxes")).await?.data)
    }

    pub async fn power(&self, sandbox: &str, what: &str) -> Result<()> {
        send::<serde_json::Value>(self.call(Method::POST, &format!("/sandboxes/{sandbox}/{what}"))).await?;
        Ok(())
    }

    /// Passes on an agent's message. A notification has no answer. A tool can take a minute, after a sandbox that takes
    /// about as long to wake.
    pub async fn mcp(&self, sandbox: &str, message: &serde_json::Value) -> std::result::Result<Option<serde_json::Value>, Refused> {
        let req = self.call(Method::POST, &format!("/sandboxes/{sandbox}/mcp")).json(message);
        send_within(req, Duration::from_secs(180)).await
    }

    /// Starts the sandbox if it is stopped. `again` marks a retry while it does. `start` says that a person asked just
    /// now, which also starts one that somebody has only just stopped.
    pub async fn way_in(&self, t: &Target, again: bool, start: bool) -> std::result::Result<Way, Refused> {
        let query: Vec<_> = [("again", again), ("start", start)].into_iter().filter(|q| q.1).map(|q| (q.0, "1")).collect();
        send(self.call(Method::POST, &format!("/sandboxes/{}/workspaces/{}/ssh", t.sandbox, t.workspace)).query(&query)).await
    }
}
