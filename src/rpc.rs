use crate::config::{ActivityConfig, AppConfig, IPC_TIMEOUT_SECS};
use chrono::{NaiveDate, Utc};
use serde_json::{json, Map, Value};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::windows::named_pipe::{ClientOptions, NamedPipeClient};
use tokio::sync::mpsc as tokio_mpsc;
use tokio::time::timeout;

const OPCODE_HANDSHAKE: u32 = 0;
const OPCODE_FRAME: u32 = 1;
const OPCODE_CLOSE: u32 = 2;
const OPCODE_PING: u32 = 3;
const OPCODE_PONG: u32 = 4;
const MAX_FRAME_SIZE: usize = 16 * 1024 * 1024;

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

/// Discord desktop IPC connection over the local Windows named pipe.
struct DiscordIpc {
    stream: NamedPipeClient,
}

impl DiscordIpc {
    async fn connect(path: &str, client_id: &str) -> Result<Self, String> {
        let stream = ClientOptions::new()
            .open(path)
            .map_err(|err| format!("Could not open {path}: {err}"))?;
        let mut ipc = Self { stream };
        ipc.write_frame(
            OPCODE_HANDSHAKE,
            &json!({ "v": 1, "client_id": client_id }),
        )
        .await?;
        Ok(ipc)
    }

    async fn write_frame(&mut self, opcode: u32, payload: &Value) -> Result<(), String> {
        let bytes = serde_json::to_vec(payload).map_err(|err| err.to_string())?;
        let length =
            u32::try_from(bytes.len()).map_err(|_| "RPC payload is too large.".to_string())?;

        let mut frame = Vec::with_capacity(8 + bytes.len());
        frame.extend_from_slice(&opcode.to_le_bytes());
        frame.extend_from_slice(&length.to_le_bytes());
        frame.extend_from_slice(&bytes);

        self.stream
            .write_all(&frame)
            .await
            .map_err(|err| format!("Could not write to Discord: {err}"))?;
        self.stream
            .flush()
            .await
            .map_err(|err| format!("Could not flush Discord IPC: {err}"))?;
        Ok(())
    }

    async fn read_frame(&mut self) -> Result<Option<(u32, Value)>, String> {
        let mut header = [0u8; 8];
        match self.stream.read_exact(&mut header).await {
            Ok(_) => {}
            Err(err) if err.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
            Err(err) => return Err(format!("Could not read from Discord: {err}")),
        }

        let opcode = u32::from_le_bytes(header[0..4].try_into().unwrap());
        let length = u32::from_le_bytes(header[4..8].try_into().unwrap()) as usize;
        if length > MAX_FRAME_SIZE {
            return Err("Discord RPC frame is too large.".to_string());
        }

        let mut payload = vec![0u8; length];
        if length > 0 {
            self.stream
                .read_exact(&mut payload)
                .await
                .map_err(|err| format!("Could not read Discord payload: {err}"))?;
        }

        let value = if payload.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&payload)
                .map_err(|err| format!("Invalid Discord RPC payload: {err}"))?
        };
        Ok(Some((opcode, value)))
    }

    async fn close(&mut self) {
        let _ = self.write_frame(OPCODE_CLOSE, &json!({})).await;
    }
}

