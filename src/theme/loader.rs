use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
pub struct ThemeConfig {
    pub theme: ThemeMeta,
    #[serde(default)]
    pub animations: HashMap<String, AnimationDef>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ThemeMeta {
    pub name: String,
    #[serde(default = "default_author")]
    pub author: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default = "default_size")]
    pub size: u32,
}

fn default_author() -> String {
    "unknown".into()
}
fn default_version() -> String {
    "0.1.0".into()
}
fn default_size() -> u32 {
    128
}

#[derive(Debug, Clone, Deserialize)]
pub struct AnimationDef {
    #[serde(default)]
    pub file: Option<String>,
    #[serde(default)]
    pub file_left: Option<String>,
    #[serde(default)]
    pub file_right: Option<String>,
    #[serde(default = "default_frames")]
    pub frames: u32,
    #[serde(default = "default_fps")]
    pub fps: u32,
    #[serde(default = "default_direction")]
    pub direction: String,
    #[serde(default = "default_loop")]
    pub r#loop: bool,
}

fn default_frames() -> u32 {
    1
}
fn default_fps() -> u32 {
    6
}
fn default_direction() -> String {
    "horizontal".into()
}
fn default_loop() -> bool {
    true
}

pub struct LoadedTheme {
    pub config: ThemeConfig,
    pub base_dir: PathBuf,
}

impl LoadedTheme {
    pub fn load(theme_dir: &Path) -> Option<Self> {
        let toml_path = theme_dir.join("theme.toml");
        let content = std::fs::read_to_string(&toml_path).ok()?;
        let config: ThemeConfig = toml::from_str(&content).ok()?;
        Some(Self {
            config,
            base_dir: theme_dir.to_path_buf(),
        })
    }

    pub fn image_path(&self, state_name: &str) -> Option<PathBuf> {
        if let Some(anim) = self.config.animations.get(state_name) {
            if let Some(file) = &anim.file {
                let path = self.base_dir.join(file);
                if path.exists() {
                    return Some(path);
                }
            }
        }
        // Fallback: try <state_name>.png directly
        let fallback = self.base_dir.join(format!("{state_name}.png"));
        if fallback.exists() {
            return Some(fallback);
        }
        None
    }

    pub fn animation_def(&self, state_name: &str) -> Option<&AnimationDef> {
        self.config.animations.get(state_name)
    }
}
