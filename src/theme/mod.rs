pub mod loader;

use crate::state::AgentState;
use iced::widget::image;
use iced::Rectangle;
use std::path::Path;
use std::time::Instant;

use self::loader::LoadedTheme;

pub struct ThemeEngine {
    theme: Option<LoadedTheme>,
    current_frame: u32,
    last_frame_time: Instant,
}

impl ThemeEngine {
    pub fn new(theme_dir: &Path) -> Self {
        let theme = LoadedTheme::load(theme_dir);
        if let Some(ref t) = theme {
            tracing::info!("Loaded theme: {}", t.config.theme.name);
        } else {
            tracing::info!("No theme found at {}, using placeholder", theme_dir.display());
        }
        Self {
            theme,
            current_frame: 0,
            last_frame_time: Instant::now(),
        }
    }

    pub fn has_theme(&self) -> bool {
        self.theme.is_some()
    }

    pub fn character_size(&self) -> f32 {
        self.theme
            .as_ref()
            .map(|t| t.config.theme.size as f32)
            .unwrap_or(128.0)
    }

    pub fn tick(&mut self, state: AgentState) {
        let state_name = state_to_name(state);
        let anim = self
            .theme
            .as_ref()
            .and_then(|t| t.animation_def(state_name));

        let (frames, fps) = match anim {
            Some(a) => (a.frames, a.fps),
            None => (1, 6),
        };

        if frames <= 1 {
            self.current_frame = 0;
            return;
        }

        let frame_duration = std::time::Duration::from_secs_f64(1.0 / fps as f64);
        if self.last_frame_time.elapsed() >= frame_duration {
            self.current_frame = (self.current_frame + 1) % frames;
            self.last_frame_time = Instant::now();
        }
    }

    pub fn reset_animation(&mut self) {
        self.current_frame = 0;
        self.last_frame_time = Instant::now();
    }

    pub fn image_handle(&self, state: AgentState) -> Option<image::Handle> {
        let theme = self.theme.as_ref()?;
        let state_name = state_to_name(state);
        let path = theme.image_path(state_name)?;
        Some(image::Handle::from_path(path))
    }

    pub fn sprite_crop(&self, state: AgentState) -> Option<Rectangle<u32>> {
        let theme = self.theme.as_ref()?;
        let state_name = state_to_name(state);
        let anim = theme.animation_def(state_name)?;

        if anim.frames <= 1 {
            return None;
        }

        let size = theme.config.theme.size;
        let x = self.current_frame * size;
        Some(Rectangle {
            x,
            y: 0,
            width: size,
            height: size,
        })
    }
}

fn state_to_name(state: AgentState) -> &'static str {
    match state {
        AgentState::Idle => "idle",
        AgentState::Thinking => "thinking",
        AgentState::Working => "working",
        AgentState::Waiting => "waiting",
        AgentState::Completed => "completed",
    }
}
