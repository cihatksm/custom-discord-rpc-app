use serde::{Deserialize, Serialize};
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

/// Discord RPC WebSocket port range.
pub const PORT_RANGE_START: u16 = 6463;
pub const PORT_RANGE_END: u16 = 6472;

/// Maximum number of buttons allowed by Discord.
pub const MAX_BUTTONS: usize = 2;

/// Maximum button label length allowed by Discord.
pub const MAX_BUTTON_LABEL_CHARS: usize = 31;

/// Maximum wait time for each connection attempt, in seconds.
pub const PORT_TIMEOUT_SECS: u64 = 3;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ButtonConfig {
    pub id: String,
    pub label: String,
    pub url: String,
}

impl Default for ButtonConfig {
    fn default() -> Self {
        Self {
            id: "1".to_string(),
            label: String::new(),
            url: String::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ActivityConfig {
    /// Game/application name shown on the Discord profile.
    pub name: String,
    /// Asset key of the large image uploaded to the Discord Developer Portal.
    pub large_image_key: String,
    /// Main description line under the large image.
    pub details: String,
    /// URL opened when the details line is clicked.
    pub url: String,
    /// Second description line.
    pub state: String,
    /// URL opened when the state line is clicked.
    pub state_url: String,
    /// Start of the "playing for X" timer (YYYY-MM-DD).
    pub start_date: String,
    /// Up to 2 buttons.
    pub buttons: Vec<ButtonConfig>,
}

impl Default for ActivityConfig {
    fn default() -> Self {
        Self {
            name: "Custom Discord RPC".to_string(),
            large_image_key: "large_image".to_string(),
            details: "Customizable Rich Presence activity".to_string(),
            url: String::new(),
            state: "Edit this in the Settings tab".to_string(),
            state_url: String::new(),
            start_date: "2024-01-01".to_string(),
            buttons: vec![ButtonConfig {
                id: "1".to_string(),
                label: "example.com".to_string(),
                url: "https://example.com".to_string(),
            }],
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct AppConfig {
    /// Application Client ID from the Discord Developer Portal.
    pub client_id: String,
    /// Rich Presence activity settings.
    pub activity: ActivityConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            client_id: String::new(),
            activity: ActivityConfig::default(),
        }
    }
}

/// Stores settings as a JSON file.
pub struct ConfigStorage;

impl ConfigStorage {
    /// Path of the configuration file.
    pub fn path() -> Option<PathBuf> {
        directories::BaseDirs::new().map(|dirs| {
            dirs.config_dir()
                .join("custom-discord-rpc")
                .join("config.json")
        })
    }

    /// Load saved settings; returns defaults if the file is missing or unreadable.
    pub fn load() -> AppConfig {
        let Some(path) = Self::path() else {
            return AppConfig::default();
        };

        match fs::read_to_string(&path) {
            Ok(json) => match serde_json::from_str::<AppConfig>(&json) {
                Ok(mut config) => {
                    // Keep button count within the Discord limit for old/incomplete entries.
                    config.activity.buttons.truncate(MAX_BUTTONS);
                    config
                }
                Err(err) => {
                    eprintln!("Could not parse settings ({}): {err}", path.display());
                    AppConfig::default()
                }
            },
            Err(err) if err.kind() == ErrorKind::NotFound => AppConfig::default(),
            Err(err) => {
                eprintln!("Could not read settings ({}): {err}", path.display());
                AppConfig::default()
            }
        }
    }

    /// Save current settings to disk.
    pub fn save(config: &AppConfig) -> Result<(), String> {
        let path = Self::path().ok_or_else(|| "Configuration folder not found.".to_string())?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|err| format!("Could not create folder: {err}"))?;
        }
        let json = serde_json::to_string_pretty(config)
            .map_err(|err| format!("Could not serialize settings: {err}"))?;
        fs::write(&path, json).map_err(|err| format!("Could not write file: {err}"))
    }

    /// Delete saved settings and return defaults.
    pub fn reset() -> AppConfig {
        if let Some(path) = Self::path() {
            if let Err(err) = fs::remove_file(&path) {
                if err.kind() != ErrorKind::NotFound {
                    eprintln!("Could not reset settings ({}): {err}", path.display());
                }
            }
        }
        AppConfig::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_json_uses_camel_case() {
        let config = AppConfig::default();
        let json = serde_json::to_string(&config).unwrap();
        assert!(json.contains("\"clientId\""));
        assert!(json.contains("\"largeImageKey\""));
        assert!(json.contains("\"startDate\""));
        assert!(json.contains("\"stateUrl\""));
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let config: AppConfig =
            serde_json::from_str(r#"{"clientId":"123","activity":{"name":"Test"}}"#).unwrap();
        assert_eq!(config.client_id, "123");
        assert_eq!(config.activity.name, "Test");
        assert_eq!(config.activity.large_image_key, "large_image");
    }
}
