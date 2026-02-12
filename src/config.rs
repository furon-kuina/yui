use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: GeneralConfig,
    pub character: CharacterConfig,
    pub behavior: BehaviorConfig,
    pub notification: NotificationConfig,
    pub ipc: IpcConfig,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct GeneralConfig {
    pub display_mode: String,
    pub autostart: bool,
    pub screen_width: f32,
    pub screen_height: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct CharacterConfig {
    pub theme: String,
    pub size: f32,
    pub opacity: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct BehaviorConfig {
    pub physics: String,
    pub walk_speed: f32,
    pub idle_pause_chance: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct NotificationConfig {
    pub bubble_duration: f32,
    pub show_bubbles: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct IpcConfig {
    pub socket_path: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            general: GeneralConfig::default(),
            character: CharacterConfig::default(),
            behavior: BehaviorConfig::default(),
            notification: NotificationConfig::default(),
            ipc: IpcConfig::default(),
        }
    }
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            display_mode: "overlay".into(),
            autostart: false,
            screen_width: 1920.0,
            screen_height: 1080.0,
        }
    }
}

impl Default for CharacterConfig {
    fn default() -> Self {
        Self {
            theme: "default".into(),
            size: 128.0,
            opacity: 1.0,
        }
    }
}

impl Default for BehaviorConfig {
    fn default() -> Self {
        Self {
            physics: "gravity".into(),
            walk_speed: 60.0,
            idle_pause_chance: 0.3,
        }
    }
}

impl Default for NotificationConfig {
    fn default() -> Self {
        Self {
            bubble_duration: 5.0,
            show_bubbles: true,
        }
    }
}

impl Default for IpcConfig {
    fn default() -> Self {
        Self {
            socket_path: String::new(),
        }
    }
}

impl IpcConfig {
    pub fn socket_path(&self) -> PathBuf {
        if !self.socket_path.is_empty() {
            return PathBuf::from(&self.socket_path);
        }
        if let Ok(runtime_dir) = std::env::var("XDG_RUNTIME_DIR") {
            return PathBuf::from(runtime_dir).join("yui").join("yui.sock");
        }
        PathBuf::from("/tmp/yui.sock")
    }
}

impl Config {
    pub fn load() -> Self {
        let config_path = Self::config_path();
        if config_path.exists() {
            match std::fs::read_to_string(&config_path) {
                Ok(content) => toml::from_str(&content).unwrap_or_default(),
                Err(_) => Self::default(),
            }
        } else {
            Self::default()
        }
    }

    fn config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("yui")
            .join("config.toml")
    }

    pub fn theme_dir(&self) -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("yui")
            .join("themes")
            .join(&self.character.theme)
    }
}
