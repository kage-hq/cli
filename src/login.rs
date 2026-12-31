//! Signing in: this command shows a code and opens a page; someone signed in there checks the code and says yes; this
//! command, which alone holds the secret behind that code, is given a key for this computer.

use std::io::IsTerminal;
use std::time::{Duration, Instant};

use reqwest::StatusCode;
use serde::Deserialize;
use serde_json::json;

use crate::api::{self, Client};
use crate::config::{self, Config};
use crate::{Result, ssh};

#[derive(Deserialize)]
struct Started {
    code: String,
    secret: String,
    url: String,
    expires_in: u64,
    interval: u64,
}

#[derive(Deserialize)]
#[serde(tag = "status", rename_all = "lowercase")]
enum Polled {
    Pending,
    Denied,
    Expired,
    Approved { key: String, team: api::Named, email: String },
}

/// Signs in if nobody has on this computer, for a command that a person is waiting on.
pub async fn first() -> Result<()> {
    if config::load().is_ok() {
        return Ok(());
    }
    if !std::io::stdin().is_terminal() {
        return config::load().map(drop);
    }
    println!("This computer isn't signed in to Kage yet.\n");
    login().await
}

pub async fn login() -> Result<()> {
    let server = config::server()?;
    let http = api::http()?;
    let s: Started = api::send(http.post(format!("{server}/api/cli/login")).json(&json!({ "computer": computer() }))).await?;
    if !s.url.starts_with(&format!("{server}/")) {
        return Err("Kage sent a page that isn't its own, so it wasn't opened".into());
    }
    println!("Check that the page shows this code, then sign in there:\n\n  {}\n\n{}\n", s.code, s.url);
    ssh::open_url(&s.url);

    let until = Instant::now() + Duration::from_secs(s.expires_in);
    let every = Duration::from_secs(s.interval.clamp(1, 30));
    while Instant::now() < until {
        tokio::time::sleep(every).await;
        let polled = match api::send(http.post(format!("{server}/api/cli/login/poll")).json(&json!({ "secret": s.secret }))).await {
            Ok(p) => p,
            // The network can drop while someone is at the page. Ask again.
            Err(e) if e.status.is_none_or(|s| s.is_server_error()) => continue,
            Err(e) => return Err(e.into()),
        };
        match polled {
            Polled::Pending => {}
            Polled::Denied => return Err("the sign-in was cancelled".into()),
            Polled::Expired => break,
            Polled::Approved { key, team, email } => {
                let old = config::load().ok();
                config::save(&Config { server, key })?;
                // Signing in again replaces the key this computer had.
                if let Some(old) = old.filter(|_| std::env::var_os("KAGE_API_KEY").is_none()) {
                    let _ = Client::new(old)?.revoke_key().await;
                }
                ssh::setup()?;
                println!("Signed in to {} as {email}", team.name);
                return Ok(());
            }
        }
    }
    Err("the code expired. Run `kage login` again".into())
}

pub async fn logout() -> Result<()> {
    if std::env::var_os("KAGE_API_KEY").is_some() {
        return Err("KAGE_API_KEY is set, so there is no sign-in here to end. Unset it instead".into());
    }
    let client = Client::signed_in()?;
    match client.revoke_key().await {
        Ok(()) => {}
        // The key had already stopped working.
        Err(e) if e.status == Some(StatusCode::UNAUTHORIZED) => {}
        Err(e) => return Err(format!("{}. You're still signed in", String::from(e))),
    }
    config::forget()?;
    ssh::remove()?;
    println!("Signed out");
    Ok(())
}

/// What the page calls this computer, so people can tell it is theirs.
fn computer() -> String {
    let name = std::process::Command::new("hostname").output().ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    let name = name.filter(|n| !n.is_empty()).unwrap_or_else(|| "a computer".into());
    name.trim_end_matches(".local").to_string()
}
