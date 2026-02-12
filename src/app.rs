use crate::behavior::walk::{PhysicsMode, WalkState};
use crate::config::Config;
use crate::ipc::protocol::IpcEvent;
use crate::state::{AgentState, StateManager};
use crate::theme::ThemeEngine;

use iced::alignment;
use iced::mouse;
use iced::time::{self, Instant};
use iced::widget::canvas::{self, Cache, Geometry, Path};
use iced::widget::{canvas as canvas_widget, column, container, image};
use iced::{Color, Element, Point, Rectangle, Renderer, Size, Subscription, Task, Theme};
use iced::window;

use std::sync::OnceLock;
use std::time::Duration;

const TICK_MS: u64 = 33; // ~30 FPS
const WINDOW_PADDING: f32 = 64.0;
const BUBBLE_HEIGHT: f32 = 80.0;

// Global config for boot function (iced requires Fn() boot)
static APP_CONFIG: OnceLock<Config> = OnceLock::new();

pub fn run(config: Config) -> iced::Result {
    let char_size = config.character.size;
    let window_width = char_size + WINDOW_PADDING * 2.0;
    let window_height = char_size + BUBBLE_HEIGHT + WINDOW_PADDING;

    APP_CONFIG.set(config).ok();

    iced::application(boot, YuiApp::update, YuiApp::view)
        .title("yui")
        .subscription(YuiApp::subscription)
        .theme(app_theme)
        .style(app_style)
        .window(window::Settings {
            size: Size::new(window_width, window_height),
            transparent: true,
            decorations: false,
            level: window::Level::AlwaysOnTop,
            resizable: false,
            ..Default::default()
        })
        .run()
}

fn app_theme(_app: &YuiApp) -> Theme {
    Theme::Dark
}

fn app_style(_app: &YuiApp, _theme: &Theme) -> iced::theme::Style {
    iced::theme::Style {
        background_color: Color::TRANSPARENT,
        text_color: Color::WHITE,
    }
}

fn boot() -> (YuiApp, Task<Message>) {
    let config = APP_CONFIG.get().cloned().unwrap_or_default();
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

    let app = YuiApp {
        config,
        state_manager: StateManager::new(),
        walk,
        theme_engine,
        bubble: None,
        bubble_cache: Cache::new(),
        last_tick: Instant::now(),
        window_id: None,
    };

    // Get the main window ID so we can move it and enable passthrough
    let init_task = window::oldest().map(Message::WindowId);

    (app, init_task)
}

pub struct YuiApp {
    config: Config,
    state_manager: StateManager,
    walk: WalkState,
    theme_engine: ThemeEngine,
    bubble: Option<BubbleState>,
    bubble_cache: Cache,
    last_tick: Instant,
    window_id: Option<window::Id>,
}

struct BubbleState {
    message: String,
    remaining: f32,
}

#[derive(Debug, Clone)]
pub enum Message {
    Tick(Instant),
    IpcEvent(IpcEvent),
    WindowId(Option<window::Id>),
}

impl YuiApp {
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::WindowId(id) => {
                self.window_id = id;
                if let Some(id) = id {
                    window::enable_mouse_passthrough(id)
                } else {
                    Task::none()
                }
            }
            Message::Tick(now) => {
                let dt = (now - self.last_tick).as_secs_f32();
                self.last_tick = now;

                // Update walk position
                let state = self.state_manager.state();
                self.walk.update(dt, state);

                // Update animation frame
                self.theme_engine.tick(state);

                // Update bubble timer
                if let Some(ref mut bubble) = self.bubble {
                    bubble.remaining -= dt;
                    if bubble.remaining <= 0.0 {
                        self.bubble = None;
                        self.bubble_cache.clear();
                    }
                }

                // Move the window to follow the character
                if let Some(id) = self.window_id {
                    let window_x = self.walk.x - WINDOW_PADDING;
                    let window_y = self.walk.y - BUBBLE_HEIGHT;
                    window::move_to(
                        id,
                        Point::new(window_x.max(0.0), window_y.max(0.0)),
                    )
                } else {
                    Task::none()
                }
            }
            Message::IpcEvent(event) => {
                self.handle_ipc_event(event);
                Task::none()
            }
        }
    }

    fn handle_ipc_event(&mut self, event: IpcEvent) {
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

    fn show_bubble(&mut self, message: &str) {
        if !self.config.notification.show_bubbles {
            return;
        }
        self.bubble = Some(BubbleState {
            message: message.to_string(),
            remaining: self.config.notification.bubble_duration,
        });
        self.bubble_cache.clear();
    }

    fn view(&self) -> Element<'_, Message> {
        let char_size = self.config.character.size;
        let window_width = char_size + WINDOW_PADDING * 2.0;

        // Character: either themed image or placeholder
        let character: Element<'_, Message> =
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
            };

        let mut content = column![];

        // Speech bubble
        if let Some(ref bubble) = self.bubble {
            let bubble_widget = canvas_widget(SpeechBubble {
                message: bubble.message.clone(),
                cache: &self.bubble_cache,
            })
            .width(window_width)
            .height(BUBBLE_HEIGHT);
            content = content.push(bubble_widget);
        } else {
            content = content.push(iced::widget::Space::new().width(window_width).height(BUBBLE_HEIGHT));
        }

        // Character centered
        content = content.push(container(character).width(window_width).center_x(window_width));

        container(content).into()
    }

    fn subscription(&self) -> Subscription<Message> {
        let mut subs = vec![];

        // Animation tick
        subs.push(time::every(Duration::from_millis(TICK_MS)).map(Message::Tick));

        // IPC server
        let socket_path = self.config.ipc.socket_path();
        subs.push(crate::ipc::server::subscription(socket_path).map(Message::IpcEvent));

        Subscription::batch(subs)
    }
}

// Placeholder character renderer (colored circle with state label)
struct PlaceholderCharacter {
    state: AgentState,
    size: f32,
}

impl canvas::Program<Message> for PlaceholderCharacter {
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

impl<'a> canvas::Program<Message> for SpeechBubble<'a> {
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
