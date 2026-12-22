use async_trait::async_trait;
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;
use tokio::sync::Mutex;

#[async_trait]
pub trait Transport: Send + Sync {
    async fn send(&self, msg: &str) -> anyhow::Result<String>;
}

struct StdioState {
    child: tokio::process::Child,
    stdin: tokio::process::ChildStdin,
    reader: BufReader<tokio::process::ChildStdout>,
}

pub struct StdioTransport {
    pub command: String,
    pub args: Vec<String>,
    state: Mutex<Option<StdioState>>,
}

impl StdioTransport {
    pub fn new(command: &str) -> Self {
        Self {
            command: command.to_string(),
            args: Vec::new(),
            state: Mutex::new(None),
        }
    }
}

#[async_trait]
impl Transport for StdioTransport {
    async fn send(&self, msg: &str) -> anyhow::Result<String> {
        let mut guard = self.state.lock().await;
        if guard.is_none() {
            let mut cmd = Command::new(&self.command);
            for a in &self.args {
                cmd.arg(a);
            }
            let mut child = cmd
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()?;
            let stdin = child.stdin.take().unwrap();
            let stdout = child.stdout.take().unwrap();
            let reader = BufReader::new(stdout);
            *guard = Some(StdioState { child, stdin, reader });
        }

        let req_value: Option<serde_json::Value> = serde_json::from_str(msg).ok();
        let req_id = req_value.as_ref().and_then(|v| v.get("id").cloned());
        let is_notification = req_value.as_ref().map(|v| v.get("id").is_none()).unwrap_or(false);

        let st = guard.as_mut().unwrap();
        if let Err(e) = async {
            st.stdin.write_all(msg.as_bytes()).await?;
            st.stdin.write_all(b"\n").await?;
            st.stdin.flush().await?;
            Ok::<(), std::io::Error>(())
        }
        .await
        {
            // spawn failed to write; tear down
            if let Some(mut s) = guard.take() {
                let _ = s.child.kill().await;
            }
            return Err(e.into());
        }

        if is_notification {
            return Ok(String::new());
        }

        let mut out = String::new();
        let read_result = tokio::time::timeout(std::time::Duration::from_secs(30), async {
            loop {
                let mut line = String::new();
                let n = st.reader.read_line(&mut line).await?;
                if n == 0 {
                    return Err(anyhow::anyhow!("eof from mcp server"));
                }
                out.push_str(&line);
                let trimmed = line.trim();
                if !trimmed.is_empty() {
                    if let Ok(v) = serde_json::from_str::<serde_json::Value>(trimmed) {
                        if let Some(id) = v.get("id") {
                            if req_id.as_ref().map(|r| r == id).unwrap_or(true) {
                                break;
                            }
                        }
                    }
                }
            }
            Ok::<(), anyhow::Error>(())
        })
        .await;

        match read_result {
            Ok(Ok(())) => Ok(out),
            Ok(Err(e)) => {
                if let Some(mut s) = guard.take() {
                    let _ = s.child.kill().await;
                }
                Err(e)
            }
            Err(_) => {
                if let Some(mut s) = guard.take() {
                    let _ = s.child.kill().await;
                }
                Err(anyhow::anyhow!("timeout waiting for mcp response"))
            }
        }
    }
}

pub struct HttpTransport {
    pub url: String,
}

#[async_trait]
impl Transport for HttpTransport {
    async fn send(&self, msg: &str) -> anyhow::Result<String> {
        let client = reqwest::Client::new();
        let resp = client
            .post(&self.url)
            .header("Content-Type", "application/json")
            .header("Accept", "application/json, text/event-stream")
            .timeout(std::time::Duration::from_secs(30))
            .body(msg.to_string())
            .send()
            .await?;
        let text = resp.text().await?;
        Ok(text)
    }
}
