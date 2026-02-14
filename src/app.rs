#[cfg(feature = "wayland")]
mod wayland;
mod x11;

use crate::behavior::walk::{PhysicsMode, WalkState};
use crate::config::Config;
use crate::ipc::protocol::IpcEvent;
use crate::state::{AgentState, StateManager};
use crate::theme::ThemeEngine;

use iced::alignment;
use iced::mouse;
use iced::time::{self, Instant};
use iced::widget::canvas::{self, Cache, Geometry, Path};
use iced::widget::{canvas as canvas_widget, image, Space};
use iced::{Color, Element, Point, Rectangle, Renderer, Subscription, Theme};
use iced::window;

use std::sync::OnceLock;
use std::time::Duration;

pub(crate) const TICK_MS: u64 = 33; // ~30 FPS
pub(crate) const WINDOW_PADDING: f32 = 64.0;
pub(crate) const BUBBLE_HEIGHT: f32 = 80.0;

// Global config for boot function (iced requires Fn() boot)
static APP_CONFIG: OnceLock<Config> = OnceLock::new();

pub fn run(config: Config) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "wayland")]
    {
        if std::env::var("WAYLAND_DISPLAY").is_ok() {
            tracing::info!("Wayland detected, using layer-shell backend");
            return wayland::run(config).map_err(Into::into);
        }
    }

    tracing::info!("Using X11 backend");
    x11::run(config).map_err(Into::into)
}

pub struct YuiApp {
    pub(crate) config: Config,
    pub(crate) state_manager: StateManager,
    pub(crate) walk: WalkState,
    pub(crate) theme_engine: ThemeEngine,
    pub(crate) bubble: Option<BubbleState>,
    pub(crate) bubble_cache: Cache,
    pub(crate) last_tick: Instant,
    pub(crate) window_id: Option<window::Id>,
}

pub(crate) struct BubbleState {
    pub(crate) message: String,
    pub(crate) remaining: f32,
}

impl YuiApp {
    pub(crate) fn new(config: Config) -> Self {
        let char_size = config.character.size;
        let physics = PhysicsMode::from_str(&config.behavior.physics);

        let walk = WalkState::new(
            config.general.screen_width,
            config.general.screen_height,
            char_size,
            config.behavior.walk_speed,
            physics,
            config.behavior.idle_pause_chance,
        );

        let theme_engine = ThemeEngine::new(&config.theme_dir());

        YuiApp {
            config,
            state_manager: StateManager::new(),
            walk,
            theme_engine,
            bubble: None,
            bubble_cache: Cache::new(),
            last_tick: Instant::now(),
            window_id: None,
        }
    }

    pub(crate) fn tick_common(&mut self, now: Instant) {
        let dt = (now - self.last_tick).as_secs_f32();
        self.last_tick = now;

        let state = self.state_manager.state();
        self.walk.update(dt, state);
        self.theme_engine.tick(state);

        if let Some(ref mut bubble) = self.bubble {
            bubble.remaining -= dt;
            if bubble.remaining <= 0.0 {
                self.bubble = None;
                self.bubble_cache.clear();
            }
        }
    }

    pub(crate) fn handle_ipc_event(&mut self, event: IpcEvent) {
        match event.event.as_str() {
            "agent_start" => {
                if let Some(agent) = &event.agent {
                    self.state_manager.add_agent(agent.clone());
                    self.state_manager.set_state(AgentState::Idle);
                    self.show_bubble(&format!("{} started", agent));
                }
            }
            "agent_stop" => {
                if let Some(agent) = &event.agent {
                    self.state_manager.remove_agent(agent);
                    self.show_bubble(&format!("{} stopped", agent));
                }
            }
            "state_change" => {
                if let Some(state_str) = &event.state {
                    if let Some(new_state) = AgentState::from_str(state_str) {
                        let old_state = self.state_manager.state();
                        if old_state != new_state {
                            self.state_manager.set_state(new_state);
                            self.theme_engine.reset_animation();
                        }
                    }
                }
                if let Some(msg) = &event.message {
                    self.show_bubble(msg);
                }
            }
            "notification" => {
                if let Some(msg) = &event.message {
                    self.show_bubble(msg);
                }
            }
            _ => {
                tracing::warn!("Unknown IPC event: {}", event.event);
            }
        }
    }

    pub(crate) fn show_bubble(&mut self, message: &str) {
        if !self.config.notification.show_bubbles {
            return;
        }
        self.bubble = Some(BubbleState {
            message: message.to_string(),
            remaining: self.config.notification.bubble_duration,
        });
        self.bubble_cache.clear();
    }

    pub(crate) fn character_element<M: 'static>(&self) -> Element<'_, M> {
        let char_size = self.config.character.size;
        if let Some(handle) = self.theme_engine.image_handle(self.state_manager.state()) {
            let mut img = image(handle).width(char_size).height(char_size);
            if let Some(crop) = self.theme_engine.sprite_crop(self.state_manager.state()) {
                img = img.crop(crop);
            }
            img.into()
        } else {
            canvas_widget(PlaceholderCharacter {
                state: self.state_manager.state(),
                size: char_size,
            })
            .width(char_size)
            .height(char_size)
            .into()
        }
    }

