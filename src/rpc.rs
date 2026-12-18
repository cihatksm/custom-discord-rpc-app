use crate::config::{
    ActivityConfig, AppConfig, PORT_RANGE_END, PORT_RANGE_START, PORT_TIMEOUT_SECS,
};
use chrono::{NaiveDate, Utc};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Map, Value};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::sync::mpsc as tokio_mpsc;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{connect_async, MaybeTlsStream, WebSocketStream};

type RpcSocket = WebSocketStream<MaybeTlsStream<TcpStream>>;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UserInfo {
    pub username: String,
    pub discriminator: String,
    pub avatar: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RpcStatus {
    pub connected: bool,
    pub connecting: bool,
    pub error: Option<String>,
    pub user: Option<UserInfo>,
}

pub enum RpcCommand {
    Connect(AppConfig),
    Disconnect,
    SetActivity(ActivityConfig),
    Shutdown,
}

/// Bridge between the GUI and the background RPC thread.
#[derive(Clone)]
pub struct RpcHandle {
    tx: tokio_mpsc::UnboundedSender<RpcCommand>,
    status: Arc<Mutex<RpcStatus>>,
}

impl RpcHandle {
    pub fn spawn() -> Self {
        let (tx, rx) = tokio_mpsc::unbounded_channel();
        let status = Arc::new(Mutex::new(RpcStatus::default()));
        let worker_status = Arc::clone(&status);

        thread::Builder::new()
            .name("discord-rpc".to_string())
            .spawn(move || {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .expect("Failed to create Tokio runtime");
                runtime.block_on(worker_loop(rx, worker_status));
            })
            .expect("Failed to start RPC thread");

        Self { tx, status }
    }

    pub fn connect(&self, config: AppConfig) {
        let _ = self.tx.send(RpcCommand::Connect(config));
    }

    pub fn disconnect(&self) {
        let _ = self.tx.send(RpcCommand::Disconnect);
    }

    pub fn set_activity(&self, activity: ActivityConfig) {
        let _ = self.tx.send(RpcCommand::SetActivity(activity));
    }

    pub fn status(&self) -> RpcStatus {
        self.status
            .lock()
            .map(|status| status.clone())
            .unwrap_or_default()
    }
}

impl Drop for RpcHandle {
    fn drop(&mut self) {
        let _ = self.tx.send(RpcCommand::Shutdown);
    }
}

fn update_status<F>(status: &Arc<Mutex<RpcStatus>>, update: F)
where
    F: FnOnce(&mut RpcStatus),
{
    if let Ok(mut guard) = status.lock() {
        update(&mut guard);
    }
}

async fn worker_loop(
    mut rx: tokio_mpsc::UnboundedReceiver<RpcCommand>,
    status: Arc<Mutex<RpcStatus>>,
) {
    let mut socket: Option<RpcSocket> = None;
    let mut nonce: u64 = 0;

    loop {
        if let Some(mut stream) = socket.take() {
            enum Next {
                Keep,
                SendActivity(ActivityConfig),
                Disconnect,
                Reconnect(AppConfig),
                Closed(Option<String>),
                Shutdown,
            }

            let next = tokio::select! {
                command = rx.recv() => match command {
                    Some(RpcCommand::Connect(config)) => Next::Reconnect(config),
                    Some(RpcCommand::Disconnect) => Next::Disconnect,
                    Some(RpcCommand::SetActivity(activity)) => Next::SendActivity(activity),
                    Some(RpcCommand::Shutdown) | None => Next::Shutdown,
                },
                incoming = stream.next() => match incoming {
                    Some(Ok(Message::Close(_))) | None => {
                        Next::Closed(Some("Discord connection closed.".to_string()))
                    }
                    Some(Err(_)) => {
                        Next::Closed(Some("A connection error occurred.".to_string()))
                    }
                    Some(Ok(_)) => Next::Keep,
                }
            };

            match next {
                Next::Keep => socket = Some(stream),
                Next::SendActivity(activity) => {
                    if let Err(err) = send_activity(&mut stream, &activity, &mut nonce).await {
                        update_status(&status, |s| {
                            s.error = Some(format!("Failed to send activity: {err}"));
                        });
                    }
                    socket = Some(stream);
                }
                Next::Disconnect => {
                    let _ = stream.close(None).await;
                    update_status(&status, |s| {
                        *s = RpcStatus::default();
                    });
                }
                Next::Reconnect(config) => {
                    let _ = stream.close(None).await;
                    drop(stream);
                    connect_and_install(config, &mut socket, &mut nonce, &status).await;
                }
                Next::Closed(error) => {
                    drop(stream);
                    update_status(&status, |s| {
                        let user = s.user.clone();
                        *s = RpcStatus {
                            connected: false,
                            connecting: false,
                            error,
                            user,
                        };
                    });
                }
                Next::Shutdown => {
                    let _ = stream.close(None).await;
                    break;
                }
            }
        } else {
            match rx.recv().await {
                Some(RpcCommand::Connect(config)) => {
                    connect_and_install(config, &mut socket, &mut nonce, &status).await;
                }
                Some(RpcCommand::Disconnect) => {
                    update_status(&status, |s| *s = RpcStatus::default());
                }
                Some(RpcCommand::SetActivity(_)) => {}
                Some(RpcCommand::Shutdown) | None => break,
            }
        }
    }
}

async fn connect_and_install(
    config: AppConfig,
    socket: &mut Option<RpcSocket>,
    nonce: &mut u64,
    status: &Arc<Mutex<RpcStatus>>,
) {
    update_status(status, |s| {
        *s = RpcStatus {
            connecting: true,
            ..RpcStatus::default()
        };
    });

    match connect_discord(&config.client_id).await {
        Ok((mut stream, user)) => {
            update_status(status, |s| {
                *s = RpcStatus {
                    connected: true,
                    connecting: false,
                    error: None,
                    user: Some(user),
                };
            });

            if let Err(err) = send_activity(&mut stream, &config.activity, nonce).await {
                update_status(status, |s| {
                    s.error = Some(format!("Failed to send activity: {err}"));
                });
            }

            *socket = Some(stream);
        }
        Err(error) => {
            update_status(status, |s| {
                *s = RpcStatus {
                    connected: false,
                    connecting: false,
                    error: Some(error),
                    user: None,
                };
            });
        }
    }
}

async fn connect_discord(client_id: &str) -> Result<(RpcSocket, UserInfo), String> {
    for port in PORT_RANGE_START..=PORT_RANGE_END {
        let url = format!("ws://127.0.0.1:{port}/?v=1&client_id={client_id}");
        let attempt = timeout(
            Duration::from_secs(PORT_TIMEOUT_SECS),
            connect_port(&url),
        )
        .await;

        match attempt {
            Ok(Ok(result)) => return Ok(result),
            Ok(Err(_)) | Err(_) => continue,
        }
    }

    Err(
        "Discord not found. Make sure Discord is running and \"Settings > Game Activity\" \
         is enabled."
            .to_string(),
    )
}

async fn connect_port(url: &str) -> Result<(RpcSocket, UserInfo), String> {
    let (mut stream, _) = connect_async(url)
        .await
        .map_err(|err| format!("Could not establish WebSocket connection: {err}"))?;

    loop {
        match stream.next().await {
            Some(Ok(Message::Text(text))) => {
                let Ok(data) = serde_json::from_str::<Value>(text.as_str()) else {
                    continue;
                };

                if data.get("cmd").and_then(Value::as_str) == Some("DISPATCH")
                    && data.get("evt").and_then(Value::as_str) == Some("READY")
                {
                    let user = data.pointer("/data/user");
                    let username = user
                        .and_then(|u| u.get("username"))
                        .and_then(Value::as_str)
                        .unwrap_or("Unknown")
                        .to_string();
                    let discriminator = user
                        .and_then(|u| u.get("discriminator"))
                        .and_then(Value::as_str)
                        .unwrap_or("0")
                        .to_string();
                    let avatar = user
                        .and_then(|u| u.get("avatar"))
                        .and_then(Value::as_str)
                        .filter(|value| !value.is_empty())
                        .map(str::to_string);

                    return Ok((
                        stream,
                        UserInfo {
                            username,
                            discriminator,
                            avatar,
                        },
                    ));
                }
            }
            Some(Ok(Message::Close(_))) | None => {
                return Err("Connection closed.".to_string());
            }
            Some(Err(err)) => return Err(err.to_string()),
            _ => {}
        }
    }
}

async fn send_activity(
    stream: &mut RpcSocket,
    activity: &ActivityConfig,
    nonce: &mut u64,
) -> Result<(), String> {
    *nonce += 1;
    let payload = build_activity_payload(activity, *nonce);
    let text = serde_json::to_string(&payload).map_err(|err| err.to_string())?;
    stream
        .send(Message::Text(text.into()))
        .await
        .map_err(|err| err.to_string())
}

fn build_activity_payload(activity: &ActivityConfig, nonce: u64) -> Value {
    let mut activity_obj = Map::new();

    if !activity.name.is_empty() {
        activity_obj.insert("name".to_string(), json!(activity.name));
    }
    activity_obj.insert("type".to_string(), json!(0));
    if !activity.url.is_empty() {
        activity_obj.insert("url".to_string(), json!(activity.url));
    }
    if !activity.details.is_empty() {
        activity_obj.insert("details".to_string(), json!(activity.details));
    }
    if !activity.state.is_empty() {
        activity_obj.insert("state".to_string(), json!(activity.state));
    }

    let mut assets = Map::new();
    if !activity.large_image_key.is_empty() {
        assets.insert("large_image".to_string(), json!(activity.large_image_key));
    }
    activity_obj.insert("assets".to_string(), Value::Object(assets));

    activity_obj.insert(
        "timestamps".to_string(),
        json!({ "start": start_timestamp(&activity.start_date) }),
    );

    let buttons: Vec<Value> = activity
        .buttons
        .iter()
        .filter(|button| !button.label.trim().is_empty() && !button.url.trim().is_empty())
        .take(2)
        .map(|button| json!({ "label": button.label, "url": button.url }))
        .collect();
    activity_obj.insert("buttons".to_string(), Value::Array(buttons));

    json!({
        "cmd": "SET_ACTIVITY",
        "args": {
            "pid": 1,
            "activity": Value::Object(activity_obj),
        },
        "nonce": nonce.to_string(),
    })
}

fn start_timestamp(start_date: &str) -> i64 {
    NaiveDate::parse_from_str(start_date.trim(), "%Y-%m-%d")
        .ok()
        .and_then(|date| date.and_hms_opt(0, 0, 0))
        .map(|datetime| datetime.and_utc().timestamp())
        .unwrap_or_else(|| Utc::now().timestamp())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ButtonConfig;

    #[test]
    fn payload_contains_expected_fields() {
        let activity = ActivityConfig {
            name: "Test".to_string(),
            large_image_key: "cover".to_string(),
            details: "Details".to_string(),
            url: "https://example.com".to_string(),
            state: "State".to_string(),
            state_url: String::new(),
            start_date: "2024-01-01".to_string(),
            buttons: vec![
                ButtonConfig {
                    id: "1".to_string(),
                    label: "One".to_string(),
                    url: "https://one.example".to_string(),
                },
                ButtonConfig {
                    id: "2".to_string(),
                    label: "Two".to_string(),
                    url: "https://two.example".to_string(),
                },
                ButtonConfig {
                    id: "3".to_string(),
                    label: "Three".to_string(),
                    url: "https://three.example".to_string(),
                },
            ],
        };

        let payload = build_activity_payload(&activity, 7);
        assert_eq!(payload["cmd"], "SET_ACTIVITY");
        assert_eq!(payload["nonce"], "7");
        assert_eq!(payload["args"]["pid"], 1);
        assert_eq!(payload["args"]["activity"]["name"], "Test");
        assert_eq!(payload["args"]["activity"]["assets"]["large_image"], "cover");
        assert_eq!(
            payload["args"]["activity"]["timestamps"]["start"],
            1704067200
        );
        assert_eq!(payload["args"]["activity"]["buttons"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn empty_buttons_are_filtered() {
        let activity = ActivityConfig {
            buttons: vec![
                ButtonConfig {
                    id: "1".to_string(),
                    label: "  ".to_string(),
                    url: "https://example.com".to_string(),
                },
                ButtonConfig {
                    id: "2".to_string(),
                    label: "Valid".to_string(),
                    url: "https://example.com".to_string(),
                },
            ],
            ..ActivityConfig::default()
        };

        let payload = build_activity_payload(&activity, 1);
        let buttons = payload["args"]["activity"]["buttons"].as_array().unwrap();
        assert_eq!(buttons.len(), 1);
        assert_eq!(buttons[0]["label"], "Valid");
    }
}
