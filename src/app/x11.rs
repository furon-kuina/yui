use super::{app_style, app_theme, YuiApp, APP_CONFIG, BUBBLE_HEIGHT, WINDOW_PADDING};
use crate::config::Config;
use crate::ipc::protocol::IpcEvent;

use iced::time::Instant;
use iced::widget::{column, container};
use iced::{Element, Point, Size, Subscription, Task, window};

pub fn run(config: Config) -> iced::Result {
    let char_size = config.character.size;
    let window_width = char_size + WINDOW_PADDING * 2.0;
    let window_height = char_size + BUBBLE_HEIGHT + WINDOW_PADDING;

    APP_CONFIG.set(config).ok();

    iced::application(boot, update, view)
        .title("yui")
        .subscription(subscription)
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

#[derive(Debug, Clone)]
enum Message {
    Tick(Instant),
    IpcEvent(IpcEvent),
    WindowId(Option<window::Id>),
}

fn boot() -> (YuiApp, Task<Message>) {
    let config = APP_CONFIG.get().cloned().unwrap_or_default();
    let app = YuiApp::new(config);
    let init_task = window::oldest().map(Message::WindowId);
    (app, init_task)
}

fn update(app: &mut YuiApp, message: Message) -> Task<Message> {
    match message {
        Message::WindowId(id) => {
            app.window_id = id;
            if let Some(id) = id {
                Task::batch([
                    window::enable_mouse_passthrough(id),
                    window::set_level(id, window::Level::AlwaysOnTop),
                ])
            } else {
                Task::none()
            }
        }
        Message::Tick(now) => {
            app.tick_common(now);

            if let Some(id) = app.window_id {
                let window_x = app.walk.x - WINDOW_PADDING;
                let window_y = app.walk.y - BUBBLE_HEIGHT;
                window::move_to(
                    id,
                    Point::new(window_x.max(0.0), window_y.max(0.0)),
                )
            } else {
                Task::none()
            }
        }
        Message::IpcEvent(event) => {
            app.handle_ipc_event(event);
            Task::none()
        }
    }
}

fn view(app: &YuiApp) -> Element<'_, Message> {
    let char_size = app.config.character.size;
    let window_width = char_size + WINDOW_PADDING * 2.0;

    let character: Element<'_, Message> = app.character_element();
    let bubble: Element<'_, Message> = app.bubble_element(window_width);

    let content = column![bubble]
        .push(container(character).width(window_width).center_x(window_width));

    container(content).into()
}

fn subscription(app: &YuiApp) -> Subscription<Message> {
    let (tick, ipc) = app.raw_subscriptions();
    Subscription::batch(vec![
        tick.map(Message::Tick),
        ipc.map(Message::IpcEvent),
    ])
}