async fn worker_loop(
    mut rx: tokio_mpsc::UnboundedReceiver<RpcCommand>,
    status: Arc<Mutex<RpcStatus>>,
) {
    let mut socket: Option<DiscordIpc> = None;
    let mut nonce: u64 = 0;

    loop {
        if let Some(mut ipc) = socket.take() {
            enum Next {
                Keep,
                SendActivity(ActivityConfig),
                Incoming(Value),
                Ping(Value),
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
                incoming = ipc.read_frame() => match incoming {
                    Ok(Some((OPCODE_FRAME, data))) => Next::Incoming(data),
                    Ok(Some((OPCODE_PING, payload))) => Next::Ping(payload),
                    Ok(Some((OPCODE_CLOSE, _))) | Ok(None) => {
                        Next::Closed(Some("Discord connection closed.".to_string()))
                    }
                    Ok(Some(_)) => Next::Keep,
                    Err(_) => {
                        Next::Closed(Some("A connection error occurred.".to_string()))
                    }
                }
            };

            match next {
                Next::Keep => socket = Some(ipc),
                Next::SendActivity(activity) => {
                    if let Err(err) = send_activity(&mut ipc, &activity, &mut nonce).await {
                        update_status(&status, |s| {
                            s.error = Some(format!("Failed to send activity: {err}"));
                        });
                    }
                    socket = Some(ipc);
                }
                Next::Incoming(data) => {
                    handle_rpc_message(&data, &status);
                    socket = Some(ipc);
                }
                Next::Ping(payload) => {
                    if let Err(err) = ipc.write_frame(OPCODE_PONG, &payload).await {
                        update_status(&status, |s| {
                            let user = s.user.clone();
                            *s = RpcStatus {
                                connected: false,
                                connecting: false,
                                error: Some(format!("A connection error occurred: {err}")),
                                user,
                            };
                        });
                    } else {
                        socket = Some(ipc);
                    }
                }
                Next::Disconnect => {
                    ipc.close().await;
                    update_status(&status, |s| {
                        *s = RpcStatus::default();
                    });
                }
                Next::Reconnect(config) => {
                    ipc.close().await;
                    drop(ipc);
                    connect_and_install(config, &mut socket, &mut nonce, &status).await;
                }
                Next::Closed(error) => {
                    drop(ipc);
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
                    ipc.close().await;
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

fn handle_rpc_message(data: &Value, status: &Arc<Mutex<RpcStatus>>) {
    match data.get("evt").and_then(Value::as_str) {
        Some("ERROR") => {
            let message = data
                .pointer("/data/message")
                .and_then(Value::as_str)
                .unwrap_or("Discord rejected the activity.");
            update_status(status, |s| {
                s.error = Some(format!("Discord error: {message}"));
            });
        }
        _ => {
            if data.get("cmd").and_then(Value::as_str) == Some("SET_ACTIVITY") {
                update_status(status, |s| {
                    s.error = None;
                });
            }
        }
    }
}

async fn connect_and_install(
    config: AppConfig,
    socket: &mut Option<DiscordIpc>,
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
        Ok((mut ipc, user)) => {
            update_status(status, |s| {
                *s = RpcStatus {
                    connected: true,
                    connecting: false,
                    error: None,
                    user: Some(user),
                };
            });

            if let Err(err) = send_activity(&mut ipc, &config.activity, nonce).await {
                update_status(status, |s| {
                    s.error = Some(format!("Failed to send activity: {err}"));
                });
            }

            *socket = Some(ipc);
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

async fn connect_discord(client_id: &str) -> Result<(DiscordIpc, UserInfo), String> {
    for index in 0..10u32 {
        let path = format!(r"\\.\pipe\discord-ipc-{index}");
        let attempt = timeout(
            Duration::from_secs(IPC_TIMEOUT_SECS),
            connect_ipc_pipe(&path, client_id),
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

async fn connect_ipc_pipe(
    path: &str,
    client_id: &str,
) -> Result<(DiscordIpc, UserInfo), String> {
    let mut ipc = DiscordIpc::connect(path, client_id).await?;

    loop {
        match ipc.read_frame().await? {
            Some((OPCODE_FRAME, data)) => {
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
                        ipc,
                        UserInfo {
                            username,
                            discriminator,
                            avatar,
                        },
                    ));
                }

                if data.get("evt").and_then(Value::as_str) == Some("ERROR") {
                    let message = data
                        .pointer("/data/message")
                        .and_then(Value::as_str)
                        .unwrap_or("Discord rejected the RPC connection.");
                    return Err(format!("Discord error: {message}"));
                }
            }
            Some((OPCODE_PING, payload)) => {
                ipc.write_frame(OPCODE_PONG, &payload).await?;
            }
            Some((OPCODE_CLOSE, _)) | None => {
                return Err("Connection closed.".to_string());
            }
            Some((_, _)) => {}
        }
    }
}

async fn send_activity(
    ipc: &mut DiscordIpc,
    activity: &ActivityConfig,
    nonce: &mut u64,
) -> Result<(), String> {
    *nonce += 1;
    let payload = build_activity_payload(activity, *nonce, std::process::id());
    ipc.write_frame(OPCODE_FRAME, &payload).await
}

fn build_activity_payload(activity: &ActivityConfig, nonce: u64, pid: u32) -> Value {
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

    if !activity.large_image_key.is_empty() {
        activity_obj.insert(
            "assets".to_string(),
            json!({ "large_image": activity.large_image_key }),
        );
    }

    activity_obj.insert(
        "timestamps".to_string(),
        json!({ "start": start_timestamp(&activity.start_date) }),
    );

    // Discord rejects an empty buttons array, so only include it when non-empty.
    let buttons: Vec<Value> = activity
        .buttons
        .iter()
        .filter(|button| !button.label.trim().is_empty() && !button.url.trim().is_empty())
        .take(2)
        .map(|button| json!({ "label": button.label, "url": button.url }))
        .collect();
    if !buttons.is_empty() {
        activity_obj.insert("buttons".to_string(), Value::Array(buttons));
    }

    json!({
        "cmd": "SET_ACTIVITY",
        "args": {
            "pid": pid,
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

        let payload = build_activity_payload(&activity, 7, 42);
        assert_eq!(payload["cmd"], "SET_ACTIVITY");
        assert_eq!(payload["nonce"], "7");
        assert_eq!(payload["args"]["pid"], 42);
        assert_eq!(payload["args"]["activity"]["name"], "Test");
        assert_eq!(payload["args"]["activity"]["assets"]["large_image"], "cover");
        assert_eq!(
            payload["args"]["activity"]["timestamps"]["start"],
            1704067200
        );
        assert_eq!(
            payload["args"]["activity"]["buttons"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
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

        let payload = build_activity_payload(&activity, 1, 42);
        let buttons = payload["args"]["activity"]["buttons"]
            .as_array()
            .unwrap();
        assert_eq!(buttons.len(), 1);
        assert_eq!(buttons[0]["label"], "Valid");
    }

    #[test]
    fn buttons_field_is_omitted_when_empty() {
        let activity = ActivityConfig {
            buttons: vec![ButtonConfig {
                id: "1".to_string(),
                label: " ".to_string(),
                url: "https://example.com".to_string(),
            }],
            ..ActivityConfig::default()
        };

        let payload = build_activity_payload(&activity, 1, 42);
        assert!(payload["args"]["activity"].get("buttons").is_none());
    }

    #[test]
    #[ignore = "requires Discord desktop running and DRPC_TEST_CLIENT_ID"]
    fn live_discord_ipc_connects_and_sends_activity() {
        let client_id =
            std::env::var("DRPC_TEST_CLIENT_ID").expect("DRPC_TEST_CLIENT_ID is not set");
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();

        runtime.block_on(async {
            let (mut ipc, user) = connect_discord(&client_id).await.expect("connect to Discord");
            assert!(!user.username.is_empty());

            let mut nonce = 0;
            let activity = ActivityConfig::default();
            send_activity(&mut ipc, &activity, &mut nonce)
                .await
                .expect("send activity");

            let response = ipc
                .read_frame()
                .await
                .expect("read response")
                .expect("response frame");
            assert_ne!(
                response.1.get("evt").and_then(Value::as_str),
                Some("ERROR"),
                "{:?}",
                response.1
            );
            ipc.close().await;
        });
    }
}