    pub(crate) fn bubble_element<M: 'static>(&self, width: f32) -> Element<'_, M> {
        if let Some(ref bubble) = self.bubble {
            canvas_widget(SpeechBubble {
                message: bubble.message.clone(),
                cache: &self.bubble_cache,
            })
            .width(width)
            .height(BUBBLE_HEIGHT)
            .into()
        } else {
            Space::new().width(width).height(BUBBLE_HEIGHT).into()
        }
    }

    pub(crate) fn raw_subscriptions(&self) -> (Subscription<Instant>, Subscription<IpcEvent>) {
        let tick = time::every(Duration::from_millis(TICK_MS));
        let socket_path = self.config.ipc.socket_path();
        let ipc = crate::ipc::server::subscription(socket_path);
        (tick, ipc)
    }
}

pub(crate) fn app_theme(_app: &YuiApp) -> Theme {
    Theme::Dark
}

pub(crate) fn app_style(_app: &YuiApp, _theme: &Theme) -> iced::theme::Style {
    iced::theme::Style {
        background_color: Color::TRANSPARENT,
        text_color: Color::WHITE,
    }
}

// Canvas programs generic over Message type

struct PlaceholderCharacter {
    state: AgentState,
    size: f32,
}

impl<M> canvas::Program<M> for PlaceholderCharacter {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let center = frame.center();
        let radius = self.size / 2.0 - 4.0;

        let [r, g, b] = self.state.color();
        let color = Color::from_rgb(r, g, b);

        // Body circle
        let body = Path::circle(center, radius);
        frame.fill(&body, color);

        // Outline
        frame.stroke(
            &body,
            canvas::Stroke {
                width: 2.0,
                style: canvas::stroke::Style::Solid(Color::from_rgba(0.0, 0.0, 0.0, 0.5)),
                ..canvas::Stroke::default()
            },
        );

        // State label
        frame.fill_text(canvas::Text {
            content: self.state.label().to_string(),
            position: center,
            color: Color::WHITE,
            size: 14.0.into(),
            align_x: alignment::Horizontal::Center.into(),
            align_y: alignment::Vertical::Center,
            ..canvas::Text::default()
        });

        vec![frame.into_geometry()]
    }
}

// Speech bubble renderer
struct SpeechBubble<'a> {
    message: String,
    cache: &'a Cache,
}

impl<'a, M> canvas::Program<M> for SpeechBubble<'a> {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let geometry = self.cache.draw(renderer, bounds.size(), |frame| {
            let center_x = frame.width() / 2.0;
            let bubble_center = Point::new(center_x, BUBBLE_HEIGHT / 2.0 - 10.0);
            let bubble_width =
                (self.message.len() as f32 * 8.0 + 24.0).min(frame.width() - 8.0);
            let bubble_height = 32.0;

            // Rounded rectangle background
            let bg = Path::new(|builder| {
                let x = bubble_center.x - bubble_width / 2.0;
                let y = bubble_center.y - bubble_height / 2.0;
                let r = 8.0;

                builder.move_to(Point::new(x + r, y));
                builder.line_to(Point::new(x + bubble_width - r, y));
                builder.arc_to(
                    Point::new(x + bubble_width, y),
                    Point::new(x + bubble_width, y + r),
                    r,
                );
                builder.line_to(Point::new(x + bubble_width, y + bubble_height - r));
                builder.arc_to(
                    Point::new(x + bubble_width, y + bubble_height),
                    Point::new(x + bubble_width - r, y + bubble_height),
                    r,
                );
                builder.line_to(Point::new(x + r, y + bubble_height));
                builder.arc_to(
                    Point::new(x, y + bubble_height),
                    Point::new(x, y + bubble_height - r),
                    r,
                );
                builder.line_to(Point::new(x, y + r));
                builder.arc_to(Point::new(x, y), Point::new(x + r, y), r);
            });

            frame.fill(&bg, Color::from_rgba(1.0, 1.0, 1.0, 0.92));
            frame.stroke(
                &bg,
                canvas::Stroke {
                    width: 1.5,
                    style: canvas::stroke::Style::Solid(Color::from_rgba(0.3, 0.3, 0.3, 0.6)),
                    ..canvas::Stroke::default()
                },
            );

            // Triangle pointer
            let pointer = Path::new(|builder| {
                let tip_y = bubble_center.y + bubble_height / 2.0;
                builder.move_to(Point::new(center_x - 6.0, tip_y));
                builder.line_to(Point::new(center_x, tip_y + 10.0));
                builder.line_to(Point::new(center_x + 6.0, tip_y));
                builder.close();
            });
            frame.fill(&pointer, Color::from_rgba(1.0, 1.0, 1.0, 0.92));

            // Text
            frame.fill_text(canvas::Text {
                content: self.message.clone(),
                position: bubble_center,
                color: Color::from_rgb(0.1, 0.1, 0.1),
                size: 13.0.into(),
                align_x: alignment::Horizontal::Center.into(),
                align_y: alignment::Vertical::Center,
                ..canvas::Text::default()
            });
        });

        vec![geometry]
    }
}
