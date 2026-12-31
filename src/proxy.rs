//! What ssh runs to reach a workspace: asks Kage for a way in, then carries ssh's bytes over a WebSocket. Everything it
//! has to say goes to stderr; stdout is ssh's.

use std::io::IsTerminal;
use std::time::{Duration, Instant};

use futures_util::{SinkExt, StreamExt};
use reqwest::{StatusCode, header};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::handshake::{client::generate_key, derive_accept_key};
use tokio_tungstenite::tungstenite::protocol::{Message, Role};

use crate::Result;
use crate::api::{Client, Refused};
use crate::config;
use crate::target::Target;

/// An idle sandbox wakes when someone connects, which takes a while.
const WAKE_WAIT: Duration = Duration::from_secs(90);
const BETWEEN_TRIES: Duration = Duration::from_secs(2);
const PING_EVERY: Duration = Duration::from_secs(30);
/// Set by `kage ssh` for the proxy that ssh runs, which can't tell a person from an editor that reconnects.
pub const ASKED: &str = "KAGE_ASKED";

pub async fn run(t: &Target) -> Result<()> {
    let ws = connect(&Client::signed_in()?, t, std::env::var_os(ASKED).is_some()).await?;
    pump(ws, tokio::io::stdin(), tokio::io::stdout()).await
}

/// Starts the workspace and waits until it can be reached. VS Code gives up on one that is still starting, and hides why.
pub async fn wake(client: &Client, t: &Target) -> Result<()> {
    connect(client, t, true).await.map(drop)
}

async fn connect(client: &Client, t: &Target, start: bool) -> Result<WebSocketStream<reqwest::Upgraded>> {
    let until = Instant::now() + WAKE_WAIT;
    let mut again = false;
    loop {
        let refused = match client.way_in(t, again, start).await {
            Ok(way) => {
                // Before any byte reaches ssh, which checks the server against this file.
                config::pin_host_key(&t.host(), &way.host_key)?;
                match dial(&client.http, &way.url).await {
                    Ok(ws) => return Ok(ws),
                    Err(e) => e,
                }
            }
            Err(e) if e.code == "failed" && start && restart_it(&e.message)? => {
                client.power(&t.sandbox, "restart").await?;
                Refused { status: Some(StatusCode::CONFLICT), ..e }
            }
            // Somebody stopped it, and this could be an editor connecting again by itself.
            Err(e) if e.code == "stopped" => return Err(e.into()),
            Err(e) => e,
        };
        if !not_yet(&refused) || Instant::now() >= until {
            return Err(refused.into());
        }
        if !again {
            eprintln!("Starting {}…", t.sandbox);
        }
        again = true;
        tokio::time::sleep(BETWEEN_TRIES).await;
    }
}

/// Asks the person at the terminal. With nobody there the answer is no, and the message says what to do.
fn restart_it(why: &str) -> Result<bool> {
    if !std::io::stdin().is_terminal() {
        return Ok(false);
    }
    // The sentence after the first one is how to restart it, which this is about to do.
    eprint!("{}. Restart it now? [Y/n] ", why.split(". ").next().unwrap_or(why));
    let mut answer = String::new();
    std::io::stdin().read_line(&mut answer).map_err(|e| format!("couldn't read the answer: {e}"))?;
    Ok(answer.ends_with('\n') && matches!(answer.trim().to_lowercase().as_str(), "" | "y" | "yes"))
}

/// Answers that mean "try again shortly": it is still starting, or something on the way is restarting.
fn not_yet(e: &Refused) -> bool {
    matches!(e.status, Some(StatusCode::CONFLICT | StatusCode::BAD_GATEWAY | StatusCode::SERVICE_UNAVAILABLE | StatusCode::GATEWAY_TIMEOUT))
}

