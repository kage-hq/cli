//! `kage mcp`: an agent starts this and speaks MCP over stdin and stdout, a JSON message a line. Each one goes to Kage
//! with this computer's sign-in and its answer comes back. stdout is the agent's; anything else goes to stderr.

use std::collections::HashMap;

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::sync::mpsc;
use tokio::task::JoinSet;

use crate::Result;
use crate::api::Client;
use crate::target::Target;

pub async fn run(t: &Target) -> Result<()> {
    let client = std::sync::Arc::new(Client::signed_in()?);
    let t = std::sync::Arc::new(t.clone());
    serve(tokio::io::stdin(), tokio::io::stdout(), move |m| {
        let (client, t) = (client.clone(), t.clone());
        async move { client.mcp(&t, &m).await.map_err(String::from) }
    })
    .await
}

/// Asks for each message on its own, so a slow tool never holds up the next one, and answers as they finish.
async fn serve<R, W, F, Fut>(from: R, mut to: W, ask: F) -> Result<()>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin + Send + 'static,
    F: Fn(Value) -> Fut,
    Fut: Future<Output = Result<Option<Value>>> + Send + 'static,
{
    let (tx, mut rx) = mpsc::channel::<Value>(16);
    // One writer, so two answers never share a line.
    let writer = tokio::spawn(async move {
        while let Some(m) = rx.recv().await {
            if to.write_all(format!("{m}\n").as_bytes()).await.is_err() || to.flush().await.is_err() {
                return;
            }
        }
    });
    let mut asked = JoinSet::new();
    let mut running = HashMap::new();
    let mut lines = BufReader::new(from).lines();
    while let Some(line) = lines.next_line().await.map_err(|e| e.to_string())? {
        if line.trim().is_empty() {
            continue;
        }
        let Ok(m) = serde_json::from_str::<Value>(&line) else {
            let _ = tx.send(error(Value::Null, -32700, "that isn't JSON")).await;
            continue;
        };
        if m["method"] == "notifications/cancelled" {
            // MCP says not to answer a request that was cancelled.
            if let Some(h) = running.remove(&m["params"]["requestId"].to_string()) {
                tokio::task::AbortHandle::abort(&h);
            }
            continue;
        }
        while asked.try_join_next().is_some() {}
        running.retain(|_, h: &mut tokio::task::AbortHandle| !h.is_finished());
        let (id, tx, answer) = (m.get("id").cloned(), tx.clone(), ask(m));
        let key = id.as_ref().map(Value::to_string);
        let handle = asked.spawn(async move {
            let reply = match (answer.await, id) {
                (Ok(reply), _) => reply,
                (Err(why), Some(id)) => Some(error(id, -32000, &why)),
                (Err(_), None) => None,
            };
            if let Some(reply) = reply {
                let _ = tx.send(reply).await;
            }
        });
        if let Some(key) = key {
            running.insert(key, handle);
        }
    }
    while asked.join_next().await.is_some() {}
    drop(tx);
    let _ = writer.await;
    Ok(())
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    async fn answers(input: &'static str) -> Vec<Value> {
        let (near, far) = tokio::io::duplex(1 << 16);
        serve(input.as_bytes(), near, |m| async move {
            match m["method"].as_str() {
                Some("slow") => tokio::time::sleep(Duration::from_millis(50)).await,
                Some("fail") => return Err("no".into()),
                _ => {}
            }
            Ok(m.get("id").map(|id| json!({ "id": id })))
        })
        .await
        .unwrap();
        let mut out = Vec::new();
        let mut lines = BufReader::new(far).lines();
        while let Some(l) = lines.next_line().await.unwrap() {
            out.push(serde_json::from_str(&l).unwrap());
        }
        out
    }

    #[tokio::test]
    async fn a_slow_answer_does_not_hold_up_the_next() {
        let a = answers("{\"id\":1,\"method\":\"slow\"}\n\n{\"id\":\"b\",\"method\":\"x\"}\n{\"method\":\"note\"}\n").await;
        assert_eq!(a, [json!({"id": "b"}), json!({"id": 1})]);
    }

    #[tokio::test]
    async fn failures_are_answers_and_cancelled_requests_get_none() {
        let a = answers("nope\n{\"id\":1,\"method\":\"fail\"}\n").await;
        assert_eq!(a[0]["error"]["code"], -32700);
        assert_eq!(a[1]["error"]["message"], "no");
        let a = answers("{\"id\":7,\"method\":\"slow\"}\n{\"method\":\"notifications/cancelled\",\"params\":{\"requestId\":7}}\n").await;
        assert!(a.is_empty(), "{a:?}");
    }
}