/// Opens the link as a WebSocket with the client that made the API call, so proxies and certificates are the same.
async fn dial(http: &reqwest::Client, url: &str) -> std::result::Result<WebSocketStream<reqwest::Upgraded>, Refused> {
    let failed = |status, message: &str| Refused { status, code: String::new(), message: message.into() };
    let key = generate_key();
    let res = http
        .get(url.replacen("ws", "http", 1))
        .header(header::CONNECTION, "Upgrade")
        .header(header::UPGRADE, "websocket")
        .header(header::SEC_WEBSOCKET_VERSION, "13")
        .header(header::SEC_WEBSOCKET_KEY, &key)
        .send()
        .await
        // Nothing has been sent through it yet, so trying again is safe.
        .map_err(|_| failed(Some(StatusCode::BAD_GATEWAY), "couldn't reach the workspace"))?;
    if res.status() != StatusCode::SWITCHING_PROTOCOLS {
        return Err(failed(Some(res.status()), "the workspace isn't ready yet. Try again in a minute"));
    }
    if res.headers().get(header::SEC_WEBSOCKET_ACCEPT).and_then(|v| v.to_str().ok()) != Some(&derive_accept_key(key.as_bytes())) {
        return Err(failed(None, "something between here and Kage doesn't allow WebSockets"));
    }
    let io = res.upgrade().await.map_err(|_| failed(None, "the connection dropped while opening"))?;
    Ok(WebSocketStream::from_raw_socket(io, Role::Client, None).await)
}

/// Carries bytes both ways until either end closes.
async fn pump<S, R, W>(ws: WebSocketStream<S>, mut from: R, mut to: W) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
    R: AsyncRead + Unpin + Send + 'static,
    W: AsyncWrite + Unpin,
{
    let (mut tx, mut rx) = ws.split();
    // Each way on its own, so a slow one never holds up the other.
    let up = tokio::spawn(async move {
        let mut buf = vec![0u8; 32 * 1024];
        let mut ping = tokio::time::interval(PING_EVERY);
        loop {
            let sent = tokio::select! {
                n = from.read(&mut buf) => match n {
                    Ok(0) | Err(_) => break,
                    Ok(n) => tx.send(Message::binary(buf[..n].to_vec())).await,
                },
                _ = ping.tick() => tx.send(Message::Ping(Default::default())).await,
            };
            if sent.is_err() {
                return;
            }
        }
        let _ = tx.close().await;
    });
    let ended = loop {
        match rx.next().await {
            Some(Ok(Message::Binary(b))) => {
                // ssh closing its end is how a session finishes.
                if to.write_all(&b).await.is_err() || to.flush().await.is_err() {
                    break Ok(());
                }
            }
            Some(Ok(Message::Close(_))) | None => break Ok(()),
            Some(Ok(_)) => {}
            Some(Err(_)) if up.is_finished() => break Ok(()),
            Some(Err(_)) => break Err("the connection to the workspace dropped".into()),
        }
    };
    up.abort();
    ended
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn carries_bytes_both_ways_and_ends_with_the_input() {
        let (near, far) = tokio::io::duplex(64 * 1024);
        let near = WebSocketStream::from_raw_socket(near, Role::Client, None).await;
        let mut far = WebSocketStream::from_raw_socket(far, Role::Server, None).await;
        let echo = tokio::spawn(async move {
            while let Some(Ok(m)) = far.next().await {
                if m.is_binary() {
                    far.send(m).await.unwrap();
                }
            }
        });
        let sent: Vec<u8> = (0..1_000_000u32).map(|i| (i % 251) as u8).collect();
        let mut got = Vec::new();
        pump(near, std::io::Cursor::new(sent.clone()), &mut got).await.unwrap();
        assert!(got == sent, "{} of {} bytes came back", got.len(), sent.len());
        echo.await.unwrap();
    }

    #[test]
    fn waits_only_for_what_can_change() {
        let r = |s| Refused { status: s, code: String::new(), message: String::new() };
        assert!(not_yet(&r(Some(StatusCode::SERVICE_UNAVAILABLE))));
        assert!(!not_yet(&r(Some(StatusCode::NOT_FOUND))));
        assert!(!not_yet(&r(Some(StatusCode::UNAUTHORIZED))));
        assert!(!not_yet(&r(None)));
    }
}
